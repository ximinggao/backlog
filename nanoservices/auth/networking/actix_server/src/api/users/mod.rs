use actix_web::web::{ServiceConfig, get, post, scope};
use auth_dal::users::descriptors::SqlxPostgresDescriptor;

pub mod create;
pub mod get;

pub fn users_factory(app: &mut ServiceConfig) {
    app.service(scope("/api/v1/users").route(
        "create",
        post().to(create::create::<SqlxPostgresDescriptor>),
    ))
    .route(
        "get",
        get().to(get::get_by_unique_id::<SqlxPostgresDescriptor>),
    );
}
