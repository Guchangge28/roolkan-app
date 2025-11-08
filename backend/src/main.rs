use actix_web::{App, HttpServer, web};
use backend::configs::{static_config, user_config};
use backend::db::connect_db;
use backend::domains::user::repositories::{InMemoryUserRepository, SqliteUserRepository};
use backend::domains::user::services::DefaultAuthService;
// use dotenv;
use std::sync::Mutex;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("Server started at http://127.0.0.1:8080");
    let pool = connect_db().await.unwrap();
    let _repo = SqliteUserRepository::new(pool);
    let repo = InMemoryUserRepository::new();
    let repo_data = web::Data::new(Mutex::new(repo));
    let auth_service = DefaultAuthService::new(repo_data.clone());
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(auth_service.clone()))
            .service(web::scope("/api").configure(user_config))
            .configure(static_config)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
