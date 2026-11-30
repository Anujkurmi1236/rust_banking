use crate::storage::models::Transaction;
use crate::storage::repository::transaction_repo;
use sqlx::PgPool;

pub async fn deposit(pool: &PgPool, account_id: i64, amount: i64) -> Result<Transaction, String> {
    transaction_repo::deposit(pool, account_id, amount)
        .await
        .map(|(_, transaction)| transaction)
        .map_err(|e| e.to_string())
}

pub async fn withdraw(pool: &PgPool, account_id: i64, amount: i64) -> Result<Transaction, String> {
    transaction_repo::withdraw(pool, account_id, amount)
        .await
        .map(|(_, transaction)| transaction)
        .map_err(|e| e.to_string())
}
