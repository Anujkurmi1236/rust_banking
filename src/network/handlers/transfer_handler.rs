use crate::network::handlers::state::AppState;

use crate::network::protocol::request::Request;
use crate::network::protocol::response::Response;

use crate::banking::transfer_service::transfer;
use crate::storage::models::Transfer;

pub async fn transfer(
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

    let transfer_data: Transfer = match serde_json::from_str(&request.body) {
        Ok(data) => data,
        Err(_) => {
            return Response {
                status: "400 Bad Request".into(),
                body: r#"{"error":"Invalid request body"}"#.into(),
            };
        }
    };

    match transfer(&state.db, user_id, transfer_data).await {
        Ok(_) => Response {
            status: "200 OK".into(),
            body: r#"{"message":"Transfer successful"}"#.into(),
        },
        Err(_) => Response {
            status: "400 Bad Request".into(),
            body: r#"{"error":"Unable to process transfer"}"#.into(),
        },
    }
}