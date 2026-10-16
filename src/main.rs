use axum::{
    middleware as axum_middleware,
    routing::{get, post},
    Router,
};
use leptos::prelude::*;
use leptos_meta::MetaTags;
use leptos_axum::{generate_route_list, LeptosRoutes};
use sea_orm::{Database, DatabaseConnection};

mod app;
mod controllers;
mod entities;
mod middleware;

use app::*;
use controllers::server_crud::{self, AppState};

fn shell(_options: LeptosOptions) -> impl IntoView {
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

    // 🗄️ 1. Spin up uniform SeaORM Database Pool Connections
    let db_url = std::env::var("DATABASE_URL")
        .expect("CRITICAL: DATABASE_URL must be set inside environment configuration matrix.");

    let db: DatabaseConnection = Database::connect(db_url)
        .await
        .expect("CRITICAL: Failed to initialize unified connection pool to backing database stack.");

    // 🌐 2. Load Full-Stack Framework Engine settings directly from Cargo.toml
    let conf = leptos::config::get_configuration(Some("Cargo.toml")).unwrap();
    let leptos_options = conf.leptos_options;

    // ✨ FIX: State tracker instantiates shared memory layers uniformly now
    let shared_state = AppState {
        db,
        leptos_options: leptos_options.clone()
    };

    let routes = generate_route_list(App);

    // ✨ FIX: api_routes sub-router is re-declared cleanly and protected via HMACS
    let api_routes = Router::new()
        .route("/servers", post(server_crud::upsert_server_status))
        .route("/servers/{id}", axum::routing::delete(server_crud::remove_server))
        .layer(axum_middleware::from_fn(middleware::hmac_verify_middleware));

    // 🌐 3. Assemble full application router network tree layers
    let app = Router::new()
        .route("/api/v1/servers", get(server_crud::list_servers))
        .nest("/api/v1/secure", api_routes)
        .leptos_routes(&shared_state, routes, {
            let options = shared_state.leptos_options.clone();
            move || shell(options.clone())
        })
        .with_state(shared_state);

    let bind_addr = std::env::var("SERVER_BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".to_string());
    let listener = tokio::net::TcpListener::bind(&bind_addr).await.unwrap();

    tracing::info!("🎮 Game Orchestration Portal online at http://{}", bind_addr);
    axum::serve(listener, app).await.unwrap();
}
