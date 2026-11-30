use crate::network::handlers::state::AppState;
use crate::network::handlers::{
    account_handler, transaction_handler, transfer_handler, user_handler,
};
use crate::network::protocol::request::Request;
use crate::network::protocol::response::Response;

pub async fn route(state: &AppState, mut request: Request) -> Response {
    match (request.method.as_str(), request.path.as_str()) {
        ("POST", "/users") => return user_handler::create_user(state, request).await,
        ("POST", "/login") => return user_handler::login_user(state, request).await,
        _ => {}
    }

    request = match crate::network::auth::auth_middleware(state, request).await {
        Ok(r) => r,
        Err(resp) => return resp,
    };

    match (request.method.as_str(), request.path.as_str()) {
        ("POST", "/accounts") => account_handler::create_account(state, request).await,
        ("GET", "/accounts/balance") => account_handler::check_balance(state, request).await,
        ("POST", "/transactions/deposit") => transaction_handler::deposit(state, request).await,
        ("POST", "/transactions/withdraw") => transaction_handler::withdraw(state, request).await,
        ("POST", "/transfers") => transfer_handler::transfer(state, request).await,

        _ => Response {
            status: "404 Not Found".into(),
            body: r#"{"error":"Route not found"}"#.into(),
        },
    }
}
