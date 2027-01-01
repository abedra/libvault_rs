use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
pub struct KeyValueResponseData {
    pub data: HashMap<String, String>,
}

#[derive(Debug, Deserialize)]
pub struct KeyValueV2Response {
    pub data: KeyValueResponseData,
}

#[derive(Debug, Deserialize)]
pub struct KeyValueV1Response {
    pub data: HashMap<String, String>,
}

#[derive(Debug, PartialEq)]
pub struct KeyValueResponse {
    pub data: HashMap<String, String>,
}

impl KeyValueResponse {
    pub fn new(data: HashMap<String, String>) -> Self {
        Self { data }
    }
}
