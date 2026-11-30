use crate::storage::models::Account;
use crate::storage::models::Transaction;
use crate::storage::models::TransactionType;
use crate::storage::repository::repoerror::RepoError;
use sqlx::PgPool;

pub async fn create_transaction(pool: &PgPool, input: &Transaction) -> sqlx::Result<Transaction> {
    sqlx::query_as::<_, Transaction>(
        "
        INSERT INTO transactions 
        (account_id, amount, transaction_type, status) 
        VALUES ($1, $2, $3, $4) 
        RETURNING *",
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
        WHERE id = $1",
    )
    .bind(id)
    .fetch_one(pool)
    .await
}

pub async fn get_transactions_by_account_id(
    pool: &PgPool,
    account_id: i64,
) -> sqlx::Result<Vec<Transaction>> {
    sqlx::query_as::<_, Transaction>(
        "
        SELECT * FROM transactions 
        WHERE account_id = $1",
    )
    .bind(account_id)
    .fetch_all(pool)
    .await
}

pub async fn deposit(
    pool: &PgPool,
    account_id: i64,
    amount: i64,
) -> Result<(Account, Transaction), RepoError> {
    if amount <= 0 {
        return Err(RepoError::InvalidAmount(amount));
    }

    let mut tx = pool.begin().await?;

    let account = sqlx::query_as::<_, Account>("SELECT * FROM accounts WHERE id = $1 FOR UPDATE")
        .bind(account_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(RepoError::AccountNotFound(account_id))?;

    if account.status != "active" {
        return Err(RepoError::AccountInactive(account.status));
    }

    let new_balance = account
        .balance
        .checked_add(amount)
        .ok_or(RepoError::BalanceOverflow)?;

    sqlx::query("UPDATE accounts SET balance = $1 WHERE id = $2")
        .bind(new_balance)
        .bind(account_id)
        .execute(&mut *tx)
        .await?;

    let txn = sqlx::query_as::<_, Transaction>(
        r#"
            INSERT INTO transactions (account_id, amount, transaction_type, status)
            VALUES ($1, $2, $3, 'completed')
            RETURNING *
        "#,
    )
    .bind(account_id)
    .bind(amount)
    .bind(TransactionType::Deposit)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok((
        Account {
            balance: new_balance,
            ..account
        },
        txn,
    ))
}

pub async fn withdraw(
    pool: &PgPool,
    account_id: i64,
    amount: i64,
) -> Result<(Account, Transaction), RepoError> {
    if amount <= 0 {
        return Err(RepoError::InvalidAmount(amount));
    }

    let mut tx = pool.begin().await?;

    let account = sqlx::query_as::<_, Account>("SELECT * FROM accounts WHERE id = $1 FOR UPDATE")
        .bind(account_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(RepoError::AccountNotFound(account_id))?;

    if account.status != "active" {
        return Err(RepoError::AccountInactive(account.status));
    }

    if account.balance < amount {
        return Err(RepoError::InsufficientFunds {
            balance: account.balance,
            requested: amount,
        });
    }

    let new_balance = account.balance - amount;

    sqlx::query("UPDATE accounts SET balance = $1 WHERE id = $2")
        .bind(new_balance)
        .bind(account_id)
        .execute(&mut *tx)
        .await?;

    let txn = sqlx::query_as::<_, Transaction>(
        r#"
            INSERT INTO transactions (account_id, amount, transaction_type, status)
            VALUES ($1, $2, $3, 'completed')
            RETURNING *
        "#,
    )
    .bind(account_id)
    .bind(amount)
    .bind(TransactionType::Withdrawal)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok((
        Account {
            balance: new_balance,
            ..account
        },
        txn,
    ))
}

