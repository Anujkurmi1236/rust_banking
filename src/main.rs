mod banking;
mod network;
mod security;
mod storage;

use network::handlers::state::AppState;
use std::io;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let database_url = std::env::var("DATABASE_URL")
        .map_err(|_| io::Error::new(io::ErrorKind::NotFound, "DATABASE_URL must be set"))?;
    let jwt_secret = std::env::var("JWT_SECRET")
        .map_err(|_| io::Error::new(io::ErrorKind::NotFound, "JWT_SECRET must be set"))?;
    let jwt_expiry_hours = std::env::var("JWT_EXPIRY_HOURS")
        .map_err(|_| io::Error::new(io::ErrorKind::NotFound, "JWT_EXPIRY_HOURS must be set"))?
        .parse::<i64>()?;

    if jwt_secret.len() < 32 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "JWT_SECRET must be at least 32 bytes",
        )
        .into());
    }

    if jwt_expiry_hours <= 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "JWT_EXPIRY_HOURS must be greater than zero",
        )
        .into());
    }

    let db = storage::database::init_pool(&database_url).await?;
    storage::migration::run_migrations(&db).await?;

    let state = AppState {
        db,
        jwt_secret: jwt_secret.into_bytes(),
        jwt_expiry_hours,
    };

    network::listener::start(state).await?;
    Ok(())
}
