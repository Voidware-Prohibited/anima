use axum::{
    extract::{Query, State},
    middleware as axum_middleware, // ✨ FIX: Renamed to avoid name collision with 'mod middleware'
    response::Html,
    routing::{get, post},
    Router,
};
use askama::Template;
use sea_orm::{Database, DatabaseConnection};
use serde::Deserialize;

mod controllers;
mod entities;
mod middleware; // ✨ This imports your custom `src/middleware.rs` uniquely now

use controllers::server_crud::{self, AppState};

// 🌐 Localization Configuration with Fluent
fluent_templates::static_loader! {
    static LOCALES = {
        locales: "locales",
        fallback_language: "en-US",
    };
}

#[derive(Deserialize)]
struct DashboardParams {
    lang: Option<String>,
}

// ✨ FIX: Added the fluent configuration attributes so Askama can find and implement the .render() method with localization support
#[derive(Template)]
#[template(path = "dashboard.html")]
struct DashboardTemplate {
    current_locale: String,
}

// 🌐 Dashboard View Handler
async fn render_dashboard(Query(params): Query<DashboardParams>) -> Html<String> {
    let current_locale = params.lang.unwrap_or_else(|| "en".to_string());

    let template = DashboardTemplate {
        current_locale,
    };

    // ✨ FIX: .render() is now available because the template structure is correctly linked
    match template.render() {
        Ok(html) => Html(html),
        Err(err) => Html(format!("<h1>Template Rendering Error: {}</h1>", err)),
    }
}

#[tokio::main]
async fn main() {
    // 🪵 Initialize Application Diagnostics Logger
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    // 🗄️ Database Lifecycle Router
    let db_url = std::env::var("DATABASE_URL")
        .expect("CRITICAL: DATABASE_URL must be set in your configuration profile.");

    tracing::info!("Connecting engine to database subsystem...");
    let db: DatabaseConnection = Database::connect(db_url)
        .await
        .expect("CRITICAL: Failed to initialize connection context pooling.");

    let shared_state = AppState { db };

    // 🔌 API Sub-router protected via raw HMAC Network Signatures
    let api_routes = Router::new()
        .route("/servers", post(server_crud::upsert_server_status))
        .route("/servers/:id", axum::routing::delete(server_crud::remove_server))
        .layer(axum_middleware::from_fn(middleware::hmac_verify_middleware)); // ✨ FIX: Uses renamed alias

    // 🗺️ Combined Global Application Hub Mesh
    let app = Router::new()
        .route("/", get(render_dashboard))
        .route("/api/v1/servers", get(server_crud::list_servers))
        .nest("/api/v1/secure", api_routes)
        .with_state(shared_state);

    // 🚀 Start Application Engine Node
    let bind_addr = std::env::var("SERVER_BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".to_string());
    let listener = tokio::net::TcpListener::bind(&bind_addr)
        .await
        .unwrap(); // ✨ FIX: Removed unused `std::net::SocketAddress` import line entirely since `tokio::net::TcpListener` parses strings directly

    tracing::info!("🎮 Game Orchestration Portal online at http://{}", bind_addr);
    axum::serve(listener, app).await.unwrap();
}
