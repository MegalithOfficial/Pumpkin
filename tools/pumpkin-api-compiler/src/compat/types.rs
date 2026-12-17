//! Structural conversions stop at explicit enum adapters. Unchanged fields move
//! directly; no defaults, field matching by position, or implicit case mappings.
use super::{RustBindings, legacy::wire_type, schema::Schema, services::interface};
use heck::{ToSnakeCase, ToUpperCamelCase};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use wit_parser::{Resolve, Type, TypeDefKind};

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct TypeAdapter {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_current: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_legacy: Option<String>,
}

pub(super) enum Shape {
    Enum(String),
    Record(String),
    List(String),
    Option(String),
}

#[derive(Debug, Clone, Serialize)]
pub(super) enum Conversion {
    Enum {
        path: String,
        origin: String,
        adapter: String,
    },
    Record {
        path: String,
        origin: String,
        fields: BTreeMap<String, Conversion>,
    },
    List(Box<Conversion>),
    Option(Box<Conversion>),
}

pub(super) struct Planner<'a> {
    pub resolve: &'a Resolve,
    pub old: &'a Schema,
    pub new: &'a Schema,
    pub rules: &'a BTreeMap<String, TypeAdapter>,
    pub used: BTreeSet<(String, bool)>,
}

impl Planner<'_> {
    pub fn convert(&mut self, old: &str, new: &str, input: bool) -> Result<Conversion, String> {
        match (self.old.shapes.get(old), self.new.shapes.get(new)) {
            (Some(Shape::Enum(a)), Some(Shape::Enum(b))) if a == b => {
                let key = if input { "to_current" } else { "to_legacy" };
                let adapter = self
                    .rules
                    .get(a)
                    .and_then(|r| {
                        if input {
                            r.to_current.as_ref()
                        } else {
                            r.to_legacy.as_ref()
                        }
                    })
                    .ok_or_else(|| format!("{a} requires an explicit {key} adapter"))?;
                syn::parse_str::<syn::Ident>(adapter)
                    .map_err(|_| format!("invalid adapter {adapter}"))?;
                self.used.insert((a.clone(), input));
                Ok(Conversion::Enum {
                    path: a.clone(),
                    origin: super::version_of(self.resolve, a).ok_or("missing type version")?,
                    adapter: adapter.clone(),
                })
            }
            (Some(Shape::Record(a)), Some(Shape::Record(b))) if a == b => {
                let left = &self.old.records[a];
                let right = &self.new.records[b];
                if !left.iter().map(|f| &f.0).eq(right.iter().map(|f| &f.0)) {
                    return Err(format!(
                        "{a}: changed record fields require an operation adapter"
                    ));
                }
                let mut fields = BTreeMap::new();
                for ((name, x), (_, y)) in left.iter().zip(right) {
                    if x != y {
                        fields.insert(name.clone(), self.convert(x, y, input)?);
                    }
                }
                if fields.is_empty() {
                    return Err(format!("{a}: record identity changed"));
                }
                Ok(Conversion::Record {
                    path: a.clone(),
                    origin: super::version_of(self.resolve, a).ok_or("missing type version")?,
                    fields,
                })
            }
            (Some(Shape::List(a)), Some(Shape::List(b))) => {
                Ok(Conversion::List(Box::new(self.convert(a, b, input)?)))
            }
            (Some(Shape::Option(a)), Some(Shape::Option(b))) => {
                Ok(Conversion::Option(Box::new(self.convert(a, b, input)?)))
            }
            _ => Err("incompatible types require an operation adapter".into()),
        }
    }
}

