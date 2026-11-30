use crate::storage::models::Transfer;
use crate::storage::repository::account_repo;
use crate::storage::repository::transfer_repo;
use sqlx::PgPool;

pub async fn transfer(
    pool: &PgPool,
    user_id: i64,
    sender_account_id: i64,
    receiver_account_id: i64,
    amount: i64,
) -> Result<Transfer, String> {
    let owns_sender = account_repo::account_id_belongs_to_user(pool, user_id, sender_account_id)
        .await
        .map_err(|error| error.to_string())?;
    if !owns_sender {
        return Err("Account not found for this user".into());
    }

    transfer_repo::transfer(pool, sender_account_id, receiver_account_id, amount)
        .await
        .map(|(transfer, _, _)| transfer)
        .map_err(|e| e.to_string())
}
