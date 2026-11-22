use tokio::net::TcpListener;

use crate::network::connection;
use crate::network::handlers::state::AppState;

pub async fn start_server(
    address: &str,
    state: AppState,
) -> std::io::Result<()> {

    let listener = TcpListener::bind(address).await?;

    loop {
        let (stream, _) = listener.accept().await?;

        let state = state.clone();

        tokio::spawn(async move {
            if let Err(error) =
                connection::handle_connection(stream, state).await
            {
                eprintln!("Connection error: {}", error);
            }
        });
    }
}