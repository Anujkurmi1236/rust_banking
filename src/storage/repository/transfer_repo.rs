use sqlx::PgPool;
use crate::storage::models::Transfer;

pub async fn create_transfer(pool: &PgPool, input: &Transfer) -> sqlx::Result<Transfer> {
    sqlx::query_as::<_, Transfer>(
        "
        INSERT INTO transfers
        (sender_account_id, receiver_account_id, amount, status)
        VALUES ($1, $2, $3, $4)
        RETURNING *"
    )
    .bind(&input.sender_account_id)
    .bind(&input.receiver_account_id)
    .bind(&input.amount)
    .bind(&input.status)
    .fetch_one(pool)
    .await
}

pub async fn get_transfer_by_id(pool: &PgPool, input: &Transfer) -> sqlx::Result<Transfer> {
    sqlx::query_as::<_, Transfer>(
        "
        SELECT * FROM transfers
        WHERE id = $1"
    )
    .bind(&input.id)
    .fetch_one(pool)
    .await
}

pub async fn get_transfers_by_sender_account_id(
    pool: &PgPool,
    input: &Transfer,
) -> sqlx::Result<Vec<Transfer>> {
    sqlx::query_as::<_, Transfer>(
        "
        SELECT * FROM transfers
        WHERE sender_account_id = $1"
    )
    .bind(&input.sender_account_id)
    .fetch_all(pool)
    .await
}
