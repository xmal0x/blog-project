use tracing_log::LogTracer;
use tracing_subscriber::{EnvFilter, fmt};

pub fn init_logging() {
    LogTracer::init().expect("failed to init log tracer");

    let filter = EnvFilter::try_from_default_env()
        .or_else(|_| EnvFilter::try_new("info,actix_web=info,actix_web::middleware::logger=info"))
        .unwrap();

    let subscriber = fmt().with_env_filter(filter).with_target(true).finish();

    let _ = tracing::subscriber::set_global_default(subscriber);
}
