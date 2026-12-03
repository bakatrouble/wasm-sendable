# wasm-sendable-macro

The `#[sendable]` attribute: an `async fn` whose future is `Send` on
single-threaded wasm32.

This crate is the proc macro. Depend on [`wasm-sendable`], which re-exports the
attribute together with the runtime it expands to, rather than on this crate
directly.

The attribute keeps the `async fn` signature as written and replaces only the
body with a call to `::wasm_sendable::__private::wrap`.

[`wasm-sendable`]: https://crates.io/crates/wasm-sendable
