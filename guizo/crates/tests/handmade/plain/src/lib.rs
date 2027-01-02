// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//! The three forms of a macro again, with nothing but the tokens that the compiler gives: this crate depends on
//! no other.
use proc_macro::{Delimiter, Group, Literal, TokenStream, TokenTree};

/// `backwards!(a b c)`: the tokens from the last to the first.
#[proc_macro]
pub fn backwards(input: TokenStream) -> TokenStream {
    let mut tokens: Vec<TokenTree> = input.into_iter().collect();
    tokens.reverse();
    tokens.into_iter().collect()
}

/// `count_tokens!(..)`: how many tokens it was given, with those inside of parentheses and braces.
#[proc_macro]
pub fn count_tokens(input: TokenStream) -> TokenStream {
    let number = TokenTree::from(Literal::usize_unsuffixed(count(input)));
    TokenTree::from(Group::new(Delimiter::Parenthesis, number.into())).into()
}

fn count(tokens: TokenStream) -> usize {
    let mut found = 0;
    for token in tokens {
        found += 1;
        if let TokenTree::Group(group) = token {
            found += count(group.stream());
        }
    }
    found
}

/// `#[renamed(name)]`: the same item, with another name.
#[proc_macro_attribute]
pub fn renamed(arguments: TokenStream, item: TokenStream) -> TokenStream {
    let mut name = arguments.to_string().parse::<TokenStream>().unwrap().into_iter().next();
    let mut out = TokenStream::new();
    for token in item {
        let of_the_language = ["pub", "fn", "struct", "const"].contains(&token.to_string().as_str());
        let token = match token {
            TokenTree::Ident(_) if !of_the_language && name.is_some() => name.take().unwrap(),
            other => other,
        };
        out.extend([token]);
    }
    out
}

/// `#[derive(Named)]`: a constant with the name of the type. It is written as a text, and read as tokens.
#[proc_macro_derive(Named)]
pub fn named(input: TokenStream) -> TokenStream {
    let mut words = input.into_iter().skip_while(|t| !["struct", "enum"].contains(&t.to_string().as_str())).skip(1);
    let name = words.next().unwrap().to_string();
    format!("impl {name} {{ pub const NAME: &'static str = {name:?}; }}").parse().unwrap()
}
