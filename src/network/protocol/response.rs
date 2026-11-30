#[derive(Debug)]
pub struct Response {
    pub status: String,
    pub body: String,
}

impl Response {
    pub fn ok_json(body: serde_json::Value) -> Self {
        Self { status: "200 OK".into(), body: body.to_string() }
    }

    pub fn unauthorized(msg: &str) -> Self {
        Self {
            status: "401 Unauthorized".into(),
            body: serde_json::json!({ "error": msg }).to_string(),
        }
    }

    pub fn bad_request(msg: &str) -> Self {
        Self {
            status: "400 Bad Request".into(),
            body: serde_json::json!({ "error": msg }).to_string(),
        }
    }

    pub fn not_found(msg: &str) -> Self {
        Self {
            status: "404 Not Found".into(),
            body: serde_json::json!({ "error": msg }).to_string(),
        }
    }

    pub fn internal(msg: &str) -> Self {
        Self {
            status: "500 Internal Server Error".into(),
            body: serde_json::json!({ "error": msg }).to_string(),
        }
    }
}
