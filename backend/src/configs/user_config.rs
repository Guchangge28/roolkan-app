use crate::domains::user::controllers::auth_controller::{login, register};
use actix_web::web;

pub fn user_config(app: &mut web::ServiceConfig) {
    app.service(login).service(register);
}
