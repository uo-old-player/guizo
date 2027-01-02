// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//! Macros that a person writes for a project of their own, in the three forms that there are: a derive, an
//! attribute, and a macro that is called by its name. They use `syn` and `quote`. Those of `plain` do not.
use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{Data, DeriveInput, Fields, FnArg, Ident, ItemFn, LitInt, LitStr, Pat, Token, parse_macro_input};

/// `#[derive(Describe)]`: a method that says what the type is made of. `#[describe(name = "..")]` gives another
/// name, and `#[describe(skip)]` leaves a field out.
#[proc_macro_derive(Describe, attributes(describe))]
pub fn describe(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match described(&input) {
        Ok(made) => made.into(),
        Err(error) => error.to_compile_error().into(),
    }
}

/// What the attributes of a type or of a field say: another name, and whether to leave it out.
fn said(attributes: &[syn::Attribute]) -> syn::Result<(Option<String>, bool)> {
    let (mut name, mut skip) = (None, false);
    for attribute in attributes.iter().filter(|a| a.path().is_ident("describe")) {
        attribute.parse_nested_meta(|meta| {
            if meta.path.is_ident("skip") {
                skip = true;
                Ok(())
            } else if meta.path.is_ident("name") {
                name = Some(meta.value()?.parse::<LitStr>()?.value());
                Ok(())
            } else {
                Err(meta.error("expected `name` or `skip`"))
            }
        })?;
    }
    Ok((name, skip))
}

fn described(input: &DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let ident = &input.ident;
    let name = said(&input.attrs)?.0.unwrap_or_else(|| ident.to_string());
    let (impls, types, wheres) = input.generics.split_for_impl();
    let body = match &input.data {
        Data::Struct(data) => {
            let mut parts = Vec::new();
            for (at, field) in data.fields.iter().enumerate() {
                let (other, skip) = said(&field.attrs)?;
                if skip {
                    continue;
                }
                let index = syn::Index::from(at);
                let place = match &field.ident {
                    Some(ident) => quote!(self.#ident),
                    None => quote!(self.#index),
                };
                let label = other.or(field.ident.as_ref().map(|i| i.to_string())).unwrap_or_else(|| at.to_string());
                parts.push(quote!(out.push_str(&format!(" {}={:?}", #label, #place));));
            }
            quote! {
                let mut out = String::from(#name);
                #(#parts)*
                out
            }
        }
        Data::Enum(data) => {
            let mut arms = Vec::new();
            for variant in data.variants.iter() {
                let (ident, count) = (&variant.ident, variant.fields.len());
                let label = said(&variant.attrs)?.0.unwrap_or_else(|| ident.to_string());
                let shape = match &variant.fields {
                    Fields::Named(_) => quote!({ .. }),
                    Fields::Unnamed(_) => quote!((..)),
                    Fields::Unit => quote!(),
                };
                arms.push(quote!(Self::#ident #shape => format!("{}::{}/{}", #name, #label, #count)));
            }
            quote!(match self { #(#arms),* })
        }
        Data::Union(_) => return Err(syn::Error::new_spanned(ident, "a union has no description")),
    };
    Ok(quote! {
        impl #impls Describe for #ident #types #wheres {
            fn describe(&self) -> String {
                #body
            }
        }
    })
}

/// `#[counted]` or `#[counted(step = 2)]`: the function counts its calls, in a static with its name.
#[proc_macro_attribute]
pub fn counted(arguments: TokenStream, item: TokenStream) -> TokenStream {
    let step = if arguments.is_empty() {
        quote!(1)
    } else {
        let step = parse_macro_input!(arguments as Step).0;
        quote!(#step)
    };
    let ItemFn { attrs, vis, sig, block } = parse_macro_input!(item as ItemFn);
    let counter = format_ident!("{}_CALLS", sig.ident.to_string().to_uppercase());
    let names = sig.inputs.iter().filter_map(|argument| match argument {
        FnArg::Typed(typed) => match &*typed.pat {
            Pat::Ident(name) => Some(name.ident.to_string()),
            _ => None,
        },
        FnArg::Receiver(_) => None,
    });
    let doc = format!(" Takes {}.", names.collect::<Vec<_>>().join(" and "));
    quote! {
        #vis static #counter: ::std::sync::atomic::AtomicU32 = ::std::sync::atomic::AtomicU32::new(0);
        #(#attrs)*
        #[doc = #doc]
        #vis #sig {
            #counter.fetch_add(#step, ::std::sync::atomic::Ordering::Relaxed);
            #block
        }
    }
    .into()
}

struct Step(LitInt);

impl Parse for Step {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let name: Ident = input.parse()?;
        if name != "step" {
            return Err(syn::Error::new(name.span(), "expected `step`"));
        }
        input.parse::<Token![=]>()?;
        input.parse().map(Step)
    }
}

/// `table! { NAME: "a" => 1, "b" => 2 }`: a constant with the pairs, sorted while the program builds.
#[proc_macro]
pub fn table(input: TokenStream) -> TokenStream {
    let Table { name, mut rows } = parse_macro_input!(input as Table);
    rows.sort_by_key(|row| row.0.value());
    let (keys, values): (Vec<_>, Vec<_>) = rows.into_iter().unzip();
    let size = keys.len();
    quote!(pub const #name: [(&str, u32); #size] = [#((#keys, #values)),*];).into()
}

struct Table {
    name: Ident,
    rows: Vec<(LitStr, LitInt)>,
}

impl Parse for Table {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let name = input.parse()?;
        input.parse::<Token![:]>()?;
        let row = |input: ParseStream| {
            let key = input.parse()?;
            input.parse::<Token![=>]>()?;
            Ok((key, input.parse()?))
        };
        let rows = Punctuated::<_, Token![,]>::parse_terminated_with(input, row)?;
        Ok(Table { name, rows: rows.into_iter().collect() })
    }
}
