# wasm-sendable

`#[sendable]` makes an `async fn`'s future `Send` on single-threaded wasm32.

Some exports require their futures to be `Send`, even on wasm32, and browser
`fetch` futures are not. The attribute keeps the `async fn` signature as
written and replaces only the body. On wasm32 without threads the body runs
inside [`send_wrapper::SendWrapper`], which asserts `Send`. On every other
target the body is unchanged.

## Example

```rust
use wasm_sendable::sendable;

struct Client {
    base: String,
}

impl Client {
    #[sendable]
    pub async fn url(&self, path: &str) -> Result<String, String> {
        Ok(format!("{}{path}", self.base))
    }
}

fn main() {
    let client = Client { base: "https://example.com".into() };
    let url = futures_executor::block_on(client.url("/todos/1"));
    assert_eq!(url.unwrap(), "https://example.com/todos/1");
}
```

## Limits

- The wrapper panics if its future is polled on another thread. wasm32 without
  threads never does.
- The attribute applies to `async fn` only, free or inside an impl block.
- It takes no arguments.
- There are no feature flags. The wrapper is used only when the target is
  wasm32 and the `atomics` target feature is off.

## Crates

- `wasm-sendable`: the runtime and the re-exported attribute. Depend on this one.
- `wasm-sendable-macro`: the proc macro, pulled in by `wasm-sendable`.

[`send_wrapper::SendWrapper`]: https://docs.rs/send_wrapper/0.6
