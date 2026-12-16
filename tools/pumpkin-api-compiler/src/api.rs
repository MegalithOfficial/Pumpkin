//! Opt-in Rust operations. Rust execution and the exposed WIT call kind are separate.
use crate::{
    events::{Type, types::Names},
    extract_doc_comments,
};
use heck::ToKebabCase;
use quote::ToTokens;
use serde::Serialize;
use std::collections::BTreeSet;
use syn::{Attribute, FnArg, ImplItem, Item, Pat, ReturnType, Signature, Visibility};

#[derive(Default)]
struct Attr {
    resource: Option<String>,
    name: Option<String>,
    skip: bool,
    blocking: bool,
    constructor: bool,
    static_method: bool,
}

fn attr(attrs: &[Attribute], names: &Names) -> Result<Option<Attr>, String> {
    if attrs.iter().any(|a| a.path().is_ident("cfg_attr")) {
        return Err("conditional API metadata is unsupported".into());
    }
    let mut attrs = attrs.iter().filter(|a| names.macro_is(a.path(), "api"));
    let Some(attr) = attrs.next() else {
        return Ok(None);
    };
    if attrs.next().is_some() {
        return Err("duplicate #[api]".into());
    }
    let mut opts = Attr::default();
    if !matches!(attr.meta, syn::Meta::Path(_)) {
        let mut seen = BTreeSet::new();
        attr.parse_nested_meta(|meta| {
            let key = meta.path.require_ident()?.to_string();
            if !seen.insert(key.clone()) {
                return Err(meta.error("duplicate API option"));
            }
            match key.as_str() {
                "resource" | "name" => {
                    let value = meta.value()?.parse::<syn::LitStr>()?.value();
                    if value.is_empty() || value.to_kebab_case() != value {
                        return Err(meta.error("expected a kebab-case identifier"));
                    }
                    if key == "name" {
                        opts.name = Some(value)
                    } else {
                        opts.resource = Some(value)
                    }
                }
                "skip" => opts.skip = true,
                "blocking" => opts.blocking = true,
                "constructor" => opts.constructor = true,
                "static_method" => opts.static_method = true,
                _ => return Err(meta.error("unknown API option")),
            }
            Ok(())
        })
        .map_err(|e| e.to_string())?;
        if (opts.skip && seen.len() != 1)
            || (opts.constructor && (opts.static_method || opts.name.is_some()))
        {
            return Err("conflicting API options".into());
        }
    }
    Ok(Some(opts))
}

#[derive(Debug, Serialize, PartialEq)]
pub enum Kind {
    Function,
    Method,
    Static,
    Constructor,
}

#[derive(Debug, Serialize)]
pub struct Operation {
    pub path: String,
    pub name: String,
    pub resource: Option<String>,
    pub kind: Kind,
    pub docs: Option<String>,
    pub blocking: bool,
    pub receiver: bool,
    pub params: Vec<(String, Type)>,
    pub result: Type,
}

fn unconditional(attrs: &[Attribute]) -> Result<(), String> {
    if attrs
        .iter()
        .any(|a| a.path().is_ident("cfg") || a.path().is_ident("cfg_attr"))
    {
        return Err("conditional API declaration".into());
    }
    Ok(())
}

