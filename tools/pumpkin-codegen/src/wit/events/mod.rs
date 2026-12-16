//! Rust event declarations for WIT and host generation.
//! Run `cargo run --locked -p pumpkin-codegen -- event-ir` to inspect the IR as JSON.
//! Fields retain declaration order. Event names sort independently of the WIT ABI.

mod types;

use super::utils::extract_doc_comments;
use serde::Serialize;
use std::{collections::BTreeMap, fs, path::Path};
use syn::{Attribute, Fields, Item, ItemStruct, Token, punctuated::Punctuated};
use types::Names;
pub use types::Type;

#[derive(Debug, Serialize)]
pub struct Event {
    pub path: String,
    pub docs: Option<String>,
    pub cancellable: bool,
    pub fields: Vec<Field>,
}

#[derive(Debug, Serialize)]
pub struct Field {
    pub name: String,
    pub docs: Option<String>,
    pub ty: Type,
}

/// The dispatcher keys payloads by their unqualified Rust names.
pub fn collect() -> Result<BTreeMap<String, Event>, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../crates/pumpkin-core/src/plugin/api/events");
    let mut events = BTreeMap::new();
    read_module(&root, "pumpkin_core::plugin::api::events", &mut events)?;
    Ok(events)
}

fn read_module(
    dir: &Path,
    module: &str,
    events: &mut BTreeMap<String, Event>,
) -> Result<(), String> {
    let index = dir.join("mod.rs");
    let file = if index.is_file() {
        index
    } else {
        dir.with_extension("rs")
    };
    let source = fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    let parsed = syn::parse_file(&source).map_err(|e| format!("{}: {e}", file.display()))?;
    visit(dir, module, &parsed.items, events)
}

fn conditional(attrs: &[Attribute]) -> bool {
    attrs
        .iter()
        .any(|a| a.path().is_ident("cfg") || a.path().is_ident("cfg_attr"))
}

fn visit(
    dir: &Path,
    module: &str,
    items: &[Item],
    events: &mut BTreeMap<String, Event>,
) -> Result<(), String> {
    let names = Names::new(module, items);
    for item in items {
        match item {
            Item::Mod(child) => {
                if child.attrs.iter().any(|a| {
                    a.path().is_ident("cfg")
                        && a.parse_args::<syn::Ident>().is_ok_and(|id| id == "test")
                }) {
                    continue;
                }
                let path = format!("{module}::{}", child.ident);
                if conditional(&child.attrs)
                    || child.attrs.iter().any(|a| a.path().is_ident("path"))
                {
                    return Err(format!(
                        "{path}: unsupported conditional or redirected module"
                    ));
                }
                let child_dir = dir.join(child.ident.to_string());
                if let Some((_, items)) = &child.content {
                    visit(&child_dir, &path, items, events)?;
                } else {
                    read_module(&child_dir, &path, events)?;
                }
            }
            Item::Struct(item) => {
                let name = item.ident.to_string();
                let path = format!("{module}::{name}");
                if item.attrs.iter().any(|a| a.path().is_ident("cfg_attr")) {
                    return Err(format!("{path}: conditional attributes are unsupported"));
                }
                if !derives_event(&item.attrs).map_err(|e| format!("{path}: {e}"))? {
                    continue;
                }
                if let Some(previous) = events.get(&name) {
                    return Err(format!(
                        "Duplicate payload name in {} and {path}",
                        previous.path
                    ));
                }
                events.insert(name, parse_event(item, path, &names)?);
            }
            _ => {}
        }
    }
    Ok(())
}

fn derives_event(attrs: &[Attribute]) -> syn::Result<bool> {
    for attr in attrs.iter().filter(|a| a.path().is_ident("derive")) {
        let paths = attr.parse_args_with(Punctuated::<syn::Path, Token![,]>::parse_terminated)?;
        if paths
            .iter()
            .any(|p| p.segments.last().is_some_and(|s| s.ident == "Event"))
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn parse_event(item: &ItemStruct, path: String, names: &Names) -> Result<Event, String> {
    let Fields::Named(fields) = &item.fields else {
        return Err(format!("{path}: expected named fields"));
    };
    if conditional(&item.attrs) || fields.named.iter().any(|f| conditional(&f.attrs)) {
        return Err(format!(
            "{path}: conditional events and fields are unsupported"
        ));
    }
    if !item.generics.params.is_empty() {
        return Err(format!("{path}: generic events are unsupported"));
    }
    let cancellable = item.attrs.iter().any(|a| {
        a.path()
            .segments
            .last()
            .is_some_and(|s| s.ident == "cancellable")
    });
    let mut result = Vec::new();
    for field in &fields.named {
        let name = field.ident.as_ref().expect("named field").to_string();
        if cancellable && name == "cancelled" {
            return Err(format!("{path}: #[cancellable] already adds cancelled"));
        }
        let ty = names
            .lower(&field.ty)
            .map_err(|e| format!("{path}.{name}: {e}"))?;
        result.push(Field {
            name,
            docs: extract_doc_comments(&field.attrs),
            ty,
        });
    }
    // Mirror pumpkin_macros::cancellable, which appends this field after parsing.
    if cancellable {
        result.push(Field {
            name: "cancelled".into(),
            docs: None,
            ty: Type::named("bool"),
        });
    }
    Ok(Event {
        path,
        docs: extract_doc_comments(&item.attrs),
        cancellable,
        fields: result,
    })
}

#[cfg(test)]
mod tests;
