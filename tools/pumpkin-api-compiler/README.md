# Pumpkin Plugin API compiler

Cargo builds the host and SDK from the development contract in `CURRENT`. Each build
script writes its own WIT and Rust glue to `OUT_DIR`. The checked-in WIT is also
consumed outside this workspace. Review changes to it as public API changes.

## Editing the current contract

- Core event modules define payloads. Projection rules control which fields guests
  can read and write. Keep dispatch and cancellation decisions in gameplay code.
- In `pumpkin-plugin-host`, use `#[api]` on a function or
  `#[api(resource = "…")]` on an impl. Public methods in that impl are exported
  unless marked `#[api(skip)]`. Use `#[api(name = "…")]` for a different WIT name.
  See `uuid.rs` and `datapack.rs` for the supported interfaces. Register new
  modules and their type conversions in `operations.rs`.
- Each `.wit.in` template closes its own interface. Keep exactly one indented
  `// Generated declarations` line inside it. The compiler replaces that line and
  resolves the resulting package with its sibling interfaces.

Run these commands from the workspace root. The IR and coverage reports are
diagnostic. A missing static dispatch site needs review because a generic caller
may fire the event.

```sh
cargo run --locked -p pumpkin-codegen -- event-ir-v0.2
cargo run --locked -p pumpkin-codegen -- event-coverage
cargo run --locked -p pumpkin-codegen -- event-wit-sync
cargo run --locked -p pumpkin-codegen -- api check
```

`event-wit-sync` updates the event ABI lock and the Rust-derived event, datapack
and UUID interfaces. Use `wit` for the full package including Java and Bedrock
packet mappings. That command requires matching vanilla registry data.

## Version changes

Only run `api freeze MAJOR.MINOR` after a release decision. It locks the checked
package, ABI ordering and event policies. `api new MAJOR.MINOR` stages a successor
and an adjacent `migration.json`. Activation requires updating the compiler's
development contract and the runtime bindings together.

Review `api diff OLD NEW` and `api plan OLD [INTERMEDIATE ...] NEW`. Supply every
intermediate contract in order. The plan uses version-independent operation paths.
Register custom Rust adapters and enum case paths in the compiler's
`RustBindings` before checking or freezing the successor. The two-version guest
test uses synthetic contracts and does not publish a new API.
