use super::{Argument, Route};
use proc_macro2::{Literal, TokenStream};
use quote::quote;
use serde_json::Value;
use std::collections::BTreeMap;

/// Rust paths supplied by the binding generator. Migration files can only
/// select existing paths, never inject Rust expressions.
#[derive(Default)]
pub struct RustBindings {
    pub operations: BTreeMap<String, syn::Path>,
    pub adapters: BTreeMap<String, syn::Path>,
    /// Indexed by target operation, parameter name and WIT enum case.
    pub cases: BTreeMap<(String, String, String), syn::Path>,
}

impl RustBindings {
    fn operation(&self, target: &str) -> Result<&syn::Path, String> {
        self.operations
            .get(target)
            .ok_or_else(|| format!("missing Rust binding for {target}"))
    }

    pub(super) fn adapter(&self, source: &str, name: &str) -> Result<&syn::Path, String> {
        self.adapters
            .get(name)
            .ok_or_else(|| format!("{source}: missing adapter {name}"))
    }

    fn enum_case(&self, route: &Route, name: &str, value: &str) -> Result<&syn::Path, String> {
        let key = (route.target.clone(), name.to_owned(), value.to_owned());
        self.cases
            .get(&key)
            .ok_or_else(|| format!("{}: missing enum mapping for {name}.{value}", route.target))
    }

    pub(crate) fn check_migration(&self, route: &Route) -> Result<(), String> {
        for conversion in route.inputs.values().chain(&route.output) {
            conversion.validate(self)?;
        }
        if let Some(name) = &route.adapter {
            self.adapter(&route.source, name)?;
            if route.args.last() == Some(&Argument::Target) {
                self.operation(&route.target)?;
            }
        }
        for (&index, name) in &route.enum_params {
            let Some(Argument::Default(Value::String(value))) = route.args.get(index) else {
                return Err(format!("{}: invalid enum default for {name}", route.source));
            };
            self.enum_case(route, name, value)?;
        }
        Ok(())
    }

