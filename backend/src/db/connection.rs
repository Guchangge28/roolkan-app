use sqlx::Result;
use sqlx::sqlite::SqlitePool;

pub async fn connect_db() -> Result<SqlitePool> {
    let pool = SqlitePool::connect("sqlite://mi_base.db").await?;
    Ok(pool)
}
