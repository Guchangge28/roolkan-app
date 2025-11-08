use std::collections::HashMap;
use std::fs::File;
use std::io::{Error, Read};

pub fn load_file(path: &str) -> Result<String, Error> {
    let mut file = File::open(path)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)
}

pub fn dotenv(path: &str) -> Result<HashMap<String, String>, std::io::Error> {
    let contents = load_file(path)?;

    let mut map = HashMap::new();
    for line in contents.lines() {
        let parts: Vec<&str> = line.split('=').collect();
        if parts.len() == 2 {
            map.insert(parts[0].trim().to_string(), parts[1].trim().to_string());
        }
    }

    Ok(map)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_file_works() {
        let contents = load_file(".env.example").unwrap();
        assert!(contents.contains("DB_HOST=localhost"));
        assert!(contents.contains("DB_USER=root"));
        assert!(contents.contains("DB_PASSWORD=password"));
        assert!(contents.contains("DB_PORT=3000"));
    }

    #[test]
    fn dotenv_works() {
        let env = dotenv(".env.example").unwrap();
        let db_host = env.get("DB_HOST").unwrap();
        let db_user = env.get("DB_USER").unwrap();
        let db_password = env.get("DB_PASSWORD").unwrap();
        let db_port = env.get("DB_PORT").unwrap();
        assert_eq!(db_host, "localhost");
        assert_eq!(db_user, "root");
        assert_eq!(db_password, "password");
        assert_eq!(db_port, "3000");
    }
}
