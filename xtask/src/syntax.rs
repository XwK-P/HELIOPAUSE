//! Small helps for reading Rust code.

use proc_macro2::{Spacing, TokenStream, TokenTree};

/// Every name and sign in code that is not read as Rust.
pub fn words(tokens: &TokenStream) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut joined = false;
    for token in tokens.clone() {
        match token {
            TokenTree::Group(group) => found.extend(words(&group.stream())),
            TokenTree::Punct(sign) => {
                match found.last_mut() {
                    Some(last) if joined => last.push(sign.as_char()),
                    _ => found.push(sign.as_char().to_string()),
                }
                joined = sign.spacing() == Spacing::Joint;
                continue;
            }
            other => found.push(other.to_string()),
        }
        joined = false;
    }
    found
}
