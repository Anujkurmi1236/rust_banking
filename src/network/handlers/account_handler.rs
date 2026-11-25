use crate::network::handlers::state::AppState;

use crate::network::protocol::request::Request;
use crate::network::protocol::response::Response;

use crate::banking::account_service;
use crate::storage::models::{CheckBalanceRequest, CreateAccount};

pub async fn create_account(
    state: &AppState,
    request: Request,
) -> Response {
    let user_id = match request.context.user_id() {
        Some(id) => id,
        None => {
            return Response {
                status: "401 Unauthorized".into(),
                body: r#"{"error":"User not authenticated"}"#.into(),
            };
        }
    };

    let input: CreateAccount = match serde_json::from_str(&request.body) {
        Ok(data) => data,
        Err(_) => {
            return Response {
                status: "400 Bad Request".into(),
                body: r#"{"error":"Invalid request body"}"#.into(),
            };
        }
    };

    match account_service::create_account(&state.db, user_id, input).await {

        Ok(account) => Response {
            status: "201 Created".into(),
            body: serde_json::to_string(&account).unwrap(),
        },

        Err(_) => Response {
            status: "400 Bad Request".into(),
            body: r#"{"error":"Unable to create account"}"#.into(),
        },
    }
}

pub async fn check_balance(state: &AppState, request: Request) -> Response {
    let user_id = match request.context.get("user_id") {
        Some(id) => *id,
        None => {
            return Response {
                status: "401 Unauthorized".into(),
                body: r#"{"error":"User not authenticated"}"#.into(),
            };
        }
    };

    let req: CheckBalanceRequest = match serde_json::from_str(&request.body) {
        Ok(data) => data,
        Err(_) => {
            return Response {
                status: "400 Bad Request".into(),
                body: r#"{"error":"Invalid request body"}"#.into(),
            };
        }
    };

    match account_service::check_balance(&state.db, user_id, req.account_number).await {
        Ok(balance) => Response {
            status: "200 OK".into(),
            body: serde_json::json!({ "balance": balance }).to_string(),
        },

        Err(e) if e == "Account not found for this user" => Response {
            status: "404 Not Found".into(),
            body: r#"{"error":"Account not found for this user"}"#.into(),
        },

        Err(_) => Response {
            status: "500 Internal Server Error".into(),
            body: r#"{"error":"Internal server error"}"#.into(),
        },
    }
}