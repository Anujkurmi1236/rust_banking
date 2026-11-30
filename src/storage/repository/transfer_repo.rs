use crate::storage::models::{Account, TransactionType, Transfer};
use crate::storage::repository::repoerror::RepoError;
use sqlx::PgPool;

pub async fn get_transfer_by_id(pool: &PgPool, id: i64) -> sqlx::Result<Transfer> {
    sqlx::query_as::<_, Transfer>(
        "
        SELECT * FROM transfers
        WHERE id = $1",
    )
    .bind(id)
    .fetch_one(pool)
    .await
}

pub async fn get_transfers_by_sender_account_id(
    pool: &PgPool,
    sender_account_id: i64,
) -> sqlx::Result<Vec<Transfer>> {
    sqlx::query_as::<_, Transfer>(
        "
        SELECT * FROM transfers
        WHERE sender_account_id = $1",
    )
    .bind(sender_account_id)
    .fetch_all(pool)
    .await
}

pub async fn transfer(
    pool: &PgPool,
    sender_id: i64,
    reciever_id: i64,
    amount: i64,
) -> Result<(Transfer, Account, Account), RepoError> {
    if amount <= 0 {
        return Err(RepoError::InvalidAmount(amount));
    }

    if sender_id == reciever_id {
        return Err(RepoError::SameAccount);
    }

    let mut tx = pool.begin().await?;

    let (low_id, high_id) = if sender_id < reciever_id {
        (sender_id, reciever_id)
    } else {
        (reciever_id, sender_id)
    };

    let rows = sqlx::query_as::<_, Account>(
        "
        SELECT * FROM accounts
        WHERE id IN ($1, $2)
        ORDER BY id
        FOR UPDATE",
    )
    .bind(low_id)
    .bind(high_id)
    .fetch_all(&mut *tx)
    .await?;

    let mut sender = None;
    let mut reciever = None;

    for account in rows {
        if account.id == sender_id {
            sender = Some(account);
        } else if account.id == reciever_id {
            reciever = Some(account);
        }
    }

    let sender = sender.ok_or(RepoError::AccountNotFound(sender_id))?;
    let reciever = reciever.ok_or(RepoError::AccountNotFound(reciever_id))?;

    if sender.status != "active" {
        return Err(RepoError::AccountInactive(sender.status));
    }

    if reciever.status != "active" {
        return Err(RepoError::AccountInactive(reciever.status));
    }

    if sender.currency != reciever.currency {
        return Err(RepoError::CurrencyMismatch {
            from: sender.currency,
            to: reciever.currency,
        });
    }

    if sender.balance < amount {
        return Err(RepoError::InsufficientFunds {
            balance: sender.balance,
            requested: amount,
        });
    }

    let new_sender_balance = sender.balance - amount;
    let new_reciever_balance = reciever
        .balance
        .checked_add(amount)
        .ok_or(RepoError::BalanceOverflow)?;

    sqlx::query("UPDATE accounts SET balance = $1 WHERE id = $2")
        .bind(new_sender_balance)
        .bind(sender.id)
        .execute(&mut *tx)
        .await?;

    sqlx::query("UPDATE accounts SET balance = $1 WHERE id = $2")
        .bind(new_reciever_balance)
        .bind(reciever.id)
        .execute(&mut *tx)
        .await?;

    let transfer = sqlx::query_as::<_, Transfer>(
        "INSERT INTO transfers (sender_account_id, receiver_account_id, amount, status) VALUES ($1, $2, $3, 'completed') RETURNING *"
    )
    .bind(sender.id)
    .bind(reciever.id)
    .bind(amount)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        "INSERT INTO transactions (account_id, amount, transaction_type, status) VALUES ($1, $2, $3, 'completed')",
    )
    .bind(sender.id)
    .bind(-amount)
    .bind(TransactionType::Transfer)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "INSERT INTO transactions (account_id, amount, transaction_type, status) VALUES ($1, $2, $3, 'completed')",
    )
    .bind(reciever.id)
    .bind(amount)
    .bind(TransactionType::Transfer)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok((
        transfer,
        Account {
            balance: new_sender_balance,
            ..sender
        },
        Account {
            balance: new_reciever_balance,
            ..reciever
        },
    ))
}
