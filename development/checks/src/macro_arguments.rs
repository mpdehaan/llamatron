// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a macro's tokens hold, parsed as the expressions they are, for the checks that read inside macros.

use proc_macro2::{Delimiter, Group, TokenStream, TokenTree};
use syn::parse::ParseStream;
use syn::punctuated::Punctuated;
use syn::{Expr, Macro, Pat, Token};

use crate::{last_name, rust_names};

/// What a macro is called with.
pub(crate) enum MacroArguments {
    /// The value, the pattern it is matched against and the guard after `if`, if any, of a `matches!`.
    Matches(Box<(Expr, Pat, Option<Expr>)>),
    /// The array or the repeated value of a `vec!`, such as `vec![0.0; 128]`.
    List(Box<Expr>),
    /// The expressions between any other macro's commas.
    Expressions(Vec<Expr>),
}

/// A macro's name, the last word of its path.
pub(crate) fn macro_name(called: &Macro) -> String {
    last_name(&called.path).unwrap_or_default()
}

/// What a macro is called with, or none where its tokens are no list of expressions, such as one of statements.
pub(crate) fn parse_macro(called: &Macro) -> Option<MacroArguments> {
    match macro_name(called).as_str() {
        rust_names::MATCHES => called
            .parse_body_with(parse_matches)
            .ok()
            .map(|parts| MacroArguments::Matches(Box::new(parts))),
        rust_names::VEC => syn::parse2(quote_list(&called.tokens))
            .ok()
            .map(|list| MacroArguments::List(Box::new(list))),
        _ => called
            .parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated)
            .ok()
            .map(|arguments| MacroArguments::Expressions(arguments.into_iter().collect())),
    }
}

/// A `matches!`'s tokens: the value, the pattern it is matched against, and the guard after `if`, if any.
fn parse_matches(input: ParseStream<'_>) -> syn::Result<(Expr, Pat, Option<Expr>)> {
    let value: Expr = input.parse()?;
    input.parse::<Token![,]>()?;
    let pattern = Pat::parse_multi_with_leading_vert(input)?;
    let guard = if input.peek(Token![if]) {
        input.parse::<Token![if]>()?;
        Some(input.parse::<Expr>()?)
    } else {
        None
    };
    // A trailing comma may close it.
    let _ = input.parse::<Option<Token![,]>>()?;
    Ok((value, pattern, guard))
}

/// A macro's tokens inside square brackets, so that they parse as the array or the repeated value they hold.
fn quote_list(tokens: &TokenStream) -> TokenStream {
    let bracketed = Group::new(Delimiter::Bracket, tokens.clone());
    TokenStream::from(TokenTree::Group(bracketed))
}
