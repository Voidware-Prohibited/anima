#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() {
    use axum::{
        extract::DefaultBodyLimit,
        middleware as axum_middleware,
        routing::{delete, get, patch, post},
        Router,
    };
    use leptos::prelude::*;
    use leptos_axum::{generate_route_list, LeptosRoutes};
    use sea_orm::{Database, DatabaseConnection};
    use std::sync::Arc;
    use tower_http::services::ServeDir;
    use tower_sessions::{MemoryStore, SessionManagerLayer};

    use anima::{
        app::{shell, App},
        auth::AppState,
        config::AppConfig,
        controllers,
        middleware,
    };

    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    // 1. Load application configuration from config.toml (with APP_ env overrides)
    let app_config = Arc::new(
        AppConfig::load().expect("CRITICAL: Failed to load config.toml"),
    );

    // 2. Spin up uniform SeaORM Database Pool Connections
    let db_url = std::env::var("DATABASE_URL")
        .expect("CRITICAL: DATABASE_URL must be set inside environment configuration matrix.");

    use migration::{Migrator, MigratorTrait};

    let db: DatabaseConnection = Database::connect(db_url)
        .await
        .expect("CRITICAL: Failed to initialize unified connection pool to backing database stack.");

    // 1. Apply any pending database migrations
    Migrator::up(&db, None)
        .await
        .expect("CRITICAL: Failed running database migrations");

    // Seeds the default admin user if it doesn't exist yet
    anima::auth::ensure_default_admin(&db).await;

    // 3. Load Full-Stack Framework Engine settings directly from Cargo.toml
    let conf = leptos::config::get_configuration(Some("Cargo.toml")).unwrap();
    let leptos_options = conf.leptos_options;
    let addr = leptos_options.site_addr;

    // 4. Unified AppState (Clone + FromRef) for both Axum handlers and Leptos SSR
    let shared_state = AppState {
        db,
        hmac_secret: std::env::var("HMAC_SECRET")
            .unwrap_or_else(|_| "dev-secret-change-me".into()),
        external_api_url: std::env::var("EXTERNAL_API_URL")
            .unwrap_or_else(|_| "https://example.com".into()),
        storage_dir: std::env::var("STORAGE_DIR")
            .unwrap_or_else(|_| "./replay_storage".into()),
        leptos_options: leptos_options.clone(),
        config: app_config.clone(),
    };

    // Session layer (swap MemoryStore with PostgresStore in production)
    let session_store = MemoryStore::default();
    let session_layer = SessionManagerLayer::new(session_store).with_secure(false);

    let routes = generate_route_list(App);

    // 5a. Machine-to-machine routes protected via incoming HMAC middleware
    let hmac_api_routes = Router::new()
        .route("/servers", post(controllers::server_crud::update_server_status))
        .route("/servers/{id}", delete(controllers::server_crud::remove_server))
        .layer(axum_middleware::from_fn(middleware::hmac_verify_middleware));

    // 5b. Public replay & server API routes (no session required)
    let public_api_routes = Router::new()
        .route("/health", get(controllers::server_crud::health_check))
        .route("/servers", get(controllers::server_crud::list_servers))
        .route("/replays", get(controllers::replays::list_public_replays))
        .route("/replays/{id}/download", get(controllers::replays::download_replay));

    // 5c. User/Admin session-protected replay API routes
    // (Auth & RBAC enforced via CurrentUser / RequireAdmin extractors)
    let protected_replay_routes = Router::new()
        .route("/replays", post(controllers::replays::upload_replay))
        .route("/replays/{id}", patch(controllers::replays::update_replay))
        .route("/replays/{id}", delete(controllers::replays::delete_replay))
        .route("/replays/{id}/sync", post(controllers::hmac_sync::push_replay_to_external_api));

    let site_root = leptos_options.site_root.to_string();

    // 6. Assemble full application router
    let app = Router::new()
        .route("/auth/oauth/login", get(controllers::oauth::oauth_login))
        .route("/auth/oauth/callback", get(controllers::oauth::oauth_callback))
        .nest("/api/v1", public_api_routes)
        .nest("/api/v1", protected_replay_routes)
        .nest("/api/v1/secure", hmac_api_routes)
        .leptos_routes_with_context(
            &shared_state,
            routes,
            {
                let config = app_config.clone();
                let state = shared_state.clone();
                move || {
                    provide_context(config.clone());
                    provide_context(state.clone());
                }
            },
            {
                let options = shared_state.leptos_options.clone();
                move || shell(options.clone())
            },
        )
        .fallback_service(ServeDir::new(site_root))
        // Allow large replay uploads (e.g., 100 MB)
        .layer(DefaultBodyLimit::max(100 * 1024 * 1024))
        // Apply session layer across BOTH API routes and Leptos SSR pages/server functions
        .layer(session_layer)
        .with_state(shared_state);

    // Defaults to `site-addr` from Cargo.toml (127.0.0.1:8080) unless overridden by SERVER_BIND_ADDR
    let bind_addr =
        std::env::var("SERVER_BIND_ADDR").unwrap_or_else(|_| addr.to_string());
    let listener = tokio::net::TcpListener::bind(&bind_addr).await.unwrap();

    println!("🌍 {} online at http://{}", app_config.site.title, bind_addr);
    tracing::info!("🌍 {} online at http://{}", app_config.site.title, bind_addr);

    axum::serve(listener, app).await.unwrap();
}

#[cfg(not(feature = "ssr"))]
pub fn main() {}
