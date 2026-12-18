//! Shared Rust frontend and plugin contract generation for Cargo and the codegen CLI.
pub mod api;
pub mod compat;
pub mod coverage;
pub mod events;
mod operations;
mod output;
pub mod versions;
pub use output::{BindingTarget, prepare_bindings};

// Only the development contract is projected from today's Rust declarations.
pub const CURRENT: events::Contract = events::Contract {
    version: "0.3",
    lock: concat!(env!("CARGO_MANIFEST_DIR"), "/contracts/v0_3/abi.lock"),
    published: include_str!("../contracts/v0_3/abi.prefix"),
    prelude: include_str!("../contracts/v0_3/prelude.wit.in"),
};

/// Extracts doc comment lines from a slice of syn attributes, if any.
pub fn extract_doc_comments(attrs: &[syn::Attribute]) -> Option<String> {
    let mut lines = Vec::new();
    for attr in attrs {
        if attr.path().is_ident("doc")
            && let syn::Meta::NameValue(meta) = &attr.meta
            && let syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(lit),
                ..
            }) = &meta.value
        {
            let text = lit.value();
            lines.push(text.strip_prefix(' ').unwrap_or(&text).to_owned());
        }
    }
    if lines.is_empty() {
        None
    } else {
        Some(lines.join("\n"))
    }
}

fn named(ty: &events::Type, expected: &str) -> bool {
    matches!(ty, events::Type::Named { path, args } if path == expected && args.is_empty())
}

fn primitive(path: &str) -> Option<wit_encoder::Type> {
    use wit_encoder::Type as Wit;
    Some(match path {
        "bool" => Wit::Bool,
        "char" => Wit::Char,
        "String" => Wit::String,
        "u8" => Wit::U8,
        "u16" => Wit::U16,
        "u32" => Wit::U32,
        "u64" => Wit::U64,
        "i8" => Wit::S8,
        "i16" => Wit::S16,
        "i32" => Wit::S32,
        "i64" => Wit::S64,
        "f32" => Wit::F32,
        "f64" => Wit::F64,
        _ => return None,
    })
}

const MARKER: &str = "    // Generated declarations\n";

fn template_parts(template: &str) -> Result<(&str, &str), String> {
    template
        .split_once(MARKER)
        .filter(|(_, rest)| !rest.contains(MARKER))
        .ok_or_else(|| "expected exactly one generated declarations marker in WIT template".into())
}
