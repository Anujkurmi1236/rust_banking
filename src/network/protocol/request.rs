use serde;
use std::collections::HashMap;

#[derive(Debug, serde::Deserialize)]
pub struct Request {
    pub method: String,
    pub path: String,
    #[serde(default)]
    pub headers: HashMap<String, String>,
    pub body: String,
    #[serde(default)]
    pub context: Context,
}

impl Request {
    /// Split path into segments, stripping leading '/'.
    /// for eg "/accounts/42" → ["accounts", "42"]
    pub fn segments(&self) -> Vec<&str> {
        self.path.trim_start_matches('/').split('/').collect()
    }
}

#[derive(Debug, Default, Clone)]
pub struct Context {
    values: HashMap<String, i64>,
}

impl Context {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert_user_id(&mut self, user_id: i64) {
        self.values.insert("user_id".to_string(), user_id);
    }

    pub fn user_id(&self) -> Option<i64> {
        self.values.get("user_id").copied()
    }

    pub fn get(&self, key: &str) -> Option<&i64> {
        self.values.get(key)
    }
}