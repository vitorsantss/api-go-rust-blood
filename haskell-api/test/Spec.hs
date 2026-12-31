module Main (main) where

import Data.Functor.Identity (Identity (..))
import Test.Hspec

import User

ada :: User
ada = User 1 "Ada"

repo :: UserRepo Identity
repo =
  UserRepo
    { find = \userId -> pure (if userId == 1 then Just ada else Nothing)
    , create = pure . User 1
    , delete = pure . (== 1)
    }

main :: IO ()
main = hspec $ do
  describe "createUser" $ do
    it "trims the name" $
      runIdentity (createUser repo "  Ada ") `shouldBe` Right ada
    it "refuses a blank name" $
      runIdentity (createUser repo "  ") `shouldBe` Left InvalidName
  describe "getUser" $
    it "reports a missing user" $
      runIdentity (getUser repo 2) `shouldBe` Left NotFound
  describe "deleteUser" $
    it "reports a missing user" $
      runIdentity (deleteUser repo 2) `shouldBe` Left NotFound
