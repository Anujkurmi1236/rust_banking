use crate::storage::models::{Account, CreateAccount};
use crate::storage::repository::account_repo;
use sqlx::PgPool;

pub async fn create_account(
    pool: &PgPool,
    user_id: i64,
    input: CreateAccount,
) -> Result<Account, String> {
    for _ in 0..1000 {
        let account_number =
            format!("ACC-{:06}", rand::random_range(1..=999999));
            
        let existing = account_repo::get_account_by_number(pool, &account_number)
            .await
            .map_err(|e| e.to_string())?;

        if existing.is_some() {
            continue;
        }

        let account = sqlx::query_as::<_, Account>(
            r#"
            INSERT INTO accounts (user_id, account_type, account_number, balance, currency)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING *
            "#,
        )
        .bind(user_id)
        .bind(&input.account_type)
        .bind(&account_number)
        .bind(0_i64)
        .bind(&input.currency)
        .fetch_one(pool)
        .await;

        match account {
            Ok(account) => return Ok(account),
            Err(sqlx::Error::Database(error)) if error.code().as_deref() == Some("23505") => {
                continue;
            }
            Err(error) => return Err(error.to_string()),
        }
    }

    Err("Unable to generate a unique account number".into())
}

pub async fn check_balance(
    pool: &PgPool,
    user_id: i64,         // comes from auth (session/JWT) — trusted
    account_number: &str, // comes from the request — untrusted
) -> Result<i64, String> {
    let owns = account_repo::account_belongs_to_user(pool, user_id, account_number)
        .await
        .map_err(|e| e.to_string())?;

    if !owns {
        return Err("Account not found for this user".to_string());
    }

    account_repo::get_balance_by_account_number(pool, account_number)
        .await
        .map_err(|e| e.to_string())
}
