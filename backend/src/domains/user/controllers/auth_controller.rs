use actix_web::{Responder, get, post, web};

use crate::domains::user::{
    repositories::InMemoryUserRepository,
    services::{AuthService, DefaultAuthService},
};

#[get("/login/{user}/{password}")]
pub async fn login(
    user: web::Path<(String, String)>,
    service: web::Data<DefaultAuthService<InMemoryUserRepository>>,
) -> impl Responder {
    let (user_name, password) = user.into_inner();
    match service.login(&user_name, &password).await {
        Ok(user) => format!("Login successful for user: {}", user.id_user),
        Err(err) => format!("Login failed: {}", err),
    }
}

#[post("/register/{user}/{password}")]
pub async fn register(
    user: web::Path<(String, String)>,
    service: web::Data<DefaultAuthService<InMemoryUserRepository>>,
) -> impl Responder {
    let (user_name, password) = user.into_inner();
    match service.register(&user_name, &password).await {
        Ok(user) => format!("Registration successful for user: {}", user.id_user),
        Err(err) => format!("Registration failed: {}", err),
    }
}
