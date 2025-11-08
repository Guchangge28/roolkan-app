use actix_web::ResponseError;

#[derive(Debug)]
pub struct BadRequestError {
    message: String,
}

impl BadRequestError {
    pub fn new(message: &str) -> Self {
        BadRequestError {
            message: message.to_string(),
        }
    }
}

impl std::fmt::Display for BadRequestError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Bad Request: {}", self.message)
    }
}

impl ResponseError for BadRequestError {}
