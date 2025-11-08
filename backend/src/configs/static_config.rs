use actix_files::Files;
use actix_web::web;
pub fn static_config(cfg: &mut web::ServiceConfig) {
    cfg.service(Files::new("/static", "static").show_files_listing());
}
