use crate::storage::models::Transaction;
use crate::storage::repository::account_repo;
use crate::storage::repository::transaction_repo;
use sqlx::PgPool;

pub async fn deposit(
    pool: &PgPool,
    user_id: i64,
    account_id: i64,
    amount: i64,
) -> Result<Transaction, String> {
    let owns_account = account_repo::account_id_belongs_to_user(pool, user_id, account_id)
        .await
        .map_err(|error| error.to_string())?;
    if !owns_account {
        return Err("Account not found for this user".into());
    }

    transaction_repo::deposit(pool, account_id, amount)
        .await
        .map(|(_, transaction)| transaction)
        .map_err(|e| e.to_string())
}

pub async fn withdraw(
    pool: &PgPool,
    user_id: i64,
    account_id: i64,
    amount: i64,
) -> Result<Transaction, String> {
    let owns_account = account_repo::account_id_belongs_to_user(pool, user_id, account_id)
        .await
        .map_err(|error| error.to_string())?;
    if !owns_account {
        return Err("Account not found for this user".into());
    }

    transaction_repo::withdraw(pool, account_id, amount)
        .await
        .map(|(_, transaction)| transaction)
        .map_err(|e| e.to_string())
}
