use std::io::{BufRead, Read, BufReader, Write};
use std::net::TcpStream;
use std::collections::HashMap;
use crate::network::protocol::request::{Context, Request};

pub fn parse_request(stream: &mut TcpStream) -> std::io::Result<Request> {
    let mut reader = BufReader::new(stream);

    // --- request line ---
    let mut request_line = String::new();
    reader.read_line(&mut request_line)?;

    let mut parts = request_line.trim().split_whitespace();
    let method = parts.next().unwrap_or("").to_string();
    let path = parts.next().unwrap_or("/").to_string();

    // --- headers ---
    let mut headers: HashMap<String, String> = HashMap::new();
    loop {
        let mut line = String::new();
        reader.read_line(&mut line)?;
        if line.trim().is_empty() {
            break; // blank line = end of headers
        }
        if let Some((key, value)) = line.split_once(':') {
            headers.insert(
                key.trim().to_lowercase(),      // lowercase for case-insensitive lookup
                value.trim().to_string(),
            );
        }
    }

    // --- body (based on Content-Length) ---
    let content_length = headers
        .get("content-length")
        .and_then(|len| len.parse::<usize>().ok())
        .unwrap_or(0);

    let mut body = vec![0; content_length];
    if content_length > 0 {
        reader.read_exact(&mut body)?;
    }

    Ok(Request {
        method,
        path,
        headers,
        body: String::from_utf8_lossy(&body).to_string(),
        context: Context::new(), // empty — no auth yet
    })
}

pub fn send_response(stream: &mut TcpStream, status: &str, body: &str) -> std::io::Result<()> {
    let response = format!(
        "HTTP/1.1 {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status, body.len(), body
    );
    stream.write_all(response.as_bytes())?;
    stream.flush()
}

pub fn send_error(stream: &mut TcpStream, status: &str, msg: &str) -> std::io::Result<()> {
    let body = format!(r#"{{"error":"{}"}}"#, msg);
    send_response(stream, status, &body)
}