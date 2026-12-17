# Momento Functions

Momento Functions are how you can extend Momento.

A work in progress, you can learn more about Functions by reaching out to support@momentohq.com

Functions run on Momento's service hosts, and offer a powerful scripting capability.

* Use the Momento host interfaces to interact with Momento caches and databases
* Use the AWS host interfaces to use a managed, hot channel to talk to AWS resources
* Use the HTTP host interfaces to reach out to anything you want

This repository holds crates for Momento Functions guest code.

> **The `preview` branch targets Functions Next**, the next generation of Functions, and will
> become the `1.0` release of these crates. The host interfaces are defined in
> [`wit-next/`](./wit-next/), which mirrors the definitions the Momento host implements. Functions
> are account functions: they are not attached to a cache, so every cache call names its cache.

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
momento-functions-bytes     = { version = "1" }
momento-functions-guest-web = { version = "1" }
```

For an event function, swap `guest-web` for `guest-event`. If you would rather have one
dependency, `momento-functions` re-exports all of the crates below behind cargo features.

| Crate | What it is for |
|---|---|
| `momento-functions-bytes` | `Data`, `Fields` and the `Encode` / `Extract` codecs |
| `momento-functions-guest-web` | Web functions: `invoke!`, `web_handler!`, streaming and SSE responses |
| `momento-functions-guest-event` | Event functions: `event_handler!` |
| `momento-functions-event` | Trigger another function's event handler |
| `momento-functions-valkey` | Valkey clients, and the [`Database` helpers](./valkey/README.md) for Momento databases |
| `momento-functions-cache`, `momento-functions-cache-list` | Serverless cache scalars and lists |
| `momento-functions-http` | Outbound HTTP, including SSE |
| `momento-functions-host-log` (also `momento-functions-log`) | `log` adapter |
| `momento-functions-token` | Momento token generation |
| `momento-functions-aws-auth`, `-aws-s3`, `-aws-ddb`, `-aws-lambda`, `-aws-secrets-manager` | AWS clients over federated IAM roles |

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
`Data::try_into_bytes()` when you actually need the bytes, or read it through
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

For a portfolio of more substantial Functions — cache, Valkey, HTTP
integrations (Turbopuffer, OpenAI), AWS S3 / Secrets Manager, disposable
token vending, structured logging, event functions — see [`examples/`](./examples/).
Each is its own minimal crate so you can copy a `Cargo.toml` as a starter.

### Build and invoke

**Build**: `cargo build --release`

**Invoke**

Functions Next are account functions. Invoke one by its name:

```bash
curl \
  https://api.functions.$MOMENTO_CELL_HOSTNAME/function/ping \
  -H "authorization: $MOMENTO_API_KEY" \
  -d 'ping'
```

Tooling for uploading account functions is still being worked out and will be documented here
when it lands.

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

### Dropped in Functions Next

Functions Next does not carry over every host interface of the earlier crates. These are gone
from `preview`, with no compatibility shims:

* Topics (`momento-functions-topic`): there is no publish interface.
* Spawn (`momento-functions-spawn`, `momento-functions-guest-spawn`): replaced by event
  functions. Use `momento-functions-event` to trigger one and `momento-functions-guest-event`
  to write one.
* The earlier Web Function interface with a separate streaming interface, and the earlier
  logging interface with topic and CloudWatch destinations. Web functions now receive a
  responder, and log destinations are configured on the function in the control plane.
* HTTP `invoke_with_timeout` (use `Request::with_request_timeout`) and SigV4 signing with
  hard-coded keys (only IAM role federation remains), and AWS credentials from hard-coded keys.
* The `momento-functions-host` and `momento-functions-wit` crates, which bound the earlier
  combined world.

`momento-functions` and `momento-functions-log` keep their names: the first is now a facade
over the crates above, and the second re-exports `momento-functions-host-log`.

### Momento database helpers

`momento_functions_valkey::Database` wraps a Momento database (a Valkey database) with one
method per legacy Momento cache API: scalars, dictionaries, sets, lists and sorted sets. Each
method sends a single RESP command through the host's Valkey interface.

Some legacy APIs can't be provided, because they need a pipeline, `MULTI`/`EXEC` or a script,
none of which Functions can use, or because Valkey has no equivalent:

| Not supported | Why |
|---|---|
| Collection TTLs (ttl, refresh-on-write) on dictionary, set, list and sorted set writes, and a TTL on increments | Needs a second `PEXPIRE` applied atomically |
| `truncate...ToSize` on list pushes and concatenations | Needs a push and an `LTRIM` atomically |
| List pops that return the list length, and `listErase` by index range | Needs a second command, or a script |
| setIfNotEqual, setIfPresentAndNotEqual, setIfAbsentOrEqual | `SET` has no "not equal", and `NX`/`XX`/`IFEQ` can't be combined |
| getWithHash, setIfHash | Valkey has no value hashing |
| keysExist per key, setBatch with a TTL | Needs a call per key, or a pipeline |
| sortedSetUnionStore | `ZUNIONSTORE` is not allowed by the host |
| Topics and control plane operations | Not available to Functions |

See [`valkey/README.md`](./valkey/README.md) for the full mapping of supported methods to
commands, and for how TTLs and multi-key commands behave.

### Keeping WIT in sync

Each crate that binds a host interface carries its own copy of the WIT it uses, because a
crates.io package can't read files outside its directory. [`wit-next/`](./wit-next/) is the
source of truth: copy the host's `wit-next` over it, then run `./scripts/check-wit-sync.sh --fix`
to refresh the per-crate copies. CI runs `./scripts/check-wit-sync.sh` to catch drift.

### Environment details

You are running under a `wasmtime` host. Unless otherwise specified, the host you're running on is undefined.
You are effectively running as a stateless web server.

Each invocation gets a fresh instance. Your function can read `__FUNCTION_NAME` and
`__INVOCATION_ID` from its environment, or use `WebEnvironment` / `EventEnvironment`. There is
no `__CACHE_NAME`, because functions aren't attached to a cache.

As the ecosystem matures, new limits may be created and execution location semantics may change.

If you hit an error you don't think you should - e.g., you updated Rust locally and now your Functions don't
link - please reach out to support@momentohq.com
