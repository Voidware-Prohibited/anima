use axum::{
    extract::{FromRequestParts, FromRef, OptionalFromRequestParts},
    http::{request::Parts, StatusCode},
};
use sea_orm::{DatabaseConnection, EntityTrait};
use std::sync::Arc;
use std::convert::Infallible;
use leptos::prelude::LeptosOptions;
use tower_sessions::Session;
use uuid::Uuid;
use crate::config::AppConfig;
use crate::entities::user::{self, Role};

#[derive(Clone, FromRef)]
pub struct AppState {
    pub db: DatabaseConnection,
    #[from_ref(skip)]
    pub hmac_secret: String,
    #[from_ref(skip)]
    pub external_api_url: String,
    #[from_ref(skip)]
    pub storage_dir: String,
    pub leptos_options: LeptosOptions,
    pub config: Arc<AppConfig>,
}

// Extractor for any logged-in user
pub struct CurrentUser(pub user::Model);

impl FromRequestParts<AppState> for CurrentUser {
    type Rejection = StatusCode;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let session = Session::from_request_parts(parts, state)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        let user_id: Uuid = session
            .get("user_id")
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
            .ok_or(StatusCode::UNAUTHORIZED)?;

        let user = user::Entity::find_by_id(user_id)
            .one(&state.db)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
            .ok_or(StatusCode::UNAUTHORIZED)?;

        Ok(CurrentUser(user))
    }
}

// Extractor requiring Admin role (or higher)
pub struct RequireAdmin(pub user::Model);

impl FromRequestParts<AppState> for RequireAdmin {
    type Rejection = StatusCode;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let CurrentUser(user) =
            <CurrentUser as FromRequestParts<AppState>>::from_request_parts(parts, state).await?;
        if user.role >= Role::Admin {
            Ok(RequireAdmin(user))
        } else {
            Err(StatusCode::FORBIDDEN)
        }
    }
}

impl OptionalFromRequestParts<AppState> for CurrentUser {
    type Rejection = Infallible;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Option<Self>, Self::Rejection> {
        Ok(
            <Self as FromRequestParts<AppState>>::from_request_parts(parts, state)
                .await
                .ok(),
        )
    }
}
