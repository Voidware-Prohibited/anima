use hmac::KeyInit;
use axum::{
    body::Body,
    extract::Request,
    http::{StatusCode, header},
    middleware::Next,
    response::Response,
};
use hmac::{Hmac, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

pub async fn hmac_verify_middleware(req: Request, next: Next) -> Result<Response, StatusCode> {
    // ✨ FIX: Wrap header parsing inside an isolated block expression.
    // This forces the temporary borrow of `req` to drop completely before we move it via `into_parts()`.
    let (api_key, provided_sig) = {
        let headers = req.headers();

        let key = headers.get("X-API-Key")
            .and_then(|h| h.to_str().ok())
            .map(|s| s.to_string()) // Convert to owned String to release the borrow
            .ok_or(StatusCode::UNAUTHORIZED)?;

        let sig = headers.get("X-API-Signature")
            .and_then(|h| h.to_str().ok())
            .map(|s| s.to_string()) // Convert to owned String to release the borrow
            .ok_or(StatusCode::UNAUTHORIZED)?;

        (key, sig)
    }; // 💡 The reference to `req` safely drops right here.

    // Fetch matching secret from key store/environment
    let secret_key = std::env::var(format!("API_SECRET_{}", api_key))
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    // Extract raw payload data for deterministic signature generation
    let (parts, body) = req.into_parts(); // ✨ Clean move without borrow conflicts
    let bytes = axum::body::to_bytes(body, usize::MAX).await
        .map_err(|_| StatusCode::BAD_REQUEST)?;

    let mut mac = HmacSha256::new_from_slice(secret_key.as_bytes())
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    mac.update(&bytes);

    let expected_sig = hex::encode(mac.finalize().into_bytes());

    if expected_sig != provided_sig {
        return Err(StatusCode::UNAUTHORIZED);
    }

    // Reconstruct valid Axum Request context
    let rebuilt_req = Request::from_parts(parts, Body::from(bytes));
    Ok(next.run(rebuilt_req).await)
}
