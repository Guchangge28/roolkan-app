use std::fmt::Display;

use actix_web::ResponseError;

#[derive(Debug)]
pub struct AuthError {
    message: String,
}

impl AuthError {
    pub fn new(msg: &str) -> Self {
        AuthError {
            message: msg.to_string(),
        }
    }
}

impl Display for AuthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Error de Authentication: {}", self.message)
    }
}

impl ResponseError for AuthError {}
