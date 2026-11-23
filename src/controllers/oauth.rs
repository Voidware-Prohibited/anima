use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Redirect},
};
use oauth2::{basic::BasicClient, AuthUrl, AuthorizationCode, ClientId, ClientSecret, CsrfToken, RedirectUrl, Scope, TokenResponse, TokenUrl};
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};
use serde::Deserialize;
use tower_sessions::Session;
use uuid::Uuid;

use crate::auth::AppState;
use crate::entities::user::{self, Role};

fn build_oauth_client() -> BasicClient<
    oauth2::EndpointSet,
    oauth2::EndpointNotSet,
    oauth2::EndpointNotSet,
    oauth2::EndpointNotSet,
    oauth2::EndpointSet,
> {
    let client_id = ClientId::new(std::env::var("OAUTH_CLIENT_ID").expect("OAUTH_CLIENT_ID missing"));
    let client_secret = ClientSecret::new(std::env::var("OAUTH_CLIENT_SECRET").expect("OAUTH_CLIENT_SECRET missing"));
    let auth_url = AuthUrl::new(
        std::env::var("OAUTH_AUTH_URL")
            .unwrap_or_else(|_| "https://discord.com".into()),
    )
        .unwrap();
    let token_url = TokenUrl::new(
        std::env::var("OAUTH_TOKEN_URL")
            .unwrap_or_else(|_| "https://discord.com".into()),
    )
        .unwrap();
    let redirect_url = RedirectUrl::new(
        std::env::var("OAUTH_REDIRECT_URL")
            .unwrap_or_else(|_| "http://127.0.0".into()),
    )
        .unwrap();

    BasicClient::new(client_id)
        .set_client_secret(client_secret)
        .set_auth_uri(auth_url)
        .set_token_uri(token_url)
        .set_redirect_uri(redirect_url)
}

// GET /auth/oauth/login -> Redirects browser to OAuth provider
pub async fn oauth_login(session: Session) -> Result<impl IntoResponse, StatusCode> {
    let client = build_oauth_client();
    let (auth_url, csrf_token) = client
        .authorize_url(CsrfToken::new_random)
        .add_scope(Scope::new("identify".into()))
        .url();

    session
        .insert("oauth_csrf", csrf_token.secret().clone())
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Redirect::to(auth_url.as_str()))
}

#[derive(Deserialize)]
pub struct AuthCallbackQuery {
    pub code: String,
    pub state: String,
}

#[derive(Deserialize)]
struct DiscordUser {
    id: String,
    username: String,
    avatar: Option<String>,
}

// GET /auth/oauth/callback -> Exchanges code, upserts User, sets session
pub async fn oauth_callback(
    Query(query): Query<AuthCallbackQuery>,
    session: Session,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, StatusCode> {
    // 1. Verify CSRF state token
    let saved_csrf: String = session
        .remove("oauth_csrf")
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::BAD_REQUEST)?;

    if saved_csrf != query.state {
        return Err(StatusCode::BAD_REQUEST);
    }

    // 2. Exchange authorization code for access token
    let client = build_oauth_client();
    let http_client = oauth2::reqwest::Client::new();
    let token_res = client
        .exchange_code(AuthorizationCode::new(query.code))
        .request_async(&http_client)
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;

    // 3. Fetch user profile using the same client and deserialize with serde_json
    let body_bytes = http_client
        .get("https://discord.com")
        .bearer_auth(token_res.access_token().secret())
        .send()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?
        .bytes()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;

    let profile: DiscordUser = serde_json::from_slice(&body_bytes).map_err(|_| StatusCode::BAD_GATEWAY)?;

    let avatar_url = profile.avatar.map(|hash| {
        format!("https://discordapp.com{}/{}.png", profile.id, hash)
    });

    // 4. Find or create User in SeaORM
    let user_id = match user::Entity::find()
        .filter(user::Column::OauthProviderId.eq(&profile.id))
        .one(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    {
        Some(existing) => {
            let mut active: user::ActiveModel = existing.into();
            active.username = Set(profile.username);
            active.avatar_url = Set(avatar_url);
            active.update(&state.db).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?.id
        }
        None => {
            let new_id = Uuid::new_v4();
            let new_user = user::ActiveModel {
                id: Set(new_id),
                oauth_provider_id: Set(Some(profile.id)),
                username: Set(profile.username),
                password_hash: Set(None),
                avatar_url: Set(avatar_url),
                role: Set(Role::User),
            };
            new_user.insert(&state.db).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?.id
        }
    };

    // 5. Store user_id in session and redirect home
    session
        .insert("user_id", user_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Redirect::to("/"))
}
