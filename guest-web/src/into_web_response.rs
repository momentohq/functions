use crate::response::WebResponse;
use momento_functions_bytes::{
    Data,
    encoding::{Encode, Json},
};
use serde::Serialize;

const BINARY: &str = "application/octet-stream";
const JSON: &str = "application/json; charset=utf-8";
const TEXT: &str = "text/plain; charset=utf-8";

/// Values returned by a function implemented with the [crate::invoke!] macro must implement this trait.
pub trait IntoWebResponse {
    fn response(self) -> WebResponse;
}

impl IntoWebResponse for Vec<u8> {
    fn response(self) -> WebResponse {
        WebResponse::with_content(200, BINARY, self)
    }
}

impl IntoWebResponse for &[u8] {
    fn response(self) -> WebResponse {
        WebResponse::with_content(200, BINARY, self)
    }
}

impl IntoWebResponse for String {
    fn response(self) -> WebResponse {
        WebResponse::with_content(200, TEXT, self)
    }
}

impl IntoWebResponse for &str {
    fn response(self) -> WebResponse {
        WebResponse::with_content(200, TEXT, self)
    }
}

impl IntoWebResponse for () {
    fn response(self) -> WebResponse {
        WebResponse::new().with_status(204)
    }
}

impl IntoWebResponse for Option<Vec<u8>> {
    fn response(self) -> WebResponse {
        WebResponse::with_content(200, BINARY, self.unwrap_or_default())
    }
}

impl IntoWebResponse for Option<String> {
    fn response(self) -> WebResponse {
        WebResponse::with_content(200, TEXT, self.unwrap_or_default())
    }
}

fn encode_failure(error: impl std::fmt::Display) -> WebResponse {
    WebResponse::with_content(500, TEXT, format!("Failed to encode response: {error}"))
}

impl IntoWebResponse for serde_json::Value {
    fn response(self) -> WebResponse {
        match serde_json::to_vec(&self) {
            Ok(body) => WebResponse::with_content(200, JSON, body),
            Err(e) => encode_failure(e),
        }
    }
}

impl<T: Serialize> IntoWebResponse for Json<T> {
    fn response(self) -> WebResponse {
        match self.try_serialize() {
            Ok(body) => WebResponse::with_content(200, JSON, body),
            Err(e) => encode_failure(e),
        }
    }
}

impl IntoWebResponse for Data {
    fn response(self) -> WebResponse {
        WebResponse::with_content(200, BINARY, self)
    }
}
