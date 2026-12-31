use serde::Serialize;

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct User {
    pub id: i64,
    pub name: String,
}

#[derive(Debug)]
pub enum UserError {
    NotFound,
    InvalidName,
    Database(sqlx::Error),
}

impl From<sqlx::Error> for UserError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error)
    }
}

pub trait UserRepo: Send + Sync + 'static {
    fn find(&self, id: i64) -> impl Future<Output = Result<Option<User>, UserError>> + Send;
    fn create(&self, name: &str) -> impl Future<Output = Result<User, UserError>> + Send;
    fn delete(&self, id: i64) -> impl Future<Output = Result<bool, UserError>> + Send;
}

pub struct UserService<R> {
    repo: R,
}

impl<R: UserRepo> UserService<R> {
    pub fn new(repo: R) -> Self {
        Self { repo }
    }

    pub async fn get(&self, id: i64) -> Result<User, UserError> {
        self.repo.find(id).await?.ok_or(UserError::NotFound)
    }

    pub async fn create(&self, name: &str) -> Result<User, UserError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(UserError::InvalidName);
        }
        self.repo.create(name).await
    }

    pub async fn delete(&self, id: i64) -> Result<(), UserError> {
        if self.repo.delete(id).await? {
            Ok(())
        } else {
            Err(UserError::NotFound)
        }
    }
}
