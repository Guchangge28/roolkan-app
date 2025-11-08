use crate::domains::user::models::UserModel;
use crate::domains::user::repositories::UserRepository;
use crate::errors::QueryDbError;
use async_trait::async_trait;

#[derive(Debug, Clone)]
pub struct InMemoryUserRepository {
    users: Vec<UserModel>,
}

impl InMemoryUserRepository {
    pub fn new() -> Self {
        Self { users: Vec::new() }
    }
    pub async fn prueba_async(&self) -> Result<(), QueryDbError> {
        let longitud = self.users.len();
        println!("Prueba async: {}", longitud);
        Ok(())
    }
}
#[async_trait]
impl UserRepository for InMemoryUserRepository {
    async fn create_user(&mut self, user: UserModel) -> Result<UserModel, QueryDbError> {
        self.users.push(user.clone());
        Ok(user)
    }

    async fn get_user_by_id(&self, id: u32) -> Result<UserModel, QueryDbError> {
        if self.users.is_empty() {
            return Err(QueryDbError::new("No users found"));
        }
        self.users
            .iter()
            .find(|u| u.id_user == id)
            .cloned()
            .ok_or_else(|| QueryDbError::new("User not found"))
    }

    async fn get_user_by_name(&self, name: &str) -> Result<UserModel, QueryDbError> {
        if self.users.is_empty() {
            return Err(QueryDbError::new("No users found"));
        }
        println!("nombre objeto: {:?} y nombre: {}", self.users, name);
        self.users
            .iter()
            .find(|u| u.name_user == name.to_string())
            .cloned()
            .ok_or_else(|| QueryDbError::new("User not found"))
    }

    async fn get_user_by_session(&self, session: &str) -> Result<UserModel, QueryDbError> {
        if self.users.is_empty() {
            return Err(QueryDbError::new("No users found"));
        }
        self.users
            .iter()
            .find(|u| u.session == session)
            .cloned()
            .ok_or_else(|| QueryDbError::new("User not found"))
    }

    async fn update_user(&self, user: UserModel) -> Result<UserModel, QueryDbError> {
        Ok(user)
    }

    async fn delete_user(&mut self, id: u32) -> Result<(), QueryDbError> {
        if self.users.is_empty() {
            return Err(QueryDbError::new("No users found"));
        }
        self.users.retain(|u| u.id_user != id);
        Ok(())
    }
}
