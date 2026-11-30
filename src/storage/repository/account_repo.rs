use crate::storage::models::Account;
use sqlx::PgPool;

pub async fn create_account(pool: &PgPool, input: &Account) -> sqlx::Result<Account> {
    sqlx::query_as::<_, Account>(
        "
        INSERT INTO accounts 
        (user_id, account_number, account_type, balance, currency, status) 
        VALUES ($1, $2, $3, $4, $5, $6) 
        RETURNING *",
    )
    .bind(&input.user_id)
    .bind(&input.account_number)
    .bind(&input.account_type)
    .bind(&input.balance)
    .bind(&input.currency)
    .bind(&input.status)
    .fetch_one(pool)
    .await
}

pub async fn get_account_by_id(pool: &PgPool, account_id: i64) -> sqlx::Result<Account> {
    sqlx::query_as::<_, Account>(
        "
        SELECT * FROM accounts 
        WHERE id = $1",
    )
    .bind(account_id)
    .fetch_one(pool)
    .await
}

pub async fn get_account_by_number(
    pool: &PgPool,
    account_number: &str,
) -> sqlx::Result<Option<Account>> {
    sqlx::query_as::<_, Account>("SELECT * FROM accounts WHERE account_number = $1")
        .bind(account_number)
        .fetch_optional(pool)
        .await
}

pub async fn get_accounts_by_user_id(pool: &PgPool, user_id: i64) -> sqlx::Result<Vec<Account>> {
    sqlx::query_as::<_, Account>(
        "
        SELECT * FROM accounts 
        WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn get_balance_by_user_id(pool: &PgPool, user_id: i64) -> sqlx::Result<i64> {
    sqlx::query_scalar::<_, i64>(
        "
        SELECT balance FROM accounts 
        WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
}

pub async fn get_balance_by_account_number(
    pool: &PgPool,
    account_number: &str,
) -> sqlx::Result<i64> {
    sqlx::query_scalar::<_, i64>(
        "
        SELECT balance FROM accounts 
        WHERE account_number = $1",
    )
    .bind(account_number)
    .fetch_one(pool)
    .await
}

pub async fn account_belongs_to_user(
    pool: &PgPool,
    user_id: i64,
    account_number: &str,
) -> sqlx::Result<bool> {
    sqlx::query_scalar::<_, bool>(
        "
        SELECT EXISTS (
            SELECT 1 FROM accounts
            WHERE user_id = $1 AND account_number = $2
        )",
    )
    .bind(user_id)
    .bind(account_number)
    .fetch_one(pool)
    .await
}

pub async fn account_id_belongs_to_user(
    pool: &PgPool,
    user_id: i64,
    account_id: i64,
) -> sqlx::Result<bool> {
    sqlx::query_scalar::<_, bool>(
        "
        SELECT EXISTS (
            SELECT 1 FROM accounts
            WHERE user_id = $1 AND id = $2
        )",
    )
    .bind(user_id)
    .bind(account_id)
    .fetch_one(pool)
    .await
}
