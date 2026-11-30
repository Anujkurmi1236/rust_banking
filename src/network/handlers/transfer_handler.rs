use crate::banking::transfer_service::transfer as execute_transfer;
use crate::network::handlers::state::AppState;
use crate::network::protocol::request::Request;
use crate::network::protocol::response::Response;

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct TransferRequest {
    sender_account_id: i64,
    receiver_account_id: i64,
    amount: i64,
}

pub async fn transfer(state: &AppState, request: Request) -> Response {
    let Some(user_id) = request.context.user_id() else {
        return Response::unauthorized("User not authenticated");
    };

    let input: TransferRequest = match serde_json::from_str(&request.body) {
        Ok(input) => input,
        Err(_) => return Response::bad_request("Invalid request body"),
    };

    match execute_transfer(
        &state.db,
        user_id,
        input.sender_account_id,
        input.receiver_account_id,
        input.amount,
    )
    .await
    {
        Ok(transfer) => Response {
            status: "201 Created".into(),
            body: serde_json::json!({ "transfer": transfer }).to_string(),
        },
        Err(error) if error == "Account not found for this user" => {
            Response::not_found("Sender account not found")
        }
        Err(_) => Response::bad_request("Unable to process transfer"),
    }
}
