use axum::{extract::{State, Path, FromRef}, Json, http::StatusCode};
use axum::response::IntoResponse;
use sea_orm::{*};
use uuid::Uuid;
use crate::entities::server_status;
use leptos::prelude::LeptosOptions;
use serde_json::json;
// ✨ Import LeptosOptions


#[derive(Clone, FromRef)]
pub struct AppState {
    pub db: DatabaseConnection,
    pub leptos_options: LeptosOptions, // ✨ Add this field
}

pub async fn health_check(State(state): State<AppState>) -> impl IntoResponse {
    match state.db.ping().await {
        Ok(_) => (
            StatusCode::OK,
            Json(json!({
                "status": "healthy",
                "database": "connected",
                "service": env!("CARGO_PKG_NAME"),
                "version": env!("CARGO_PKG_VERSION"),
            })),
        ),
        Err(err) => {
            tracing::error!("Health check database ping failed: {}", err);
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({
                    "status": "degraded",
                    "database": "disconnected",
                    "error": err.to_string(),
                })),
            )
        }
    }
}

// CREATE / UPDATE: Real-time telemetry sink
pub async fn update_server_status(
    State(state): State<AppState>,
    Json(payload): Json<server_status::Model>,
) -> Result<Json<server_status::Model>, StatusCode> {
    let db = &state.db;

    let active_model = server_status::ActiveModel {
        server_id: Set(payload.server_id),
        server_name: Set(payload.server_name),
        current_players: Set(payload.current_players),
        max_players: Set(payload.max_players),
        tick_rate: Set(payload.tick_rate),
        status: Set(payload.status),
        updated_at: Set(chrono::Utc::now()),
    };

    // ✨ FIX: Replace `.update_all()` with explicit updates via `.update_columns()`
    let on_conflict = sea_orm::sea_query::OnConflict::column(server_status::Column::ServerId)
        .update_columns([
            server_status::Column::ServerName,
            server_status::Column::CurrentPlayers,
            server_status::Column::MaxPlayers,
            server_status::Column::TickRate,
            server_status::Column::Status,
            server_status::Column::UpdatedAt,
        ])
        .to_owned();

    let res = server_status::Entity::insert(active_model)
        .on_conflict(on_conflict)
        .exec_with_returning(db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(res))
}

// READ: Fetch all game servers metrics
pub async fn list_servers(State(state): State<AppState>) -> Result<Json<Vec<server_status::Model>>, StatusCode> {
    let servers = server_status::Entity::find().all(&state.db).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(servers))
}

// DELETE: Decommission server instance
pub async fn remove_server(
    State(state): State<AppState>,
    Path(server_id): Path<Uuid>,
) -> StatusCode {
    let res = server_status::Entity::delete_by_id(server_id).exec(&state.db).await;
    match res {
        Ok(res) if res.rows_affected > 0 => StatusCode::NO_CONTENT,
        _ => StatusCode::NOT_FOUND,
    }
}
