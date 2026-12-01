pub mod auth;
pub mod users;

pub fn views_factory(app: &mut actix_web::web::ServiceConfig) {
    auth::auth_factory(app);
    users::users_factory(app);
}