pub(crate) type Definitions = BTreeMap<String, BTreeMap<String, TokenStream>>;
pub(crate) fn declarations(defs: Definitions) -> TokenStream {
    let mut output = TokenStream::new();
    for (name, types) in defs {
        let module = format_ident!("{name}");
        let types = types.into_values();
        output.extend(quote!(mod #module {#(#types)*}));
    }
    output
}

impl Conversion {
    pub fn validate(&self, bindings: &RustBindings) -> Result<(), String> {
        match self {
            Self::Enum { path, adapter, .. } => bindings.adapter(path, adapter).map(drop),
            Self::Record { fields, .. } => fields.values().try_for_each(|c| c.validate(bindings)),
            Self::List(c) | Self::Option(c) => c.validate(bindings),
        }
    }

    // Return the historical wire type and the expression converting one value.
    pub fn emit(
        &self,
        old: &Resolve,
        input: bool,
        value: TokenStream,
        bindings: &RustBindings,
        defs: &mut Definitions,
    ) -> Result<(TokenStream, TokenStream), String> {
        let (path, origin) = match self {
            Self::List(c) | Self::Option(c) => {
                let (ty, expr) = c.emit(old, input, quote!(item), bindings, defs)?;
                return Ok(if matches!(self, Self::List(_)) {
                    (
                        quote!(Vec<#ty>),
                        quote!(#value.into_iter().map(|item|#expr).collect::<Vec<_>>()),
                    )
                } else {
                    (quote!(Option<#ty>), quote!(#value.map(|item|#expr)))
                });
            }
            Self::Record { path, origin, .. } | Self::Enum { path, origin, .. } => (path, origin),
        };
        let (owner, name) = path.split_once("/type:").ok_or("invalid type path")?;
        let iface = interface(old, owner)?;
        let id = iface.types[name];
        let module = iface.name.as_ref().ok_or("missing interface name")?;
        let module = format_ident!("v{}_{}", origin.replace('.', "_"), module.to_snake_case());
        let ident = format_ident!("{}", name.to_upper_camel_case());
        let historical = quote!(crate::runtime::#module::#ident);
        let derives = quote!(#[derive(wasmtime::component::ComponentType,wasmtime::component::Lift,wasmtime::component::Lower)]);
        let (definition, expr) = match (self, &old.types[id].kind) {
            (Self::Enum { adapter, .. }, TypeDefKind::Enum(e)) => {
                let cases = e.cases.iter().map(|c| {
                    let name = &c.name;
                    let case = format_ident!("{}", name.to_upper_camel_case());
                    quote!(#[component(name=#name)] #case)
                });
                let repr = match e.tag() {
                    wit_parser::Int::U8 => quote!(u8),
                    wit_parser::Int::U16 => quote!(u16),
                    wit_parser::Int::U32 => quote!(u32),
                    wit_parser::Int::U64 => quote!(u64),
                };
                let function = bindings.adapter(path, adapter)?;
                (
                    quote!(#derives #[derive(Clone,Copy)] #[component(enum)] #[repr(#repr)] pub(super) enum #ident {#(#cases,)*}),
                    quote!(#function(#value)),
                )
            }
            (Self::Record { fields, .. }, TypeDefKind::Record(record)) => {
                let mut members = Vec::new();
                let mut init = Vec::new();
                for f in &record.fields {
                    let name = &f.name;
                    let field = syn::parse_str::<syn::Ident>(&name.to_snake_case())
                        .map_err(|_| format!("unsupported Rust field {name}"))?;
                    let source = quote!(#value.#field);
                    let (ty, expr) = if let Some(c) = fields.get(name) {
                        c.emit(old, input, source, bindings, defs)?
                    } else {
                        (wire_type(old, f.ty)?, source)
                    };
                    members.push(quote!(#[component(name=#name)] pub(super) #field:#ty));
                    init.push(quote!(#field:#expr));
                }
                let target = if input {
                    wire_type(old, Type::Id(id))?
                } else {
                    historical.clone()
                };
                (
                    quote!(#derives #[component(record)] pub(super) struct #ident {#(#members,)*}),
                    quote!(#target{#(#init,)*}),
                )
            }
            _ => return Err(format!("unsupported historical type {path}")),
        };
        defs.entry(module.to_string())
            .or_default()
            .insert(path.clone(), definition);
        Ok((historical, expr))
    }
}
