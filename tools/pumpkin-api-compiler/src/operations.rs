//! Lower each opted-in operation once for WIT, Wasmtime and native imports.
use crate::{
    api::{self, Kind, Operation},
    events::Type,
    named, primitive,
};
use heck::{ToKebabCase, ToSnakeCase};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use std::fs;
use wit_encoder::{Ident, Params, Type as Wit};

pub const MODULES: [&str; 2] = ["datapack", "uuid"];
pub const SOURCE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../crates/pumpkin-plugin-host/src"
);

pub fn collect(module: &str) -> Result<Vec<Operation>, String> {
    let path = format!("{SOURCE}/{module}.rs");
    let src = fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
    api::discover(&format!("pumpkin_plugin_host::{module}"), &src)
        .map_err(|e| format!("{path}: {e}"))
}

fn borrowed(ty: &Type) -> Option<&Type> {
    if let Type::Reference {
        lifetime: None,
        mutable: false,
        target,
    } = ty
    {
        Some(target)
    } else {
        None
    }
}

fn server(ty: &Type) -> bool {
    let Some(ctx) = borrowed(ty) else {
        return false;
    };
    let server = "pumpkin_core::server::Server";
    named(ctx, server)
        || matches!(ctx, Type::Named { path, args } if path == "std::sync::Arc" && matches!(args.as_slice(), [s] if named(s,server)))
}

