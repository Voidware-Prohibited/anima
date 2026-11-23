use leptos::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UserDto {
    pub id: String,
    pub username: String,
    pub avatar_url: Option<String>,
    pub is_admin: bool,
}
#[server(GetCurrentUser, "/api")]
pub async fn get_current_user() -> Result<Option<UserDto>, ServerFnError> {
    use crate::auth::AppState;
    use crate::entities::user::{self, Role};
    use leptos_axum::extract;
    use sea_orm::EntityTrait;
    use tower_sessions::Session;
    use uuid::Uuid;

    let state = use_context::<AppState>()
        .ok_or_else(|| ServerFnError::new("Missing AppState in Leptos context"))?;

    let session = extract::<Session>()
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    let Some(user_id) = session
        .get::<Uuid>("user_id")
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
    else {
        return Ok(None);
    };

    let Some(user) = user::Entity::find_by_id(user_id)
        .one(&state.db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
    else {
        return Ok(None);
    };

    Ok(Some(UserDto {
        id: user.id.to_string(),
        username: user.username,
        avatar_url: user.avatar_url,
        is_admin: user.role >= Role::Admin,
    }))
}

#[server(LogoutUser, "/api")]
pub async fn logout_user() -> Result<(), ServerFnError> {
    use leptos_axum::extract;
    use tower_sessions::Session;

    let session = extract::<Session>()
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    session
        .flush()
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(())
}

#[server(AdminLogin, "/api")]
pub async fn admin_login(username: String, password: String) -> Result<(), ServerFnError> {
    use crate::auth::AppState;
    use crate::entities::user;
    use argon2::{
        password_hash::{PasswordHash, PasswordVerifier},
        Argon2,
    };
    use leptos_axum::extract;
    use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
    use tower_sessions::Session;

    let state = use_context::<AppState>()
        .ok_or_else(|| ServerFnError::new("Missing AppState"))?;
    let session = extract::<Session>()
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    let db_user = user::Entity::find()
        .filter(user::Column::Username.eq(&username))
        .one(&state.db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .ok_or_else(|| ServerFnError::new("Invalid username or password"))?;

    let hash_str = db_user
        .password_hash
        .as_deref()
        .ok_or_else(|| ServerFnError::new("This account uses OAuth login"))?;

    let parsed_hash = PasswordHash::new(hash_str)
        .map_err(|_| ServerFnError::new("Invalid stored password hash"))?;

    Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .map_err(|_| ServerFnError::new("Invalid username or password"))?;

    session
        .insert("user_id", db_user.id)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(())
}

#[cfg(feature = "ssr")]
mod ssr_only {
    use axum::{
        extract::{FromRef, FromRequestParts, OptionalFromRequestParts},
        http::{request::Parts, StatusCode},
    };
    use leptos::prelude::LeptosOptions;
    use sea_orm::{DatabaseConnection, EntityTrait};
    use std::{convert::Infallible, sync::Arc};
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

    pub struct CurrentUser(pub user::Model);
    pub struct RequireAdmin(pub user::Model);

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

    impl FromRequestParts<AppState> for RequireAdmin {
        type Rejection = StatusCode;

        async fn from_request_parts(
            parts: &mut Parts,
            state: &AppState,
        ) -> Result<Self, Self::Rejection> {
            let CurrentUser(user) =
                <CurrentUser as FromRequestParts<AppState>>::from_request_parts(parts, state)
                    .await?;
            if user.role >= Role::Admin {
                Ok(RequireAdmin(user))
            } else {
                Err(StatusCode::FORBIDDEN)
            }
        }
    }

    pub async fn ensure_default_admin(db: &DatabaseConnection) {
        use argon2::{password_hash::PasswordHasher, Argon2};
        use sea_orm::{ActiveModelTrait, ColumnTrait, QueryFilter, Set};

        let admin_user = std::env::var("ADMIN_USERNAME").unwrap_or_else(|_| "admin".into());
        let admin_pass = std::env::var("ADMIN_PASSWORD").unwrap_or_else(|_| "changeme123!".into());

        let existing = user::Entity::find()
            .filter(user::Column::Username.eq(&admin_user))
            .one(db)
            .await
            .expect("Failed querying default admin user");

        if existing.is_none() {
            let hash = Argon2::default()
                .hash_password(admin_pass.as_bytes())
                .expect("Failed hashing default admin password")
                .to_string();

            let admin = user::ActiveModel {
                id: Set(Uuid::new_v4()),
                oauth_provider_id: Set(None),
                username: Set(admin_user.clone()),
                password_hash: Set(Some(hash)),
                avatar_url: Set(None),
                role: Set(Role::Admin),
            };

            admin.insert(db).await.expect("Failed inserting default admin");
            tracing::info!("🔑 Seeded default admin user '{}'", admin_user);
        }
    }
}

#[cfg(feature = "ssr")]
pub use ssr_only::*;
