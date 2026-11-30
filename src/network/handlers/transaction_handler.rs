use crate::network::handlers::state::AppState;

use crate::network::protocol::request::Request;
use crate::network::protocol::response::Response;

use crate::banking::transaction_service::{deposit, withdraw};
use crate::storage::models::Transaction;

pub async fn deposit(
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

    let transaction: Transaction = match serde_json::from_str(&request.body) {
        Ok(data) => data,
        Err(_) => {
            return Response {
                status: "400 Bad Request".into(),
                body: r#"{"error":"Invalid request body"}"#.into(),
            };
        }
    };

    match deposit(&state.db, user_id, transaction).await {
        Ok(_) => Response {
            status: "200 OK".into(),
            body: r#"{"message":"Deposit successful"}"#.into(),
        },
        Err(_) => Response {
            status: "400 Bad Request".into(),
            body: r#"{"error":"Unable to process deposit"}"#.into(),
        },
    }
}

pub async fn withdraw(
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

    let transaction: Transaction = match serde_json::from_str(&request.body) {
        Ok(data) => data,
        Err(_) => {
            return Response {
                status: "400 Bad Request".into(),
                body: r#"{"error":"Invalid request body"}"#.into(),
            };
        }
    };

    match withdraw(&state.db, user_id, transaction).await {
        Ok(_) => Response {
            status: "200 OK".into(),
            body: r#"{"message":"Withdrawal successful"}"#.into(),
        },
        Err(_) => Response {
            status: "400 Bad Request".into(),
            body: r#"{"error":"Unable to process withdrawal"}"#.into(),
        },
    }
}