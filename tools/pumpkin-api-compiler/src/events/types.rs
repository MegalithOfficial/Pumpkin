use quote::ToTokens;
use serde::Serialize;
use std::collections::HashMap;
use syn::{GenericArgument, Item, PathArguments, TypeParamBound, UseTree};

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Type {
    Named {
        path: String,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        args: Vec<Type>,
    },
    Tuple(Vec<Type>),
    Slice(Box<Type>),
    Array {
        element: Box<Type>,
        len: usize,
    },
    Reference {
        lifetime: Option<String>,
        mutable: bool,
        target: Box<Type>,
    },
    Dyn(Vec<String>),
}

impl Type {
    pub(super) fn named(path: &str) -> Self {
        Self::Named {
            path: path.into(),
            args: Vec::new(),
        }
    }
}

/// Expand explicit imports and local declarations without guessing through glob re-exports.
#[derive(Default)]
pub(crate) struct Names {
    root: String,
    imports: HashMap<String, String>,
}

impl Names {
    pub(crate) fn new(module: &str, items: &[Item]) -> Self {
        let mut names = Self {
            root: module.split("::").next().unwrap_or(module).into(),
            imports: HashMap::new(),
        };
        names.imports.insert("self".into(), module.into());
        if let Some((parent, _)) = module.rsplit_once("::") {
            names.imports.insert("super".into(), parent.into());
        }
        for item in items {
            let ident = match item {
                Item::Use(import) => {
                    names.import("", &import.tree);
                    continue;
                }
                Item::Enum(e) => &e.ident,
                Item::Struct(s) => &s.ident,
                Item::Type(t) => &t.ident,
                _ => continue,
            };
            names
                .imports
                .insert(ident.to_string(), format!("{module}::{ident}"));
        }
        names
    }

    fn import(&mut self, prefix: &str, tree: &UseTree) {
        match tree {
            UseTree::Path(p) => {
                let name = p.ident.to_string();
                let root = match (prefix.is_empty(), name.as_str()) {
                    (true, "crate") => &self.root,
                    (true, "super" | "self") => self.imports.get(&name).unwrap_or(&name),
                    _ => &name,
                };
                self.import(&format!("{prefix}{root}::"), &p.tree);
            }
            UseTree::Group(g) => {
                for child in &g.items {
                    self.import(prefix, child);
                }
            }
            UseTree::Name(n) if n.ident == "self" => {
                let module = prefix.trim_end_matches("::");
                if let Some(name) = module.rsplit("::").next() {
                    self.imports.insert(name.into(), module.into());
                }
            }
            UseTree::Name(n) => {
                self.imports
                    .insert(n.ident.to_string(), format!("{prefix}{}", n.ident));
            }
            UseTree::Rename(r) if r.ident == "self" => {
                self.imports
                    .insert(r.rename.to_string(), prefix.trim_end_matches("::").into());
            }
            UseTree::Rename(r) => {
                self.imports
                    .insert(r.rename.to_string(), format!("{prefix}{}", r.ident));
            }
            UseTree::Glob(_) => {}
        }
    }

    pub(crate) fn macro_is(&self, path: &syn::Path, name: &str) -> bool {
        self.path(path)
            .is_ok_and(|resolved| resolved.rsplit("::").next() == Some(name))
    }

    pub(crate) fn path(&self, path: &syn::Path) -> Result<String, String> {
        let mut segments = path.segments.iter();
        let first = segments
            .next()
            .expect("non-empty Rust path")
            .ident
            .to_string();
        let mut name = match first.as_str() {
            "crate" => self.root.clone(),
            _ if path.leading_colon.is_some() => first,
            _ => self.imports.get(&first).cloned().unwrap_or(first),
        };
        for segment in segments {
            name.push_str("::");
            name.push_str(&segment.ident.to_string());
        }
        if path
            .segments
            .iter()
            .rev()
            .skip(1)
            .any(|s| !s.arguments.is_none())
        {
            return Err(format!("unsupported path {}", path.to_token_stream()));
        }
        Ok(name)
    }

    pub(crate) fn lower(&self, ty: &syn::Type) -> Result<Type, String> {
        let unsupported = || format!("unsupported event type {}", ty.to_token_stream());
        match ty {
            syn::Type::Path(p) if p.qself.is_none() => {
                let path = self.path(&p.path)?;
                let mut args = Vec::new();
                match &p.path.segments.last().ok_or_else(unsupported)?.arguments {
                    PathArguments::None => {}
                    PathArguments::AngleBracketed(params) => {
                        for arg in &params.args {
                            let GenericArgument::Type(inner) = arg else {
                                return Err(unsupported());
                            };
                            args.push(self.lower(inner)?);
                        }
                    }
                    PathArguments::Parenthesized(_) => return Err(unsupported()),
                }
                Ok(Type::Named { path, args })
            }
            syn::Type::Tuple(t) => t
                .elems
                .iter()
                .map(|elem| self.lower(elem))
                .collect::<Result<_, _>>()
                .map(Type::Tuple),
            syn::Type::Array(a) => {
                let syn::Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Int(len),
                    ..
                }) = &a.len
                else {
                    return Err(unsupported());
                };
                Ok(Type::Array {
                    element: Box::new(self.lower(&a.elem)?),
                    len: len.base10_parse().map_err(|_| unsupported())?,
                })
            }
            syn::Type::Slice(s) => Ok(Type::Slice(Box::new(self.lower(&s.elem)?))),
            syn::Type::Reference(r) => Ok(Type::Reference {
                lifetime: r.lifetime.as_ref().map(ToString::to_string),
                mutable: r.mutability.is_some(),
                target: Box::new(self.lower(&r.elem)?),
            }),
            syn::Type::TraitObject(t) => {
                let mut bounds = Vec::new();
                for bound in &t.bounds {
                    let TypeParamBound::Trait(tr) = bound else {
                        return Err(unsupported());
                    };
                    if tr.lifetimes.is_some()
                        || tr.path.segments.iter().any(|s| !s.arguments.is_none())
                    {
                        return Err(unsupported());
                    }
                    bounds.push(self.path(&tr.path)?);
                }
                Ok(Type::Dyn(bounds))
            }
            _ => Err(unsupported()),
        }
    }
}
