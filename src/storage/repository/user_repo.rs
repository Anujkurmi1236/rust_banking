use sqlx::PgPool;
use crate::storage::models::User;

pub async fn create_user( pool: &PgPool, input: &User ) -> sqlx::Result<User> {

    sqlx::query_as::<_, User>(
        "INSERT INTO users
        (name, username, email, password_hash)
        VALUES ($1, $2, $3, $4)
        RETURNING *"
    )
    .bind(&input.name)
    .bind(&input.username)
    .bind(&input.email)
    .bind(&input.password_hash)
    .fetch_one(pool)
    .await
}

pub async fn get_user_by_id( pool: &PgPool, input: &User ) -> sqlx::Result<User> {

    sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE id = $1"
    )
    .bind(&input.id)
    .fetch_one(pool)
    .await
}

pub async fn get_user_by_email( pool: &PgPool, input: &User ) -> sqlx::Result<User> {

    sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE email = $1"
    )
    .bind(&input.email)
    .fetch_one(pool)
    .await
}

pub async fn get_user_by_username( pool: &PgPool, input: &User ) -> sqlx::Result<User> {

    sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE username = $1"
    )
    .bind(&input.username)
    .fetch_one(pool)
    .await
}