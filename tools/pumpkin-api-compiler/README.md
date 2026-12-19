# Pumpkin Plugin API Compiler

Pumpkin defines its plugin API in Rust. The compiler reads functions marked with `#[api]` in [pumpkin-plugin-host](https://github.com/MegalithOfficial/Pumpkin/tree/feat/plugin-api-compiler/crates/pumpkin-plugin-host) and event definitions in Pumpkin’s core. It generates the WIT interfaces and the Rust code that connects the SDK to the server.

Plugins built against older, supported API versions can run on the same server. The compiler uses frozen contracts and migration rules to generate adapters for those plugins. Changes that need custom behavior are handled in Rust.

Cargo runs the compiler when you build the host or SDK. If you’re changing the API, run this check from the repository root before opening a PR.

```sh
cargo run --locked -p pumpkin-codegen -- api check
```