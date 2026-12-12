# IP check Worker

A Cloudflare Worker that returns the `CF-Connecting-IP` request header as plain
text. A missing header returns an empty body with status 200. IPv4 and IPv6
addresses are returned verbatim.

## Build and validate

Use the pinned Rust toolchain from `rust-toolchain.toml` and the existing managed
compiler cache. Install the matching Worker build tool and run the native
response-contract tests and release build:

```sh
cargo install --locked --version 0.9.0 worker-build
cargo test --locked
worker-build --release . --locked
```

The Worker build generates the runtime-required JavaScript/Wasm glue under
ignored `build/`; no JavaScript source is tracked. `wrangler.toml` points to
that generated module and invokes the locked Rust build. For a local preview,
run `wrangler dev --local`. Deploy with `wrangler deploy` only when intended.
