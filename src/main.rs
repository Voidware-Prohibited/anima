use axum::{
    extract::State,
    http::StatusCode,
    middleware as axum_middleware,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use leptos::prelude::*;
use leptos_axum::{generate_route_list, LeptosRoutes};
use leptos_meta::MetaTags;
use sea_orm::{Database, DatabaseConnection};
use serde_json::json;
use tower_http::services::ServeDir;

mod app;
mod controllers;
mod entities;
mod middleware;

use app::*;
use controllers::server_crud::{self, AppState};
fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="UTF-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1.0" />

                <script src=" https://cdn.jsdelivr.net/npm/tailwindcss/dist/lib.min.js "></script>
                <link href=" https://cdn.jsdelivr.net/npm/tailwindcss/index.min.css " rel="stylesheet"/>
                <script src=" https://cdn.jsdelivr.net/npm/daisyui/index.min.js "></script>
                <link href=" https://cdn.jsdelivr.net/npm/daisyui/daisyui.min.css " rel="stylesheet"/>

                // Required for Leptos client-side WASM hydration (dropdowns, signals, etc.)
                <HydrationScripts options />
                <MetaTags />
            </head>
            <body class="bg-base-300 min-h-screen">
                <App />
            </body>
        </html>
    }
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    // 1. Spin up uniform SeaORM Database Pool Connections
    let db_url = std::env::var("DATABASE_URL")
        .expect("CRITICAL: DATABASE_URL must be set inside environment configuration matrix.");

    let db: DatabaseConnection = Database::connect(db_url)
        .await
        .expect("CRITICAL: Failed to initialize unified connection pool to backing database stack.");

    // 2. Load Full-Stack Framework Engine settings directly from Cargo.toml
    let conf = leptos::config::get_configuration(Some("Cargo.toml")).unwrap();
    let leptos_options = conf.leptos_options;
    let addr = leptos_options.site_addr;

    // 3. State tracker instantiates shared memory layers uniformly
    let shared_state = AppState {
        db,
        leptos_options: leptos_options.clone(),
    };

    let routes = generate_route_list(App);

    // 4. api_routes sub-router protected via HMAC middleware
    let api_routes = Router::new()
        .route("/servers", post(server_crud::update_server_status))
        .route("/servers/{id}", axum::routing::delete(server_crud::remove_server))
        .layer(axum_middleware::from_fn(middleware::hmac_verify_middleware));

    // Inside main(), after building `app`:
    let site_root = leptos_options.site_root.to_string();

    // 5. Assemble full application router
    let app = Router::new()
        .route("/api/v1/health", get(server_crud::health_check))
        .route("/api/v1/servers", get(server_crud::list_servers))
        .nest("/api/v1/secure", api_routes)
        .leptos_routes(&shared_state, routes, {
            let options = shared_state.leptos_options.clone();
            move || shell(options.clone())
        })
        .fallback_service(ServeDir::new(site_root))
        .with_state(shared_state);

    // Defaults to `site-addr` from Cargo.toml (127.0.0.1:8080) unless overridden by SERVER_BIND_ADDR
    let bind_addr =
        std::env::var("SERVER_BIND_ADDR").unwrap_or_else(|_| addr.to_string());
    let listener = tokio::net::TcpListener::bind(&bind_addr).await.unwrap();

    // Always prints the clickable URL even when RUST_LOG is unset
    println!("🌍 Game Orchestration Portal online at http://{}", bind_addr);
    tracing::info!("🌍 Game Orchestration Portal online at http://{}", bind_addr);

    axum::serve(listener, app).await.unwrap();
}
