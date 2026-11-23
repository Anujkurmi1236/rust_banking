use sqlx::PgPool;

use crate::storage::models::{
    CreateUser,
    UserResponse,
    LoginUser,
};
use crate::network::auth;             
use crate::network::state::AppState; 

use crate::storage::repositories::user_repo;

pub async fn register_user(
    pool: &PgPool,
    input: CreateUser,
) -> Result<UserResponse, String> {

    // Validate input
    if input.username.trim().is_empty() {
        return Err("Username cannot be empty".into());
    }

    if input.email.trim().is_empty() {
        return Err("Email cannot be empty".into());
    }

    if input.password.len() < 8 {
        return Err("Password is too short".into());
    }

    // Hash password
    let password_hash =
        crate::security::password::hash_password(&input.password)
            .map_err(|e| e.to_string())?;

    // Save user
    let user = user_repo::create_user(
        pool,
        &input.username,
        &input.email,
        &password_hash,
    )
    .await
    .map_err(|e| e.to_string())?;

    // Convert to API response
    Ok(UserResponse {
        username: user.username,
        email: user.email,
        created_at: user.created_at,
    })
}

pub async fn login_user(
    state: &AppState,
    input: LoginUser,
) -> Result<UserResponse, String> {

    // Fetch user by email
    let user = user_repo::get_user_by_email(pool, &input.email)
        .await
        .map_err(|e| e.to_string())?
        .ok_or("User not found")?;

    // Verify password
    if !crate::security::password::verify_password(
        &input.password,
        &user.password_hash,
    )
    .map_err(|e| e.to_string())? {
        return Err("Invalid password".into());
    }

    auth::issue_token(user.id, &state.jwt_secret, state.jwt_expiry_hours);

    // Convert to API response
    Ok(UserResponse {
        username: user.username,
        email: user.email,
        created_at: user.created_at,
    })
}