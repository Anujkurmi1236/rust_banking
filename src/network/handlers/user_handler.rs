use std::net::TcpStream;
use std::sync::Arc;

use crate::db;
use crate::handlers::AppState;
use crate::http::{send_error, send_response};
use crate::storage::models::ProductInput;
use create::network::protocol::request::Request;

use crate::banking::user_service::{register_user, login_user};

pub async fn create_user(
    request: Request,
) -> send_response {

    let result = register_user(
        &request.body
    ).await;

    match result {
        Ok(user) => send_response {
            status_code: 201,
            body: serde_json::to_string(&user).unwrap(),
        },

        Err(_) => send_response {
            status_code: 400,
            body: "Unable to create user".to_string(),
        },
    }
}

pub async fn login_user(
    request: Request,
) -> send_response {

    let result = login_user(
        &request.body
    ).await;

    match result {
        Ok(user) => send_response {
            status_code: 200,
            body: serde_json::to_string(&user).unwrap(),
        },

        Err(_) => send_response {
            status_code: 401,
            body: "Invalid credentials".to_string(),
        },
    }
}


