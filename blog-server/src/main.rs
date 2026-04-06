mod application;
mod data;
mod domain;
mod infrastructure;
mod presentation;

use std::{net::SocketAddr, sync::Arc};
use tonic::transport::Server;

use crate::{
    application::{auth_service::AuthService, post_service::PostService},
    blog::blog_service_server::BlogServiceServer,
    data::{post_repository::PostgresPostRepository, user_repository::PostgresUserRepository},
    infrastructure::{
        config::AppConfig,
        cors::build_cors,
        database::{create_pool, run_migrations},
        jwt::JwtService,
        logging::init_logging,
    },
    presentation::{grpc_service::BlogGrpcService, handlers, middleware::jwt_validator},
};

use actix_web::{
    App, HttpServer,
    middleware::{DefaultHeaders, Logger},
    web,
};
use actix_web_httpauth::middleware::HttpAuthentication;

pub mod blog {
    tonic::include_proto!("blog");
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    init_logging();

    let config = AppConfig::from_env().expect("invalid configuration");

    let pool = create_pool(&config.database_url)
        .await
        .expect("Failed to connect to DB");

    run_migrations(&pool)
        .await
        .expect("Failed to run migrations");

    let user_repo = Arc::new(PostgresUserRepository::new(pool.clone()));
    let post_repo = Arc::new(PostgresPostRepository::new(pool.clone()));

    let auth_service = Arc::new(AuthService::new(
        Arc::clone(&user_repo),
        JwtService::new(&config.jwt_secret),
    ));
    let post_service = Arc::new(PostService::new(Arc::clone(&post_repo)));
    let jwt_service = JwtService::new(&config.jwt_secret);

    let config_data = config.clone();
    // TODO move to config
    let addr = format!("{}:{}", &config.grpc_host, &config.grpc_port)
        .parse()
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
    let grpc = build_grpc(addr, Arc::clone(&auth_service), Arc::clone(&post_service));

    let http = HttpServer::new(move || {
        let cors = build_cors(&config_data);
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
            .app_data(web::Data::new(Arc::clone(&auth_service)))
            .app_data(web::Data::new(Arc::clone(&post_service)))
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
    .bind((config.host.as_str(), config.port))?
    .run();

    tokio::select! {
        res = http => {
            if let Err(e) = res {
                tracing::error!("HTTP server error: {}", e);
            } else {
                tracing::info!("HTTP server stopped");
            }
        }
        res = grpc => {
            if let Err(e) = res {
                tracing::error!("gRPC server error: {}", e);
            } else {
                tracing::info!("gRPC server stopped");
            }
        }
    }

    Ok(())
}

fn build_grpc(
    addr: SocketAddr,
    auth_service: Arc<AuthService<PostgresUserRepository>>,
    post_service: Arc<PostService<PostgresPostRepository>>,
) -> impl Future<Output = Result<(), tonic::transport::Error>> {
    let grpc_server = BlogGrpcService::new(auth_service, post_service);

    Server::builder()
        .add_service(BlogServiceServer::new(grpc_server))
        .serve(addr)
}
