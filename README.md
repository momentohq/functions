# Momento Functions

Momento Functions are how you can extend Momento.

A work in progress, you can learn more about Functions by reaching out to support@momentohq.com

Functions run on Momento's service hosts, and offer a powerful scripting capability.

* Use the Momento host interfaces to interact with Momento features within your cache
* Use the AWS host interfaces to use a managed, hot channel to talk to AWS resources
* Use the HTTP host interfaces to reach out to anything you want

This repository holds crates for Momento Functions guest code.

To see some of what you can do with Functions, you can look at [the examples](./examples/).

## Getting started

### One-time setup

* Install Rust: https://rustup.rs
* Add the Momento Functions compile target: `rustup target add wasm32-wasip2`

### Make a project

`cargo init --lib hello`

### Set up build configuration

Add a file `.cargo/config.toml` that sets the build target, for convenience.

```toml
[build]
target = "wasm32-wasip2"
```

### Set up `Cargo.toml`

Add this to build the right kind of artifact:

```toml
[lib]
crate-type = ["cdylib"]
```

Pull in only the crates you actually need. For a basic web function, the
guest macro and the off-guest buffer crate are enough:

```toml
[dependencies]
momento-functions-bytes     = { version = "0" }
momento-functions-guest-web = { version = "0" }
```

For an Event function, swap `guest-web` for `guest-event`. Other capabilities
live in their own focused crates — add them as you go:

| Crate                                   | For                                                    |
|-----------------------------------------|--------------------------------------------------------|
| `momento-functions-serverless-cache`    | Scalar items in a Momento cache                        |
| `momento-functions-serverless-cache-list` | Lists in a Momento cache                             |
| `momento-functions-valkey`              | Valkey databases and managed clusters                  |
| `momento-functions-http`                | Outbound HTTP requests                                 |
| `momento-functions-token`               | Disposable Momento tokens                              |
| `momento-functions-aws-auth`            | Credentials for the AWS crates, via an IAM role        |
| `momento-functions-aws-ddb`             | DynamoDB                                               |
| `momento-functions-aws-s3`              | S3                                                     |
| `momento-functions-aws-secrets-manager` | Secrets Manager                                        |

The `log` crate's macros go to the log destinations you give the function when you
deploy it.

### Write a Function

The simplest function is a pong response web function. You can put this in `lib.rs`.

```rust
use momento_functions_bytes::Data;
use momento_functions_guest_web::invoke;

invoke!(ping);
fn ping(_payload: Data) -> &'static str {
    "pong"
}
```

`Data` is a buffer that can stay on the host instead of being copied into your
function's memory — useful when you're just passing bodies through. Call
`Data::into_bytes()` when you actually need the bytes, or read it through
`std::io::Read` to process a request body as it arrives.

For typed JSON in/out, swap the payload type for `momento_functions_bytes::encoding::Json<T>`:

```rust
use momento_functions_bytes::encoding::Json;
use momento_functions_guest_web::invoke;

#[derive(serde::Deserialize)]
struct Request { name: String }

#[derive(serde::Serialize)]
struct Response { message: String }

invoke!(greet);
fn greet(Json(request): Json<Request>) -> Json<Response> {
    Json(Response { message: format!("Hello, {}!", request.name) })
}
```

For more substantial Functions — cache, Valkey, HTTP integrations (Turbopuffer,
OpenAI), DynamoDB, S3 and Secrets Manager, disposable token vending, logging,
event functions — see [`examples/`](./examples/).
Each is its own minimal crate so you can copy a `Cargo.toml` as a starter.

### Build and deploy

**Build**: `cargo build --release`

**Deploy**

Deploying takes two calls to the Momento control plane:

1. `PutWasm` uploads `target/wasm32-wasip2/release/hello.wasm`.
2. `PutWebFunction` (or `PutEventFunction`) creates the function `ping`, or a new version
   of it, from that wasm. This is where you set its environment variables and log
   destinations.

**Invoke**

Invoke a web function by sending a request to its name.

```bash
curl \
  https://api.functions.$MOMENTO_CELL_HOSTNAME/function/ping \
  -H "authorization: $MOMENTO_API_KEY" \
  -d 'ping'
```

Anything after the name, such as `/function/ping/some/path`, is passed to the function as
its path.

### Going further

From here, you should look at [the examples](./examples/). Momento Functions are a limited
environment, but the supported feature set is growing.

## Developing a Function

### Wasi support and standard library

Using `wasm32-wasip2`, you have access to `std::time`. Most other `std` wasip2 interfaces will panic at runtime.

| `std` wasi interface | status                                                                     |
|----------------------|----------------------------------------------------------------------------|
| time                 | `SystemTime` and `Instant` supported                                       |
| environment          | supported, populated from function configuration                           |
| error                | supported, but empty; also unavailable due to lack of io interface support |
| exit                 | unsupported - it does panic though, which may work well enough for you     |
| filesystem_preopens  | unsupported                                                                |
| filesystem_types     | unsupported                                                                |
| stderr               | supported, but just outputs to system log                                  |
| stdin                | unsupported                                                                |
| stdout               | supported, but just outputs to system log                                  |
| streams              | unsupported                                                                |

Other wasi interfaces are not defined and will result in a linking error when you upload your Function.

### Environment details

You are running under a `wasmtime` host. Unless otherwise specified, the host you're running on is undefined.
You are effectively running as a stateless web server.

As the ecosystem matures, new limits may be created and execution location semantics may change.

If you hit an error you don't think you should - e.g., you updated Rust locally and now your Functions don't
link - please reach out to support@momentohq.com
