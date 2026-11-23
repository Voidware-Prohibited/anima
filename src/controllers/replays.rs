use axum::{
    body::Body,
    extract::{Multipart, Path, State},
    http::{header, StatusCode},
    response::IntoResponse,
    Json,
};
use axum::http::header::{HeaderValue};
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};
use std::sync::Arc;
use tokio::fs::File;
use tokio::io::AsyncWriteExt;
use tokio_util::io::ReaderStream;
use uuid::Uuid;

use crate::auth::{AppState, CurrentUser, RequireAdmin};
use crate::entities::{replay, user::Role};
use crate::entities::replay::{Entity as Replay};

// PUBLIC: List public replays
pub async fn list_public_replays(State(state): State<AppState>) -> Result<Json<Vec<replay::Model>>, StatusCode> {
    let replays = Replay::find()
        .filter(replay::Column::IsPublic.eq(true))
        .all(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(replays))
}

// PROTECTED: Stream upload replay file
#[axum::debug_handler]
pub async fn upload_replay(
    CurrentUser(user): CurrentUser,
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Result<Json<replay::Model>, StatusCode> {
    let replay_id = Uuid::new_v4();
    let file_path = format!("{}/{}.replay", state.storage_dir, replay_id);
    let mut title = String::from("Untitled Replay");
    let mut map_name = String::from("Unknown");

    while let Some(mut field) = multipart
        .next_field()
        .await
        .map_err(|_| StatusCode::BAD_REQUEST)?
    {
        let field_name = field.name().unwrap_or_default().to_string();
        match field_name.as_str() {
            "title" => {
                if let Ok(val) = field.text().await {
                    title = val;
                }
            }
            "map_name" => {
                if let Ok(val) = field.text().await {
                    map_name = val;
                }
            }
            "file" => {
                let mut file = File::create(&file_path)
                    .await
                    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
                while let Some(chunk) = field
                    .chunk()
                    .await
                    .map_err(|_| StatusCode::BAD_REQUEST)?
                {
                    file.write_all(&chunk)
                        .await
                        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
                }
            }
            _ => {}
        }
    }

    let new_replay = replay::ActiveModel {
        id: Set(replay_id),
        uploader_id: Set(user.id),
        title: Set(title),
        map_name: Set(map_name),
        storage_path: Set(file_path),
        is_public: Set(true),
        synced_external: Set(false),
        created_at: Set(chrono::Utc::now()),
    };

    let saved = new_replay
        .insert(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(saved))
}


// PUBLIC (if public) or PROTECTED: Stream download
pub async fn download_replay(
    Path(id): Path<Uuid>,
    maybe_user: Option<CurrentUser>, // Optional auth extractor
    State(state): State<AppState>,
) -> Result<impl IntoResponse, StatusCode> {
    let replay = replay::Entity::find_by_id(id)
        .one(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    if !replay.is_public {
        let user = maybe_user.ok_or(StatusCode::UNAUTHORIZED)?.0;
        if user.id != replay.uploader_id && user.role < Role::Moderator {
            return Err(StatusCode::FORBIDDEN);
        }
    }

    let content_disposition = HeaderValue::from_str(&format!(
        "attachment; filename=\"{}.replay\"",
        replay.id
    ))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let file = File::open(&replay.storage_path).await.map_err(|_| StatusCode::NOT_FOUND)?;
    let stream = ReaderStream::new(file);
    let body = Body::from_stream(stream);

    Ok((
        [
            (header::CONTENT_TYPE, HeaderValue::from_static("application/octet-stream")),
            (header::CONTENT_DISPOSITION, content_disposition),
        ],
        body,
    ))
}

// PROTECTED (Owner or Admin): Modify metadata
#[derive(serde::Deserialize)]
pub struct UpdateReplayReq {
    pub title: Option<String>,
    pub is_public: Option<bool>,
}

pub async fn update_replay(
    Path(id): Path<Uuid>,
    CurrentUser(user): CurrentUser,
    State(state): State<AppState>,
    Json(payload): Json<UpdateReplayReq>,
) -> Result<Json<replay::Model>, StatusCode> {
    let existing = replay::Entity::find_by_id(id)
        .one(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    if existing.uploader_id != user.id && user.role < Role::Admin {
        return Err(StatusCode::FORBIDDEN);
    }

    let mut active: replay::ActiveModel = existing.into();
    if let Some(t) = payload.title { active.title = Set(t); }
    if let Some(p) = payload.is_public { active.is_public = Set(p); }

    let updated = active.update(&state.db).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(updated))
}

// ADMIN ONLY: Delete replay record and file
pub async fn delete_replay(
    Path(id): Path<Uuid>,
    RequireAdmin(_admin): RequireAdmin,
    State(state): State<AppState>,
) -> Result<StatusCode, StatusCode> {
    let existing = replay::Entity::find_by_id(id)
        .one(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    let _ = tokio::fs::remove_file(&existing.storage_path).await;
    replay::Entity::delete_by_id(id).exec(&state.db).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(StatusCode::NO_CONTENT)
}
