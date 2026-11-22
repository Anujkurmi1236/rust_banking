use crate::storage::models::{Account, AccountType, CreateAccount};
use crate::storage::repository::account_repo;
use rand::Rng;
use sqlx::PgPool;

pub async fn create_account(pool: &PgPool, input: CreateAccount) -> Result<Account, String> {
    // Validate input
    if input.balance < 0 {
        return Err("Balance cannot be negative".into());
    }

    let mut rng = rand::thread_rng();

    for _ in 0..1000 {
        let account_number = format!("ACC-{:06}", rng.gen_range(1..=999999));

        let existing = account_repo::get_account_by_number(pool, &account_number)
            .await
            .map_err(|e| e.to_string())?;

        if existing.is_some() {
            continue;
        }

        let account = sqlx::query_as!(
            Account,
            r#"
            INSERT INTO accounts (user_id, account_type, account_number, balance, currency)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id, user_id, account_type as "account_type: _", account_number, balance, currency, status, created_at
            "#,
            input.user_id,
            input.account_type as AccountType,
            account_number,
            input.balance,
            input.currency,
        )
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
    user_id: i64,          // comes from auth (session/JWT) — trusted
    account_number: i64,   // comes from the request — untrusted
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
