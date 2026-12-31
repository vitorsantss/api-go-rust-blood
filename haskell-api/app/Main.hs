module Main (main) where

import Data.Maybe (fromMaybe)
import Data.Text qualified as Text
import Network.Wai.Handler.Warp (defaultSettings, runSettings, setHost, setOnExceptionResponse, setPort)
import Servant.Server.Internal (responseServerError)
import System.Environment (lookupEnv)

import Routes (application, internalError)
import Sqlite (withSqliteRepo)

main :: IO ()
main = do
  port <- maybe 8086 read <$> lookupEnv "PORT"
  path <- fromMaybe "users.db" <$> lookupEnv "DATABASE_PATH"
  let settings =
        setHost "127.0.0.1"
          . setPort port
          . setOnExceptionResponse (const (responseServerError internalError))
          $ defaultSettings
  withSqliteRepo (Text.pack path) (runSettings settings . application)