    /// Generate a call with each original argument consumed once. The caller
    /// owns the surrounding async context and host resource handling.
    pub fn call(&self, route: &Route, inputs: &[TokenStream]) -> Result<TokenStream, String> {
        if !route.inputs.is_empty() || route.output.is_some() {
            return Err("type adapters require historical wire bindings".into());
        }
        if route.receiver.is_some() {
            return Err("resource migration requires a validated host receiver".into());
        }
        let callable = match &route.adapter {
            Some(name) => self.adapter(&route.source, name)?,
            None => self.operation(&route.target)?,
        };
        let args = self.arguments(route, inputs)?;
        Ok(quote!(#callable(#(#args),*)))
    }

    pub(super) fn arguments(
        &self,
        route: &Route,
        inputs: &[TokenStream],
    ) -> Result<Vec<TokenStream>, String> {
        let mut args = Vec::with_capacity(route.args.len());
        let mut consumed = 0;
        for (index, argument) in route.args.iter().enumerate() {
            let expr = match argument {
                Argument::Target if route.adapter.is_some() => {
                    let target = self.operation(&route.target)?;
                    quote!(#target)
                }
                Argument::Input(i) if *i == consumed && consumed < inputs.len() => {
                    consumed += 1;
                    inputs[*i].clone()
                }
                Argument::Default(Value::String(value)) => {
                    if let Some(name) = route.enum_params.get(&index) {
                        let case = self.enum_case(route, name, value)?;
                        quote!(#case)
                    } else {
                        quote!(::std::string::String::from(#value))
                    }
                }
                Argument::Default(Value::Bool(value)) => quote!(#value),
                Argument::Default(Value::Number(value)) => {
                    let literal = if let Some(n) = value.as_u64() {
                        Literal::u64_unsuffixed(n)
                    } else if let Some(n) = value.as_i64() {
                        Literal::i64_unsuffixed(n)
                    } else {
                        return Err(format!("{}: expected integer default", route.source));
                    };
                    quote!(#literal)
                }
                _ => return Err(format!("{}: invalid argument {index}", route.source)),
            };
            args.push(expr);
        }
        if consumed != inputs.len() {
            return Err(format!("{}: unused input arguments", route.source));
        }
        Ok(args)
    }
}

/// Emit only assignments approved by `merge_fields`. The caller supplies
/// the concrete Rust fields and already converted, typed values.
pub fn assignments(
    fields: &[String],
    target: &syn::Ident,
    bindings: &BTreeMap<String, (syn::Ident, TokenStream)>,
) -> Result<TokenStream, String> {
    let mut result = TokenStream::new();
    for name in fields {
        let (field, value) = bindings
            .get(name)
            .ok_or_else(|| format!("missing writeback binding for {name}"))?;
        result.extend(quote!(#target.#field = #value;));
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compat::{Rules, plan};
    use std::{fs, process::Command};
    use wit_parser::Resolve;

    #[test]
    fn direct_calls_compile_and_preserve_unrelated_abilities()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut old = Resolve::default();
        old.push_str(
            "before.wit",
            "package fixture:api@0.2.0; interface player {
            teleport: func(x: s32); set-flying: func(bits: u8, flying: bool);
        }",
        )?;
        let mut new = Resolve::default();
        new.push_str(
            "after.wit",
            "package fixture:api@0.3.0; interface player {
            enum cause { plugin, game } travel: func(x: s32, reason: cause);
        }",
        )?;
        let rules = Rules {
            renames: BTreeMap::from([(
                "fixture:api/player/teleport".into(),
                "fixture:api/player/travel".into(),
            )]),
            defaults: BTreeMap::from([(
                "fixture:api/player/teleport/reason".into(),
                Value::from("plugin"),
            )]),
            adapters: BTreeMap::from([(
                "fixture:api/player/set-flying".into(),
                "legacy_flight".into(),
            )]),
            ..Rules::default()
        };
        let routes = plan(&[&old, &new], &[rules])?;
        let [flight, travel] = routes.as_slice() else {
            return Err("expected both routes".into());
        };
        let mut bindings = RustBindings::default();
        bindings
            .operations
            .insert(travel.target.clone(), syn::parse_quote!(travel));
        let inputs = [quote!(&mut flags), quote!(true)];
        assert!(bindings.call(flight, &inputs).is_err());
        assert!(bindings.check_migration(travel).is_err());
        assert!(bindings.call(travel, &[quote!(7)]).is_err());
        bindings
            .adapters
            .insert("legacy_flight".into(), syn::parse_quote!(set_flying));
        bindings.cases.insert(
            (travel.target.clone(), "reason".into(), "plugin".into()),
            syn::parse_quote!(Cause::Plugin),
        );
        bindings.check_migration(travel)?;
        let flight_call = bindings.call(flight, &inputs)?;
        let travel_call = bindings.call(travel, &[quote!(7)])?;
        let source = quote! {
            enum Cause { Plugin }
            fn travel(x:i32, cause:Cause) { assert_eq!(x,7); assert!(matches!(cause,Cause::Plugin)); }
            fn set_flying(flags:&mut u8, flying:bool) { *flags=(*flags & !2) | ((flying as u8)<<1); }
            fn main() {
                let mut flags=5;
                #flight_call;
                assert_eq!(flags,7);
                #travel_call;
            }
        };
        compile_and_run(source)
    }

    #[test]
    fn moving_a_method_keeps_the_legacy_capability() -> Result<(), Box<dyn std::error::Error>> {
        let declaration = "is-enabled: func(name: string) -> bool;";
        let mut old = Resolve::default();
        old.push_str(
            "old.wit",
            &format!(
                "package fixture:api@0.2.0; interface packs {{
                resource manager {{ {declaration} }}
            }}"
            ),
        )?;
        let mut new = Resolve::default();
        new.push_str(
            "new.wit",
            &format!("package fixture:api@0.3.0; interface packs {{ {declaration} }}"),
        )?;
        let method = "fixture:api/packs/[method]manager.is-enabled";
        let function = "fixture:api/packs/is-enabled";
        let mut rules = Rules::default();
        rules.renames.insert(method.into(), function.into());
        let versions = [&old, &new];
        let error = plan(&versions, std::slice::from_ref(&rules)).unwrap_err();
        assert!(error.contains(method) && error.contains("borrowed receiver"));
        rules
            .adapters
            .insert(method.into(), "legacy_enabled".into());
        let routes = plan(&versions, &[rules])?;
        let route = routes
            .iter()
            .find(|r| r.source == method)
            .ok_or("missing route")?;
        let mut bindings = RustBindings::default();
        assert!(
            bindings
                .check_migration(route)
                .unwrap_err()
                .contains("missing adapter legacy_enabled")
        );
        bindings
            .adapters
            .insert("legacy_enabled".into(), syn::parse_quote!(validate));
        assert!(
            bindings
                .check_migration(route)
                .unwrap_err()
                .contains(function)
        );
        bindings
            .operations
            .insert(function.into(), syn::parse_quote!(is_enabled));
        bindings.check_migration(route)?;
        let call = bindings.call(route, &[quote!(&manager), quote!(name)])?;
        compile_and_run(quote! {
            struct Manager { allowed: bool }
            fn is_enabled(name: String) -> bool {
                assert_eq!(name, "active");
                true
            }
            fn validate(manager: &Manager, name: String, lookup: fn(String) -> bool) -> Result<bool, ()> {
                if !manager.allowed { return Err(()); }
                Ok(lookup(name))
            }
            fn main() {
                let mut manager = Manager { allowed: false };
                let name = String::from("denied");
                assert_eq!(#call, Err(()));
                manager.allowed = true;
                let name = String::from("active");
                assert_eq!(#call, Ok(true));
                drop(manager);
            }
        })
    }

    fn compile_and_run(source: TokenStream) -> Result<(), Box<dyn std::error::Error>> {
        let scratch = tempfile::tempdir()?;
        let file = scratch.path().join("calls.rs");
        let binary = scratch
            .path()
            .join(format!("calls{}", std::env::consts::EXE_SUFFIX));
        fs::write(&file, source.to_string())?;
        let output = Command::new(std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
            .arg(&file)
            .arg("-o")
            .arg(&binary)
            .output()?;
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(Command::new(binary).status()?.success());
        Ok(())
    }
}
