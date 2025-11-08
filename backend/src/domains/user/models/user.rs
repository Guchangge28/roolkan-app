#[derive(Debug, Clone)]
pub struct UserModel {
    pub id_user: u32,
    pub name_user: String,
    pub password: String,
    pub session: String,
}

impl UserModel {
    pub fn new(id_user: u32, name_user: String, password: String, session: String) -> Self {
        UserModel {
            id_user,
            name_user,
            password,
            session,
        }
    }
}
