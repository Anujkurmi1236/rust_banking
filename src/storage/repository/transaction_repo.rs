use sqlx::PgPool;
use crate::storage::models::Transaction;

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

pub async fn get_transaction_by_id(pool: &PgPool, input: &Transaction) -> sqlx::Result<Transaction> {
    sqlx::query_as::<_, Transaction>(
        "
        SELECT * FROM transactions 
        WHERE id = $1"
    )
    .bind(&input.id)
    .fetch_one(pool)
    .await
}

pub async fn get_transactions_by_account_id(pool: &PgPool, input: &Transaction) -> sqlx::Result<Vec<Transaction>> {
    sqlx::query_as::<_, Transaction>(
        "
        SELECT * FROM transactions 
        WHERE account_id = $1"
    )
    .bind(&input.account_id)
    .fetch_all(pool)
    .await
}