pub fn discover(module: &str, src: &str) -> Result<Vec<Operation>, String> {
    let file = syn::parse_file(src).map_err(|e| format!("{module}: {e}"))?;
    let names = Names::new(module, &file.items);
    let mut ops = Vec::new();
    let mut ids = BTreeSet::new();
    let mut add = |owner: &str,
                   attrs: &[Attribute],
                   sig: &Signature,
                   vis: &Visibility,
                   mut opts: Attr,
                   resource: Option<&String>|
     -> Result<(), String> {
        if opts.skip {
            return Ok(());
        }
        let path = format!("{owner}::{}", sig.ident);
        if !matches!(vis, Visibility::Public(_))
            || sig.asyncness.is_some()
            || matches!(sig.safety, syn::Safety::Unsafe(_))
            || sig.abi.is_some()
            || sig.variadic.is_some()
            || !sig.generics.params.is_empty()
            || sig.generics.where_clause.is_some()
        {
            return Err(format!(
                "{path}: expected public synchronous non-generic Rust function"
            ));
        }
        unconditional(attrs).map_err(|e| format!("{path}: {e}"))?;
        if let Some(parent) = resource {
            if opts.resource.as_ref().is_some_and(|r| r != parent) {
                return Err(format!("{path}: conflicting resource"));
            }
            opts.resource = Some(parent.clone());
        }
        let kind = if opts.resource.is_none() {
            if opts.constructor || opts.static_method {
                return Err(format!("{path}: missing resource"));
            }
            Kind::Function
        } else if opts.constructor {
            Kind::Constructor
        } else if opts.static_method {
            Kind::Static
        } else {
            Kind::Method
        };
        let name = if opts.constructor {
            "constructor".into()
        } else {
            opts.name
                .unwrap_or_else(|| sig.ident.to_string().to_kebab_case())
        };
        if !ids.insert((opts.resource.clone(), name.clone())) {
            return Err(format!("{path}: duplicate operation {name}"));
        }
        let mut params = Vec::new();
        let mut receiver = false;
        for arg in &sig.inputs {
            match arg {
                FnArg::Receiver(r)
                    if kind == Kind::Method
                        && matches!(r.kind, syn::ReceiverKind::Reference(_, None, None)) =>
                {
                    receiver = true
                }
                FnArg::Typed(p) => {
                    unconditional(&p.attrs)?;
                    let Pat::Ident(id) = p.pat.as_ref() else {
                        return Err(format!("{path}: expected named argument"));
                    };
                    let ty = names
                        .lower(&p.ty)
                        .map_err(|e| format!("{path}.{}: {e}", id.ident))?;
                    params.push((id.ident.to_string(), ty));
                }
                _ => return Err(format!("{path}: unsupported receiver")),
            }
        }
        let result = match &sig.output {
            ReturnType::Default => Type::Tuple(vec![]),
            ReturnType::Type(_, ty) => names.lower(ty).map_err(|e| format!("{path}: {e}"))?,
        };
        ops.push(Operation {
            path,
            name,
            resource: opts.resource,
            kind,
            docs: extract_doc_comments(attrs),
            blocking: opts.blocking,
            receiver,
            params,
            result,
        });
        Ok(())
    };
    for item in &file.items {
        match item {
            Item::Mod(m) => {
                return Err(format!(
                    "{module}::{}: nested API modules are unsupported",
                    m.ident
                ));
            }
            Item::Fn(f) => {
                if let Some(opts) = attr(&f.attrs, &names)? {
                    add(module, &f.attrs, &f.sig, &f.vis, opts, None)?
                }
            }
            Item::Impl(i) => {
                let parent = attr(&i.attrs, &names)?;
                if parent.as_ref().is_some_and(|a| {
                    a.resource.is_none()
                        || a.skip
                        || a.blocking
                        || a.constructor
                        || a.static_method
                        || a.name.is_some()
                }) {
                    return Err("impl requires #[api(resource = ...)]".into());
                }
                let owner = format!("{module}::{}", i.self_ty.to_token_stream());
                for item in &i.items {
                    let ImplItem::Fn(f) = item else { continue };
                    let opts = attr(&f.attrs, &names)?;
                    if opts.is_none()
                        && (parent.is_none() || !matches!(f.vis, Visibility::Public(_)))
                    {
                        continue;
                    }
                    unconditional(&i.attrs)?;
                    if i.trait_.is_some() || !i.generics.params.is_empty() {
                        return Err(format!("{owner}: expected inherent non-generic impl"));
                    }
                    add(
                        &owner,
                        &f.attrs,
                        &f.sig,
                        &f.vis,
                        opts.unwrap_or_default(),
                        parent.as_ref().and_then(|p| p.resource.as_ref()),
                    )?;
                }
            }
            _ => {}
        }
    }
    Ok(ops)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opt_in_and_method_overrides() {
        let src = r#"
        pub fn hidden(){}
        #[api] pub fn free(){}
        #[api(resource="player")] impl Player {
            #[api(constructor)] pub fn new()->Self{Self}
            #[api(static_method)] pub fn count()->u32{1}
            #[api(name="get-ping")] pub fn ping(&self)->u32{1}
            #[api(skip)] pub fn helper(){}
            fn private(){}
        }"#;
        let ops = discover("test", src).unwrap();
        assert_eq!(
            ops.iter()
                .map(|o| (&o.kind, o.name.as_str()))
                .collect::<Vec<_>>(),
            [
                (&Kind::Function, "free"),
                (&Kind::Constructor, "constructor"),
                (&Kind::Static, "count"),
                (&Kind::Method, "get-ping")
            ]
        );
        assert!(ops[3].receiver);
        assert!(discover("test", &src.replace("get-ping", "count")).is_err());
        assert!(discover("test", &src.replace("pub fn free()", "pub fn free<T>()")).is_err());
    }
}
