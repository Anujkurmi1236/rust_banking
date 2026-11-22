use tokio::net::TcpStream;

use crate::network::handlers::state::AppState;
use crate::network::protocol::http::{
    parse_request,
    send_error,
    send_response,
};
use crate::network::router::route;

pub async fn handle_connection(
    mut stream: TcpStream,
    state: AppState,
) -> std::io::Result<()> {

    let request = match parse_request(&mut stream).await {
        Ok(request) => request,
        Err(_) => {
            return send_error(
                &mut stream,
                "400 Bad Request",
                "Bad request",
            ).await;
        }
    };

    let response = route(&state, request).await;

    send_response(&mut stream, &response).await
}
