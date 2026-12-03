//! `#[sendable]`: an `async fn` whose future is `Send` on single-threaded wasm32.
//!
//! Some exports, such as BoltFFI's, require their futures to be `Send` even on
//! wasm32. A browser `fetch` future is not `Send`. On wasm32 without threads
//! there is one thread, so the future is wrapped in
//! [`send_wrapper::SendWrapper`], which asserts `Send` and panics at runtime if
//! it is ever polled on another thread. On every other target the wrapper is
//! absent and the future is returned unchanged.
//!
//! ```ignore
//! use wasm_sendable::sendable;
//!
//! struct Client;
//!
//! impl Client {
//!     #[sendable]
//!     pub async fn fetch(&self, url: String) -> Result<String, std::io::Error> {
//!         Ok(url)
//!     }
//! }
//! ```

// The expansion names this crate by its path, which lets the tests here use it.
extern crate self as wasm_sendable;

pub use wasm_sendable_macro::sendable;

/// Support code for the macro's expansion. Not part of the public API.
#[doc(hidden)]
pub mod __private {
    use std::future::Future;

    /// Wraps a future so it is `Send` on wasm32 with no threads.
    #[cfg(all(target_arch = "wasm32", not(target_feature = "atomics")))]
    pub fn wrap<F: Future>(future: F) -> send_wrapper::SendWrapper<F> {
        send_wrapper::SendWrapper::new(future)
    }

    /// Returns the future unchanged on every other target.
    #[cfg(not(all(target_arch = "wasm32", not(target_feature = "atomics"))))]
    pub fn wrap<F: Future>(future: F) -> F {
        future
    }
}

#[cfg(test)]
mod tests {
    use super::sendable;
    use std::rc::Rc;

    struct Store {
        value: String,
    }

    impl Store {
        #[sendable]
        async fn read(&self, key: &str) -> Result<String, String> {
            // An `Rc` held across an `await` makes the future `!Send` without
            // the wrapper; the wrapper covers it.
            let held = Rc::new(self.value.clone());
            std::future::ready(()).await;
            if key.is_empty() {
                return Err("empty key".into());
            }
            let parsed: u32 = "7".parse().map_err(|_| "bad number".to_string())?;
            Ok(format!("{held}:{parsed}"))
        }
    }

    #[test]
    fn the_body_runs_and_returns_its_value() {
        let store = Store { value: "v".into() };
        let result = futures_executor::block_on(store.read("k"));
        assert_eq!(result, Ok("v:7".to_string()));
    }

    #[test]
    fn an_early_return_is_the_functions_return() {
        let store = Store { value: "v".into() };
        let result = futures_executor::block_on(store.read(""));
        assert_eq!(result, Err("empty key".to_string()));
    }

    #[test]
    fn a_unit_async_fn_compiles() {
        #[sendable]
        async fn unit() {}
        futures_executor::block_on(unit());
    }

    // On wasm32 without threads the returned future must be `Send`, even
    // though its body holds an `Rc` across an `await`. A compile-time check:
    // the test builds for wasm32 and is not run there.
    #[cfg(all(target_arch = "wasm32", not(target_feature = "atomics")))]
    #[test]
    fn the_future_is_send_on_wasm32() {
        fn assert_send<T: Send>(_: &T) {}

        let store = Store { value: "v".into() };
        let future = store.read("k");
        assert_send(&future);
    }
}
