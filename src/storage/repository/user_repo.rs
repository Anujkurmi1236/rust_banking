use sqlx::PgPool;
use crate::storage::models::User;

pub async fn create_user(
    pool: &PgPool,
    username: &str,
    email: &str,
    password_hash: &str,
) -> sqlx::Result<User> {

    sqlx::query_as::<_, User>(
        "
        INSERT INTO users
        (username, email, password_hash)
        VALUES ($1, $2, $3)
        RETURNING *
        "
    )
    .bind(username)
    .bind(email)
    .bind(password_hash)
    .fetch_one(pool)
    .await
}

pub async fn get_user_by_id(
    pool: &PgPool,
    id: i64,
) -> sqlx::Result<Option<User>> {

    sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE id = $1"
    )
    .bind(id)
    .fetch_optional(pool)
    .await
}

pub async fn get_user_by_email(
    pool: &PgPool,
    email: &str,
) -> sqlx::Result<Option<User>> {

    sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE email = $1"
    )
    .bind(email)
    .fetch_optional(pool)
    .await
}

pub async fn get_user_by_username(
    pool: &PgPool,
    username: &str,
) -> sqlx::Result<Option<User>> {

    sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE username = $1"
    )
    .bind(username)
    .fetch_optional(pool)
    .await
}
