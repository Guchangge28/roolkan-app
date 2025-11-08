use async_trait::async_trait;
use sqlx::{Row, SqlitePool};

use crate::domains::user::models::UserModel;
use crate::domains::user::repositories::UserRepository;
use crate::errors::QueryDbError;

pub struct SqliteUserRepository {
    pool: SqlitePool,
}

impl SqliteUserRepository {
    pub async fn new(pool: SqlitePool) -> Self {
        SqliteUserRepository { pool }
    }
}

#[async_trait]

impl UserRepository for SqliteUserRepository {
    async fn create_user(&mut self, user: UserModel) -> Result<UserModel, QueryDbError> {
        sqlx::query("INSERT INTO Users(name, password) VALUES(?,?)")
            .bind(&user.name_user)
            .bind(&user.password)
            .execute(&self.pool)
            .await
            .map_err(|_| QueryDbError::new("Query failed"))?;
        Ok(user)
    }

    async fn get_user_by_id(&self, id: u32) -> Result<UserModel, QueryDbError> {
        let row = sqlx::query("SELECT * FROM Users WHERE id = ?")
            .bind(id)
            .fetch_one(&self.pool)
            .await
            .map_err(|_| QueryDbError::new("Query failed"))?;
        let user = UserModel {
            id_user: row.get("id"),
            name_user: row.get("name"),
            password: row.get("password"),
            session: row.get("session"),
        };
        Ok(user)
    }

    async fn get_user_by_name(&self, name: &str) -> Result<UserModel, QueryDbError> {
        let row = sqlx::query("SELECT * FROM Users WHERE name = ?")
            .bind(name)
            .fetch_one(&self.pool)
            .await
            .map_err(|_| QueryDbError::new("Query failed"))?;
        let user = UserModel {
            id_user: row.get("id"),
            name_user: row.get("name"),
            password: row.get("password"),
            session: row.get("session"),
        };
        Ok(user)
    }

    async fn get_user_by_session(&self, session: &str) -> Result<UserModel, QueryDbError> {
        let row = sqlx::query("SELECT * FROM Users WHERE session = ?")
            .bind(session)
            .fetch_one(&self.pool)
            .await
            .map_err(|_| QueryDbError::new("Query failed"))?;
        let user = UserModel {
            id_user: row.get("id"),
            name_user: row.get("name"),
            password: row.get("password"),
            session: row.get("session"),
        };
        Ok(user)
    }

    async fn update_user(&self, user: UserModel) -> Result<UserModel, QueryDbError> {
        sqlx::query("UPDATE Users SET name = ?, password = ?, session = ? WHERE id = ?")
            .bind(&user.name_user)
            .bind(&user.password)
            .bind(&user.session)
            .bind(&user.id_user)
            .execute(&self.pool)
            .await
            .map_err(|_| QueryDbError::new("Query failed"))?;
        Ok(user)
    }

    async fn delete_user(&mut self, id: u32) -> Result<(), QueryDbError> {
        sqlx::query("DELETE FROM Users WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|_| QueryDbError::new("Query failed"))?;
        Ok(())
    }
}