fn direct(ty: &Type) -> Option<(Wit, TokenStream)> {
    let Type::Named { path, args } = ty else {
        return None;
    };
    if !args.is_empty() {
        return None;
    }
    let wit = primitive(path)?;
    let id = format_ident!("{path}");
    Some((wit, quote!(#id)))
}

fn input(module: &str, ty: &Type, id: &syn::Ident) -> Option<(Wit, TokenStream, TokenStream)> {
    if borrowed(ty).is_some_and(|t| named(t, "str")) {
        Some((Wit::String, quote!(String), quote!(&#id)))
    } else if module == "datapack"
        && named(ty, "pumpkin_core::data::datapack::DatapackEnablePosition")
    {
        Some((
            Wit::named("enable-position"),
            quote!(WitEnablePosition),
            quote!(to_data_enable_position(#id)),
        ))
    } else if module == "uuid" && named(ty, "uuid::Uuid") {
        Some((
            Wit::named("uuid"),
            quote!(Uuid),
            quote!(Uuid::from_wit(&#id)),
        ))
    } else {
        let (wit, rust) = direct(ty)?;
        Some((wit, rust, quote!(#id)))
    }
}

fn output(module: &str, ty: &Type, value: TokenStream) -> Option<(Wit, TokenStream, TokenStream)> {
    if let Some((wire, rust)) = direct(ty) {
        return Some((wire, rust, value));
    }
    let Type::Named { path, args } = ty else {
        return None;
    };
    Some(match (path.as_str(), args.as_slice()) {
        ("uuid::Uuid", []) if module == "uuid" => (
            Wit::named("uuid"),
            quote!(Uuid),
            quote!(Uuid::to_wit(&#value)),
        ),
        ("pumpkin_core::data::datapack::DatapackInfo", []) if module == "datapack" => (
            Wit::named("datapack-info"),
            quote!(WitDatapackInfo),
            quote!(to_wit_datapack_info(#value)),
        ),
        ("Vec" | "Option", [inner]) => {
            if let Some((wire, rust)) = direct(inner) {
                return Some(if path == "Vec" {
                    (Wit::list(wire), quote!(Vec<#rust>), value)
                } else {
                    (Wit::option(wire), quote!(Option<#rust>), value)
                });
            }
            let (wire, rust, convert) = output(module, inner, quote!(item))?;
            let map = if named(inner, "pumpkin_core::data::datapack::DatapackInfo") {
                quote!(to_wit_datapack_info)
            } else {
                quote!(|item| #convert)
            };
            if path == "Vec" {
                (
                    Wit::list(wire),
                    quote!(Vec<#rust>),
                    quote!(#value.into_iter().map(#map).collect()),
                )
            } else {
                (
                    Wit::option(wire),
                    quote!(Option<#rust>),
                    quote!(#value.map(#map)),
                )
            }
        }
        ("Result", [ok, err]) if named(err, "String") => {
            if matches!(ok,Type::Tuple(items) if items.is_empty()) {
                (
                    Wit::result_err(Wit::String),
                    quote!(Result<(),String>),
                    value,
                )
            } else {
                let (wire, rust) = direct(ok)?;
                (
                    Wit::result_both(wire, Wit::String),
                    quote!(Result<#rust,String>),
                    value,
                )
            }
        }
        _ => return None,
    })
}

pub fn generate(module: &str, ops: &[Operation]) -> Result<(String, String), String> {
    let (prefix, suffix, resource) = match module {
        "datapack" => {
            let (prefix, suffix) = include_str!("../contracts/v0_2/datapack.wit.in")
                .split_once("    // Generated resource\n")
                .ok_or("missing datapack resource marker")?;
            (prefix, suffix, Some("datapack-manager"))
        }
        "uuid" => (
            "@since(version = 0.1.0)
interface uuid {
    /// A 128-bit UUID represented as two 64-bit integers.
    record uuid {
        high: u64,
        low: u64,
    }
",
            "}\n",
            None,
        ),
        _ => return Err(format!("unknown plugin interface {module}")),
    };
    let mut wit = prefix.to_owned();
    let indent = if let Some(name) = resource {
        wit.push_str(&format!("    /// Global manager for inspecting and controlling server datapacks.\n    resource {name} {{\n"));
        "        "
    } else {
        "    "
    };
    if ops.is_empty() {
        return Err(format!("{module}: no annotated operations"));
    }
    let mut sync = vec![];
    let mut blocking = vec![];
    for (index, op) in ops.iter().enumerate() {
        let error = |field: &str| {
            format!(
                "{SOURCE}/{module}.rs: v{} {}.{field}: unsupported API mapping",
                crate::CURRENT.version,
                op.path
            )
        };
        if op.resource.as_deref() != resource || op.receiver {
            return Err(error("resource"));
        }
        let mut args = Vec::new();
        let mut decls = Vec::new();
        let mut params = Params::empty();
        let mut setup = quote!();
        let public = match (&op.kind, resource, op.params.as_slice()) {
            (Kind::Method, Some(_), [(_, ctx), rest @ ..]) if server(ctx) => {
                decls.push(quote!(_res: Resource<WitDatapackManager>));
                if op.blocking {
                    args.push(quote!(&server));
                } else {
                    setup = quote!(let server=self.require_server()?;);
                    args.push(quote!(server));
                }
                rest
            }
            (Kind::Function, None, all) if !op.blocking => all,
            _ => return Err(error("receiver")),
        };
        for (name, ty) in public {
            let id = format_ident!("arg_{}", args.len());
            let (wire, rust, arg) = input(module, ty, &id).ok_or_else(|| error(name))?;
            params.push(name.to_kebab_case(), wire);
            decls.push(quote!(#id: #rust));
            args.push(arg);
        }
        let call = syn::parse_str::<syn::Path>(&op.path).map_err(|_| error("path"))?;
        let method =
            syn::parse_str::<syn::Ident>(&op.name.to_snake_case()).map_err(|_| error("name"))?;
        let value = quote!(#call(#(#args),*));
        let (result, ret, value) = if matches!(&op.result,Type::Tuple(items) if items.is_empty()) {
            (String::new(), quote!(()), value)
        } else {
            let (wire, ret, value) =
                output(module, &op.result, value).ok_or_else(|| error("result"))?;
            (format!(" -> {wire}"), ret, value)
        };
        if resource.is_none() || index != 0 {
            wit.push('\n');
        }
        if let Some(docs) = &op.docs {
            for line in docs.lines() {
                wit.push_str(&format!("{indent}/// {line}\n"));
            }
        }
        let mode = if op.blocking { "async " } else { "" };
        wit.push_str(&format!(
            "{indent}{}: {mode}func({params}){result};\n",
            Ident::new(op.name.clone())
        ));
        if op.blocking {
            blocking.push(quote! {
                async fn #method(accessor: &Accessor<PluginHostState, Self>, #(#decls),*) -> wasmtime::Result<#ret> {
                    let server = accessor.server()?;
                    run_blocking(accessor, move || #value).await
                }
            });
        } else {
            sync.push(quote! {
                fn #method(&mut self, #(#decls),*) -> wasmtime::Result<#ret> {
                    #setup
                    Ok(#value)
                }
            });
        }
    }
    let host = if resource.is_some() {
        wit.push_str("    }\n");
        quote! {
            impl HostDatapackManager for PluginHostState {
                #(#sync)*
                fn drop(&mut self, rep: Resource<WitDatapackManager>) -> wasmtime::Result<()> {
                    self.drop(rep)
                }
            }
            impl HostDatapackManagerWithStore<PluginHostState> for HasSelf<PluginHostState> {
                #(#blocking)*
            }
        }
    } else {
        quote!(impl Host for PluginHostState { #(#sync)* })
    };
    wit.push_str(suffix);
    Ok((wit, host.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn published_interfaces_match() {
        for module in MODULES {
            let (wit, host) = generate(module, &collect(module).unwrap()).unwrap();
            assert_eq!(
                wit,
                fs::read_to_string(crate::CURRENT.wit_dir().join(format!("{module}.wit"))).unwrap()
            );
            syn::parse_file(&host).unwrap();
        }
    }
}
