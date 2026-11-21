use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use std::env;
use crate::models::{User, Account, Transaction, Transfer};

pub async fn init_pool() -> Result<PgPool, sqlx::Error> {
    let database_url = env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set");

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .min_connections(2)
        .connect(&database_url)
        .await?;

    println!("Database connection established!");
    Ok(pool)
}


// use sqlx::PgPool;
// use crate::storage::models::User;

// pub async fn create_user( pool: &PgPool, input: &User ) -> sqlx::Result<User> {

//     sqlx::query_as::<_, User>(
//         "INSERT INTO users
//         (name, username, email, password_hash)
//         VALUES ($1, $2, $3, $4)
//         RETURNING *"
//     )
//     .bind(&input.name)
//     .bind(&input.username)
//     .bind(&input.email)
//     .bind(&input.password_hash)
//     .fetch_one(pool)
//     .await
// }

