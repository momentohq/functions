use momento_functions_bytes::Data;
use momento_functions_guest_web::{WebRequest, invoke};

invoke!(function_environment);
fn function_environment(request: WebRequest<Data>) -> String {
    format!(
        r#"Function: {},
Invocation ID: {},
Query parameters: {},
HTTP method: {}
HTTP path: {}
"#,
        std::env::var("__FUNCTION_NAME").unwrap_or_default(),
        request.invocation_id(),
        request
            .query()
            .entries()
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join(", "),
        request.method(),
        request.path()
    )
}
