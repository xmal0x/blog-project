mod domain;
mod infrastructure;
mod presentation;

use crate::{
    infrastructure::{
        database::{create_pool, run_migrations},
        logging::init_logging,
    },
    presentation::handlers,
};

use actix_cors::Cors;
use actix_web::{App, HttpServer, middleware::Logger, web};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    init_logging();
    // TODO config
    // let pool = create_pool("database_url")
    //     .await
    //     .expect("Failed to connect to DB");

    // run_migrations(&pool)
    //     .await
    //     .expect("Failed to run migrations");

    HttpServer::new(move || {
        let cors = build_cors();
        App::new()
            .wrap(Logger::default())
            .wrap(cors)
            .service(web::scope("/api").service(handlers::public::scope()))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}

fn build_cors() -> Cors {
    let mut cors = Cors::default()
        .allowed_methods(vec!["GET", "POST"])
        .allowed_headers(vec![
            actix_web::http::header::CONTENT_TYPE,
            actix_web::http::header::AUTHORIZATION,
        ])
        .supports_credentials()
        .max_age(3600);

    for origin in vec!["http://127.0.0.1:8080", "http://localhost:8080"].iter() {
        cors = cors.allowed_origin(origin);
    }

    cors
}
