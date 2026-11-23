use std::net::TcpStream;
use std::sync::Arc;

use crate::handlers;
use crate::network::handlers::state::AppState;
use crate::http::send_error;
use crate::network::handlers::{ user_handler, account_handler };
use crate::network::protocol::request::Request;
use crate::network::protocol::response::Response;

pub async fn route(
    state: &AppState,
    mut request: Request,
) -> Response {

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
        ("POST", "/accounts") => {
            account_handler::create_account(state, request).await
        }

        ("GET", "/accounts/balance") => {
            account_handler::check_balance(state, request).await
        }

        _ => Response {
            status: "404 Not Found".into(),
            body: r#"{"error":"Route not found"}"#.into(),
        },
    }
}