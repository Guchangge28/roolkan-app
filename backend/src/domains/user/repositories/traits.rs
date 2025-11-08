use crate::domains::user::models::UserModel;
use crate::errors::QueryDbError;
use async_trait::async_trait;

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn create_user(&mut self, user: UserModel) -> Result<UserModel, QueryDbError>;
    async fn get_user_by_id(&self, id: u32) -> Result<UserModel, QueryDbError>;
    async fn get_user_by_name(&self, name: &str) -> Result<UserModel, QueryDbError>;
    async fn get_user_by_session(&self, session: &str) -> Result<UserModel, QueryDbError>;
    async fn update_user(&self, user: UserModel) -> Result<UserModel, QueryDbError>;
    async fn delete_user(&mut self, id: u32) -> Result<(), QueryDbError>;
}
