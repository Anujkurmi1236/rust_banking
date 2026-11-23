use crate::network::handlers::state::AppState;
use crate::network::protocol::request::Request;
use crate::network::protocol::response::Response;

use crate::banking::user_service;
use crate::storage::models::{CreateUser, LoginUser};

pub async fn create_user(state: &AppState, request: Request) -> Response {
    let input: CreateUser = match serde_json::from_str(&request.body) {
        Ok(data) => data,
        Err(_) => {
            return Response {
                status: "400 Bad Request".into(),
                body: r#"{"error":"Invalid request body"}"#.into(),
            };
        }
    };

    match user_service::register_user(&state.db, input).await {
        Ok(user) => Response {
            status: "201 Created".into(),
            body: serde_json::to_string(&user).unwrap(),
        },
        Err(_) => Response {
            status: "400 Bad Request".into(),
            body: r#"{"error":"Unable to create user"}"#.into(),
        },
    }
}

pub async fn login_user(state: &AppState, request: Request) -> Response {
    let input: LoginUser = match serde_json::from_str(&request.body) {
        Ok(data) => data,
        Err(_) => {
            return Response {
                status: "400 Bad Request".into(),
                body: r#"{"error":"Invalid request body"}"#.into(),
            };
        }
    };

    // ← pass &state instead of &state.db; service returns a token String
    match user_service::login_user(&state, input).await {
        Ok(token) => Response {
            status: "200 OK".into(),
            body: serde_json::json!({ "token": token }).to_string(),
        },
        Err(_) => Response {
            status: "401 Unauthorized".into(),
            body: r#"{"error":"Invalid credentials"}"#.into(),
        },
    }
}