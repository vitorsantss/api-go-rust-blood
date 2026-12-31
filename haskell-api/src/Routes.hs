{-# LANGUAGE DataKinds #-}
{-# OPTIONS_GHC -Wno-orphans #-}

module Routes (application, internalError) where

import Control.Monad.IO.Class (liftIO)
import Data.Aeson (FromJSON (..), ToJSON (..), encode, object, withObject, (.:), (.=))
import Data.Int (Int64)
import Data.Text (Text)
import Servant

import User

type UsersApi =
  "users" :> Capture "id" Int64 :> Get '[JSON] User
    :<|> "users" :> ReqBody '[JSON] NewUser :> PostCreated '[JSON] User
    :<|> "users" :> Capture "id" Int64 :> DeleteNoContent

newtype NewUser = NewUser Text

instance FromJSON NewUser where
  parseJSON = withObject "NewUser" $ \body -> NewUser <$> body .: "name"

instance ToJSON User where
  toJSON user = object ["id" .= userId user, "name" .= userName user]

application :: UserRepo IO -> Application
application repo = serveWithContext (Proxy @UsersApi) (errorFormatters :. EmptyContext) (server repo)

server :: UserRepo IO -> Server UsersApi
server repo =
  answer . getUser repo
    :<|> (\(NewUser name) -> answer (createUser repo name))
    :<|> (\userId -> NoContent <$ answer (deleteUser repo userId))

answer :: IO (Either UserError a) -> Handler a
answer action = liftIO action >>= either (throwError . toServerError) pure

toServerError :: UserError -> ServerError
toServerError problem = case problem of
  NotFound -> jsonError err404 "user not found"
  InvalidName -> jsonError err400 "name is required"

internalError :: ServerError
internalError = jsonError err500 "internal error"

errorFormatters :: ErrorFormatters
errorFormatters =
  defaultErrorFormatters
    { bodyParserErrorFormatter = \_ _ _ -> jsonError err400 "invalid body"
    , urlParseErrorFormatter = \_ _ _ -> jsonError err400 "invalid id"
    , notFoundErrorFormatter = const (jsonError err404 "not found")
    }

jsonError :: ServerError -> Text -> ServerError
jsonError status message =
  status
    { errBody = encode (object ["error" .= message])
    , errHeaders = [("Content-Type", "application/json")]
    }
