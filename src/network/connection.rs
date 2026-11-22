use tokio::net::TcpStream;

use crate::network::handlers::state::AppState;

pub async fn handle_connection(
    stream: TcpStream,
    state: AppState,
) -> std::io::Result<()> {

    // 1. Parse HTTP request

    // 2. Pass request to router

    // 3. Receive Response

    // 4. Write response to stream

    Ok(())
}