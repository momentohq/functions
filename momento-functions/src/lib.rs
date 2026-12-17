//! Momento Functions in one crate.
//!
//! This crate re-exports the crates that make up the Functions SDK, so a function can depend
//! on `momento-functions` alone. Each module is behind a cargo feature of the same name; all of
//! them are on by default. Depend on the individual crates if you want finer control.
//!
//! Functions use `wasm32-wasip2` as the target architecture and the
//! [Component Model](https://component-model.bytecodealliance.org/) to describe the ABI.
//!
//! | Module | Crate | What it is for |
//! |---|---|---|
//! | [`bytes`] | `momento-functions-bytes` | `Data`, `Fields` and the `Encode` / `Extract` codecs |
//! | [`guest_web`] | `momento-functions-guest-web` | Web functions: `invoke!`, `web_handler!`, streaming and SSE responses |
//! | [`guest_event`] | `momento-functions-guest-event` | Event functions: `event_handler!` |
//! | [`event`] | `momento-functions-event` | Trigger another function's event handler |
//! | [`valkey`] | `momento-functions-valkey` | Valkey clients and the Momento `Database` helpers |
//! | [`cache`] | `momento-functions-cache` | Serverless cache scalars and lists |
//! | [`http`] | `momento-functions-http` | Outbound HTTP, including SSE |
//! | [`log`] | `momento-functions-log` | `log` adapter |
//! | [`token`] | `momento-functions-token` | Momento token generation |
//! | [`aws_auth`], [`aws_ddb`], [`aws_lambda`], [`aws_s3`], [`aws_secrets_manager`] | `momento-functions-aws-*` | AWS clients over federated IAM roles |
//!
//! A function exports exactly one entry point, so use either [`guest_web`] or [`guest_event`]
//! in a given component, never both.

#[cfg(feature = "aws-auth")]
pub use momento_functions_aws_auth as aws_auth;
#[cfg(feature = "aws-ddb")]
pub use momento_functions_aws_ddb as aws_ddb;
#[cfg(feature = "aws-lambda")]
pub use momento_functions_aws_lambda as aws_lambda;
#[cfg(feature = "aws-s3")]
pub use momento_functions_aws_s3 as aws_s3;
#[cfg(feature = "aws-secrets-manager")]
pub use momento_functions_aws_secrets_manager as aws_secrets_manager;
#[cfg(feature = "bytes")]
pub use momento_functions_bytes as bytes;
#[cfg(feature = "cache")]
pub use momento_functions_cache as cache;
#[cfg(feature = "cache")]
pub use momento_functions_cache_list as cache_list;
#[cfg(feature = "event")]
pub use momento_functions_event as event;
#[cfg(feature = "guest-event")]
pub use momento_functions_guest_event as guest_event;
#[cfg(feature = "guest-web")]
pub use momento_functions_guest_web as guest_web;
#[cfg(feature = "http")]
pub use momento_functions_http as http;
#[cfg(feature = "log")]
pub use momento_functions_log as log;
#[cfg(feature = "token")]
pub use momento_functions_token as token;
#[cfg(feature = "valkey")]
pub use momento_functions_valkey as valkey;
