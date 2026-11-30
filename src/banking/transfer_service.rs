use crate::storage::models::Transfer;
use crate::storage::repository::transfer_repo;
use sqlx::PgPool;

pub async fn transfer(
    pool: &PgPool,
    sender_id: i64,
    reciever_id: i64,
    amount: i64,
) -> Result<Transfer, String> {
    transfer_repo::transfer(pool, sender_id, reciever_id, amount)
        .await
        .map(|(transfer, _, _)| transfer)
        .map_err(|e| e.to_string())
}