use serde;

#[derive(Debug, serde::Deserialize)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub body: String,
}

impl Request {
    /// Split path into segments, stripping leading '/'.
    /// for eg "/accounts/42" → ["accounts", "42"]
    pub fn segments(&self) -> Vec<&str> {
        self.path.trim_start_matches('/').split('/').collect()
    }
}