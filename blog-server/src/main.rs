mod application;
mod data;
mod domain;
mod infrastructure;
mod presentation;

use std::sync::Arc;

use crate::{
    application::{auth_service::AuthService, post_service::PostService},
    data::{post_repository::PostgresPostRepository, user_repository::PostgresUserRepository},
    infrastructure::{
        database::{create_pool, run_migrations},
        jwt::JwtService,
        logging::init_logging,
    },
    presentation::{handlers, middleware::jwt_validator},
};

use actix_cors::Cors;
use actix_web::{
    App, HttpServer,
    middleware::{DefaultHeaders, Logger},
    web,
};
use actix_web_httpauth::middleware::HttpAuthentication;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    init_logging();
    // TODO config
    let pool = create_pool("postgresql://postgres:postgres@localhost/blog_db")
        .await
        .expect("Failed to connect to DB");

    run_migrations(&pool)
        .await
        .expect("Failed to run migrations");

    let user_repo = Arc::new(PostgresUserRepository::new(pool.clone()));
    let post_repo = Arc::new(PostgresPostRepository::new(pool.clone()));

    let auth_service = AuthService::new(Arc::clone(&user_repo), JwtService::new("secret"));
    let post_service = PostService::new(Arc::clone(&post_repo));
    let jwt_service = JwtService::new("secret");

    HttpServer::new(move || {
        let cors = build_cors();
        let auth = HttpAuthentication::bearer(jwt_validator);

        App::new()
            .wrap(Logger::default())
            .wrap(
                DefaultHeaders::new()
                    .add(("X-Content-Type-Options", "nosniff"))
                    .add(("Referrer-Policy", "no-referrer"))
                    .add(("Permissions-Policy", "geolocation=()"))
                    .add(("Cross-Origin-Opener-Policy", "same-origin")),
            )
            .wrap(cors)
            .app_data(web::Data::new(auth_service.clone()))
            .app_data(web::Data::new(post_service.clone()))
            .app_data(web::Data::new(jwt_service.clone()))
            .service(
                web::scope("/api")
                    .service(handlers::public::scope())
                    .service(
                        web::scope("")
                            .wrap(auth)
                            .service(handlers::protected::scope()),
                    ),
            )
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}

fn build_cors() -> Cors {
    let mut cors = Cors::default()
        .allowed_methods(vec!["GET", "POST", "PUT", "DELETE", "OPTIONS"])
        .allow_any_header()
        .supports_credentials()
        .max_age(3600);

    for origin in vec!["http://127.0.0.1:8080", "http://localhost:8080"].iter() {
        cors = cors.allowed_origin(origin);
    }

    cors
}
