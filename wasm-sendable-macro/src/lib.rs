//! The `#[sendable]` attribute.
//!
//! It keeps an `async fn` exactly as written, so its signature stays visible
//! to whatever reads it (BoltFFI reads the signature of each export), and
//! replaces only the body. The body runs inside
//! `::wasm_sendable::__private::wrap`, which asserts `Send` on wasm32 and does
//! nothing on other targets. The return type is copied from the signature so
//! the `?` operator inside the body has a type to convert into.

use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::quote;
use syn::{Error, ItemFn, ReturnType, parse_macro_input};

/// Rewrites the body of an `async fn` so its future is `Send` on wasm32.
///
/// Takes no arguments. Applies only to `async fn`, free or inside an impl.
#[proc_macro_attribute]
pub fn sendable(attr: TokenStream, item: TokenStream) -> TokenStream {
    if !attr.is_empty() {
        return Error::new(Span::call_site(), "#[sendable] takes no arguments")
            .to_compile_error()
            .into();
    }

    let mut function = parse_macro_input!(item as ItemFn);
    if function.sig.asyncness.is_none() {
        return Error::new_spanned(&function.sig, "#[sendable] applies to an `async fn`")
            .to_compile_error()
            .into();
    }

    let output: proc_macro2::TokenStream = match &function.sig.output {
        ReturnType::Default => quote!(()),
        ReturnType::Type(_, ty) => quote!(#ty),
    };
    let body = &function.block;
    let wrapped: proc_macro2::TokenStream = quote! {
        {
            let value: #output = ::wasm_sendable::__private::wrap(async move #body).await;
            value
        }
    };
    match syn::parse2(wrapped) {
        Ok(block) => function.block = block,
        Err(error) => return error.to_compile_error().into(),
    }

    quote!(#function).into()
}
