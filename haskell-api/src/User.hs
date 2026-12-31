module User
  ( User (..)
  , UserError (..)
  , UserRepo (..)
  , createUser
  , deleteUser
  , getUser
  ) where

import Data.Int (Int64)
import Data.Text (Text)
import Data.Text qualified as Text

data User = User
  { userId :: Int64
  , userName :: Text
  }
  deriving (Eq, Show)

data UserError
  = NotFound
  | InvalidName
  deriving (Eq, Show)

data UserRepo m = UserRepo
  { find :: Int64 -> m (Maybe User)
  , create :: Text -> m User
  , delete :: Int64 -> m Bool
  }

getUser :: Monad m => UserRepo m -> Int64 -> m (Either UserError User)
getUser repo = fmap (maybe (Left NotFound) Right) . find repo

createUser :: Monad m => UserRepo m -> Text -> m (Either UserError User)
createUser repo = traverse (create repo) . validName

deleteUser :: Monad m => UserRepo m -> Int64 -> m (Either UserError ())
deleteUser repo = fmap (\removed -> if removed then Right () else Left NotFound) . delete repo

validName :: Text -> Either UserError Text
validName input
  | Text.null name = Left InvalidName
  | otherwise = Right name
  where
    name = Text.strip input
