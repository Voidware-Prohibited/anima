use axum::{extract::{Path, State}, http::StatusCode};
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use oauth2::reqwest;
use uuid::Uuid;
use sea_orm::{ActiveModelTrait, EntityTrait, Set};

use crate::auth::{AppState, RequireAdmin};
use crate::entities::replay;

type HmacSha256 = Hmac<Sha256>;

pub async fn push_replay_to_external_api(
    Path(id): Path<Uuid>,
    RequireAdmin(_admin): RequireAdmin,
    State(state): State<AppState>,
) -> Result<StatusCode, StatusCode> {
    let replay = replay::Entity::find_by_id(id)
        .one(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    let file_bytes = tokio::fs::read(&replay.storage_path)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let timestamp = chrono::Utc::now().timestamp().to_string();

    // Sign: "{timestamp}.{replay_id}.{raw_bytes}"
    let mut mac = HmacSha256::new_from_slice(state.hmac_secret.as_bytes())
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    mac.update(timestamp.as_bytes());
    mac.update(b".");
    mac.update(replay.id.to_string().as_bytes());
    mac.update(b".");
    mac.update(&file_bytes);

    let signature = hex::encode(mac.finalize().into_bytes());

    let client = reqwest::Client::new();
    let res = client
        .post(&state.external_api_url)
        .header("X-Replay-Id", replay.id.to_string())
        .header("X-Timestamp", &timestamp)
        .header("X-Signature", format!("sha256={}", signature))
        .header("Content-Type", "application/octet-stream")
        .body(file_bytes)
        .send()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;

    if !res.status().is_success() {
        return Err(StatusCode::BAD_GATEWAY);
    }

    let mut active: replay::ActiveModel = replay.into();
    active.synced_external = Set(true);
    active.update(&state.db).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(StatusCode::OK)
}
