use chrono::{Duration, Utc};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};

use crate::network::handlers::state::AppState;
use crate::network::protocol::request::Request;
use crate::network::protocol::response::Response;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub user_id: i64,
    pub exp: usize,
}

pub fn issue_token(user_id: i64, secret: &[u8], expiry_hours: i64) -> Result<String, String> {
    let exp = (Utc::now() + Duration::hours(expiry_hours)).timestamp() as usize;
    let key = EncodingKey::from_secret(secret).map_err(|e| e.to_string())?;
    encode(&Header::default(), &Claims { user_id, exp }, &key).map_err(|e| e.to_string())
}

pub fn verify_token(token: &str, secret: &[u8]) -> Result<Claims, String> {
    let key = DecodingKey::from_secret(secret).map_err(|e| e.to_string())?;
    decode::<Claims>(token, &key, &Validation::default())
        .map(|d| d.claims)
        .map_err(|e| e.to_string())
}

pub async fn auth_middleware(state: &AppState, mut request: Request) -> Result<Request, Response> {
    let token = request
        .headers
        .get("authorization")
        .and_then(|h| h.strip_prefix("Bearer "))
        .ok_or_else(|| Response {
            status: "401 Unauthorized".into(),
            body: r#"{"error":"Missing or malformed token"}"#.into(),
        })?;

    let claims = verify_token(token, &state.jwt_secret).map_err(|_| Response {
        status: "401 Unauthorized".into(),
        body: r#"{"error":"Invalid or expired token"}"#.into(),
    })?;

    request.context.insert_user_id(claims.user_id);
    Ok(request)
}
