# wasm-sendable

`#[sendable]`: an `async fn` whose future is `Send` on single-threaded wasm32.

BoltFFI requires exported futures to be `Send`, and browser `fetch` futures are
not. The attribute keeps the `async fn` signature as written and replaces only
the body, which runs inside `send_wrapper::SendWrapper` on wasm32 without
threads. On every other target the body is unchanged.

The wrapper panics if its future is polled on another thread, which wasm32
without threads never does.

Crates: `wasm-sendable` (the runtime and the re-exported attribute) and
`wasm-sendable-macro` (the proc macro).

Tests: `cargo test` runs on the host. `cargo test --no-run --target
wasm32-unknown-unknown` builds the wasm-only `Send` assertion.
