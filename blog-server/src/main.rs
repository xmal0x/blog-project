mod domain;
mod infrastructure;
mod presentation;

use crate::infrastructure::database::{create_pool, run_migrations};

use actix_web::{App, HttpServer, web};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // TODO config
    let pool = create_pool("database_url")
        .await
        .expect("Failed to connect to DB");

    run_migrations(&pool)
        .await
        .expect("Failed to run migrations")
}
