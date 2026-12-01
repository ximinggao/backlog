use actix_web::{App, HttpServer};

use auth_actix_server::api;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    println!("Starting auth server at http://127.0.0.1:8081");

    HttpServer::new(|| App::new().configure(api::views_factory))
        .workers(4)
        .bind("127.0.0.1:8081")?
        .run()
        .await
}
