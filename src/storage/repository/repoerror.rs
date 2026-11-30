#[derive(Debug)]
pub enum RepoError {
    Database(sqlx::Error),

    AccountNotFound(i64),

    InsufficientFunds { balance: i64, requested: i64 },

    AccountInactive(String),

    SameAccount,

    InvalidAmount(i64),

    BalanceOverflow,

    CurrencyMismatch { from: String, to: String },
}

impl From<sqlx::Error> for RepoError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error)
    }
}

impl std::fmt::Display for RepoError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Database(error) => write!(formatter, "Database error: {error}"),
            Self::AccountNotFound(account_id) => {
                write!(formatter, "Account not found: {account_id}")
            }
            Self::InsufficientFunds { balance, requested } => {
                write!(
                    formatter,
                    "Insufficient funds: balance={balance}, requested={requested}"
                )
            }
            Self::AccountInactive(status) => {
                write!(formatter, "Account is not active (status: {status})")
            }
            Self::SameAccount => formatter.write_str("Cannot transfer to the same account"),
            Self::InvalidAmount(amount) => write!(formatter, "Invalid amount: {amount}"),
            Self::BalanceOverflow => formatter.write_str("Account balance would overflow"),
            Self::CurrencyMismatch { from, to } => {
                write!(formatter, "Currency mismatch: from={from}, to={to}")
            }
        }
    }
}

impl std::error::Error for RepoError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Database(error) => Some(error),
            _ => None,
        }
    }
}
