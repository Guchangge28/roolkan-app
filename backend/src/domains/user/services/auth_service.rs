use crate::domains::user::models::UserModel;
use crate::domains::user::repositories::UserRepository;
use crate::{domains::user::services::traits::AuthService, errors::AuthError};
use actix_web::web;
use std::sync::Mutex;

#[derive(Debug, Clone)]
pub struct DefaultAuthService<R: UserRepository> {
    user_repository: web::Data<Mutex<R>>,
}

impl<R: UserRepository> DefaultAuthService<R> {
    pub fn new(user_repository: web::Data<Mutex<R>>) -> Self {
        DefaultAuthService { user_repository }
    }
}

impl<R: UserRepository> AuthService for DefaultAuthService<R> {
    async fn login(&self, name: &str, password: &str) -> Result<UserModel, AuthError> {
        let repo = self.user_repository.lock().unwrap();

        match repo.get_user_by_name(name).await {
            Ok(user) => {
                if user.password == password {
                    Ok(user)
                } else {
                    Err(AuthError::new("Invalid password"))
                }
            }
            Err(_) => Err(AuthError::new("User not found")),
        }
    }
    async fn register(&self, name: &str, password: &str) -> Result<UserModel, AuthError> {
        let mut repo = self.user_repository.lock().unwrap();

        match repo.get_user_by_name(name).await {
            Ok(user) => Err(AuthError::new(
                format!("user: {} alredy exists", user.name_user).as_str(),
            )),
            Err(_) => {
                let user = UserModel::new(
                    1,
                    name.to_string(),
                    password.to_string(),
                    "paco".to_string(),
                );
                let result = repo.create_user(user).await;
                match result {
                    Ok(user) => Ok(user),
                    Err(_) => Err(AuthError::new("Failed to create user")),
                }
            }
        }
    }
}
