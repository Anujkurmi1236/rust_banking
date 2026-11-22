use crate::network::handlers::state::AppState;

use crate::network::protocol::request::Request;
use crate::network::protocol::response::Response;

use crate::banking::account_service;
use crate::storage::models::{CreateAccount};

pub async fn create_account(
    state: &AppState,
    request: Request,
) -> Response {

    // Convert JSON body into CreateAccount
    let input: CreateAccount = match serde_json::from_str(&request.body) {
        Ok(data) => data,
        Err(_) => {
            return Response {
                status: "400 Bad Request".into(),
                body: r#"{"error":"Invalid request body"}"#.into(),
            };
        }
    };

    // Call service
    match account_service::create_account(&state.db, input).await {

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