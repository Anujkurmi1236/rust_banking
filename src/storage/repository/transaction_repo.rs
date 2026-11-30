use sqlx::PgPool;
use crate::storage::models::Transaction;
use crate::storage::models::Account;
use crate::storage::models::TransactionType;

pub async fn create_transaction(pool: &PgPool, input: &Transaction) -> sqlx::Result<Transaction> {
    sqlx::query_as::<_, Transaction>(
        "
        INSERT INTO transactions 
        (account_id, amount, transaction_type, status) 
        VALUES ($1, $2, $3, $4) 
        RETURNING *"
    )
    .bind(&input.account_id)
    .bind(&input.amount)
    .bind(&input.transaction_type)
    .bind(&input.status)
    .fetch_one(pool)
    .await
}

pub async fn get_transaction_by_id(pool: &PgPool, id: i64) -> sqlx::Result<Transaction> {
    sqlx::query_as::<_, Transaction>(
        "
        SELECT * FROM transactions 
        WHERE id = $1"
    )
    .bind(id)
    .fetch_one(pool)
    .await
}

pub async fn get_transactions_by_account_id(pool: &PgPool, account_id: i64) -> sqlx::Result<Vec<Transaction>> {
    sqlx::query_as::<_, Transaction>(
        "
        SELECT * FROM transactions 
        WHERE account_id = $1"
    )
    .bind(account_id)
    .fetch_all(pool)
    .await
}
