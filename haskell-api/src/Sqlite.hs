module Sqlite (withSqliteRepo) where

import Control.Monad.Logger (NoLoggingT (..))
import Data.Int (Int64)
import Data.Text (Text)
import Database.Persist.Sql (ConnectionPool, Single (..), rawExecute, rawExecuteCount, rawSql, runSqlPool, toPersistValue)
import Database.Persist.Sqlite (extraPragmas, mkSqliteConnectionInfo, walEnabled, withSqlitePoolInfo)
import Lens.Micro ((&), (.~))

import User (User (..), UserRepo (..))

withSqliteRepo :: Text -> (UserRepo IO -> IO a) -> IO a
withSqliteRepo path use =
  runNoLoggingT . withSqlitePoolInfo connection poolSize $ \pool -> NoLoggingT $ do
    runSqlPool (rawExecute "CREATE TABLE IF NOT EXISTS users(id INTEGER PRIMARY KEY, name TEXT NOT NULL)" []) pool
    use (sqliteRepo pool)
  where
    poolSize = 10
    connection =
      mkSqliteConnectionInfo path
        & walEnabled .~ True
        & extraPragmas .~ ["PRAGMA synchronous=NORMAL", "PRAGMA busy_timeout=5000"]

sqliteRepo :: ConnectionPool -> UserRepo IO
sqliteRepo pool =
  UserRepo
    { find = \userId ->
        firstUser <$> run (rawSql "SELECT id, name FROM users WHERE id = ?" [toPersistValue userId])
    , create = \name -> do
        rows <- run (rawSql "INSERT INTO users(name) VALUES(?) RETURNING id" [toPersistValue name])
        case rows of
          [Single userId] -> pure (User userId name)
          _ -> fail "insert did not return exactly one id"
    , delete = \userId ->
        (> 0) <$> run (rawExecuteCount "DELETE FROM users WHERE id = ?" [toPersistValue userId])
    }
  where
    run action = runSqlPool action pool

firstUser :: [(Single Int64, Single Text)] -> Maybe User
firstUser rows = case rows of
  (Single userId, Single name) : _ -> Just (User userId name)
  [] -> Nothing
