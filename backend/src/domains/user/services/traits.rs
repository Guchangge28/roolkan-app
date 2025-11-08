use crate::domains::user::models::UserModel;
use crate::errors::auth_error::AuthError;
pub(crate) trait AuthService: Send + Sync {
    async fn login(&self, name: &str, password: &str) -> Result<UserModel, AuthError>;
    async fn register(&self, name: &str, password: &str) -> Result<UserModel, AuthError>;
    // fn logout(&self, user_id: &str) -> Result<(), AuthError>;
    // fn refresh_token(&self, user_id: &str) -> Result<String, AuthError>;
}
