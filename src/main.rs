#[cfg(feature = "ssr")]
fn main() {
    // Deeply nested Leptos views need more stack than tokio's 2 MiB default, especially in debug builds.
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .thread_stack_size(16 * 1024 * 1024)
        .build()
        .expect("tokio runtime")
        .block_on(serve());
}

#[cfg(feature = "ssr")]
async fn serve() {
    use flarearc::server::{routes, AppState, Config};
    use leptos::prelude::*;

    let _ = dotenvy::dotenv();
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    let cfg = match Config::from_env() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Configuration error: {e}");
            std::process::exit(2);
        }
    };
    if cfg.dev_fixture {
        tracing::warn!("DEVELOPMENT FIXTURE MODE: Cloudflare calls are answered locally. Never use this in production.");
    }
    let conf = get_configuration(None).expect("leptos configuration");
    let addr = conf.leptos_options.site_addr;
    let opts = conf.leptos_options;
    let app = match AppState::new(cfg) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("Startup error: {e}");
            std::process::exit(2);
        }
    };
    routes::spawn_cleanup(app.clone());
    let router = routes::build(app, opts);
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("bind address");
    tracing::info!("FlareArc listening on http://{addr}");
    axum::serve(listener, router.into_make_service())
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
        .expect("server");
}

#[cfg(not(feature = "ssr"))]
pub fn main() {}
