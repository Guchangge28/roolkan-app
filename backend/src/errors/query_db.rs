#[derive(Debug)]

pub struct QueryDbError {
    message: String,
}

impl QueryDbError {
    pub fn new(message: &str) -> Self {
        QueryDbError {
            message: message.to_string(),
        }
    }
}

impl std::fmt::Display for QueryDbError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Query DB Error: {}", self.message)
    }
}

impl std::error::Error for QueryDbError {}
