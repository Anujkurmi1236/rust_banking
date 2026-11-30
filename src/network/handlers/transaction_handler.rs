use crate::banking::transaction_service::{
    deposit as deposit_transaction, withdraw as withdraw_transaction,
};
use crate::network::handlers::state::AppState;
use crate::network::protocol::request::Request;
use crate::network::protocol::response::Response;

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct TransactionRequest {
    account_id: i64,
    amount: i64,
}

pub async fn deposit(state: &AppState, request: Request) -> Response {
    let Some(user_id) = request.context.user_id() else {
        return Response::unauthorized("User not authenticated");
    };

    let input: TransactionRequest = match serde_json::from_str(&request.body) {
        Ok(input) => input,
        Err(_) => return Response::bad_request("Invalid request body"),
    };

    match deposit_transaction(&state.db, user_id, input.account_id, input.amount).await {
        Ok(transaction) => Response {
            status: "201 Created".into(),
            body: serde_json::json!({ "transaction": transaction }).to_string(),
        },
        Err(error) if error == "Account not found for this user" => {
            Response::not_found("Account not found")
        }
        Err(_) => Response::bad_request("Unable to process deposit"),
    }
}

pub async fn withdraw(state: &AppState, request: Request) -> Response {
    let Some(user_id) = request.context.user_id() else {
        return Response::unauthorized("User not authenticated");
    };

    let input: TransactionRequest = match serde_json::from_str(&request.body) {
        Ok(input) => input,
        Err(_) => return Response::bad_request("Invalid request body"),
    };

    match withdraw_transaction(&state.db, user_id, input.account_id, input.amount).await {
        Ok(transaction) => Response {
            status: "201 Created".into(),
            body: serde_json::json!({ "transaction": transaction }).to_string(),
        },
        Err(error) if error == "Account not found for this user" => {
            Response::not_found("Account not found")
        }
        Err(_) => Response::bad_request("Unable to process withdrawal"),
    }
}
