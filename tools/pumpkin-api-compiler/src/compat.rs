//! Compare resolved guest contracts and compose explicit migrations at build time.
//! No WIT parser IDs or version-specific Rust paths escape into a migration plan.
mod emit;
pub(crate) mod legacy;
mod schema;
pub(crate) mod services;
pub use emit::{RustBindings, assignments};
use schema::{Schema, schema};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use services::{Receiver, Service};
use std::collections::{BTreeMap, BTreeSet};
use wit_parser::Resolve;

#[derive(Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Rules {
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub services: BTreeMap<String, Service>,
    pub renames: BTreeMap<String, String>,
    pub defaults: BTreeMap<String, Value>,
    pub adapters: BTreeMap<String, String>,
    pub semantics: BTreeMap<String, String>,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Argument {
    Input(usize),
    Default(Value),
    /// Pass the new function to the adapter after all legacy arguments,
    /// including the borrowed receiver used to validate the capability.
    Target,
}

#[derive(Debug, Serialize)]
pub struct Route {
    pub source: String,
    pub target: String,
    pub args: Vec<Argument>,
    pub adapter: Option<String>,
    pub callback: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver: Option<Receiver>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    enum_params: BTreeMap<usize, String>,
}

/// Return the changed declarations and all operations affected indirectly.
pub fn compare(old: &Resolve, new: &Resolve) -> Result<String, String> {
    let old = schema(old)?;
    let new = schema(new)?;
    let mut changes = BTreeMap::new();
    for (path, ty) in &old.declarations {
        match new.declarations.get(path) {
            None => {
                changes.insert(path, ("incompatible", "declaration removed"));
            }
            Some(new) if ty != new => {
                changes.insert(
                    path,
                    (
                        "requires_adapter",
                        "type layout, dependency or world binding changed",
                    ),
                );
            }
            _ => {}
        }
    }
    for path in new.declarations.keys() {
        if !old.declarations.contains_key(path) {
            changes.insert(
                path,
                ("compatible", "new declaration confined to newer contract"),
            );
        }
    }
    for (path, signature) in &old.operations {
        if let Some(next) = new.operations.get(path) {
            if let Some(reason) = signature.change(next) {
                changes.insert(path, ("requires_adapter", reason));
            }
        } else {
            changes.insert(path, ("requires_adapter", "operation removed or renamed"));
        }
    }
    for (path, signature) in &new.operations {
        if !old.operations.contains_key(path) {
            let reason = if signature.callback {
                "new callback must only be requested from newer guests"
            } else {
                "added host operation"
            };
            changes.insert(path, ("compatible", reason));
        }
    }
    serde_json::to_string_pretty(&changes).map_err(|e| e.to_string())
}

/// Assign only fields visible and writable in both schemas. The host must
/// update the existing value, retaining all fields the guest cannot see.
pub fn merge_fields(
    old: &Resolve,
    new: &Resolve,
    path: &str,
    old_writable: &[&str],
    current_writable: &[&str],
    handler_writable: bool,
) -> Result<Vec<String>, String> {
    let old = schema(old)?;
    let new = schema(new)?;
    let previous = old
        .records
        .get(path)
        .ok_or_else(|| format!("missing old record {path}"))?;
    let current = new
        .records
        .get(path)
        .ok_or_else(|| format!("missing current record {path}"))?;
    let mut fields = Vec::new();
    for field in previous {
        if !current.contains(field) {
            return Err(format!("{path}.{} needs a field adapter", field.0));
        }
        if handler_writable
            && old_writable.contains(&field.0.as_str())
            && current_writable.contains(&field.0.as_str())
        {
            fields.push(field.0.clone());
        }
    }
    Ok(fields)
}

fn valid_default(schema: &Schema, ty: &str, value: &Value) -> bool {
    match ty {
        "Bool" => value.is_boolean(),
        "String" => value.is_string(),
        "U8" => value.as_u64().is_some_and(|n| u8::try_from(n).is_ok()),
        "U16" => value.as_u64().is_some_and(|n| u16::try_from(n).is_ok()),
        "U32" => value.as_u64().is_some_and(|n| u32::try_from(n).is_ok()),
        "U64" => value.is_u64(),
        "S8" => value.as_i64().is_some_and(|n| i8::try_from(n).is_ok()),
        "S16" => value.as_i64().is_some_and(|n| i16::try_from(n).is_ok()),
        "S32" => value.as_i64().is_some_and(|n| i32::try_from(n).is_ok()),
        "S64" => value.is_i64(),
        _ => schema
            .enums
            .get(ty)
            .is_some_and(|cases| cases.iter().any(|case| value == case)),
    }
}

/// Compose a route from the oldest guest straight to the current host. Only
/// identity, explicit rename and approved trailing defaults compose implicitly.
/// Direct adapters must be bound to an implementation by the consuming emitter.
pub fn plan(versions: &[&Resolve], rules: &[Rules]) -> Result<Vec<Route>, String> {
    if versions.len() < 2 || rules.len() != versions.len() - 1 {
        return Err("expected one rule set per adjacent pair of contracts".into());
    }
    let mut old = schema(versions[0])?;
    let mut routes: BTreeMap<_, _> = old
        .operations
        .iter()
        .map(|(path, sig)| {
            (
                path.clone(),
                Route {
                    source: path.clone(),
                    target: path.clone(),
                    args: (0..sig.params.len()).map(Argument::Input).collect(),
                    adapter: None,
                    callback: sig.callback,
                    receiver: None,
                    enum_params: BTreeMap::new(),
                },
            )
        })
        .collect();
    for (index, (version, rules)) in versions[1..].iter().zip(rules).enumerate() {
        let new = schema(version)?;
        // A matching function name in an interface no longer linked into the
        // guest world cannot serve the old import.
        for (path, binding) in &old.declarations {
            if (binding == "package" || path.contains("/world:") && !path.contains("/type:"))
                && new.declarations.get(path) != Some(binding)
            {
                return Err(format!(
                    "{path} requires an explicit world or package adapter"
                ));
            }
        }
        let services = services::expand(versions[index], &new, rules)?;
        let mut next = BTreeMap::new();
        let mut targets = BTreeSet::new();
        let mut defaults = BTreeSet::new();
        for key in rules
            .renames
            .keys()
            .chain(rules.adapters.keys())
            .chain(rules.semantics.keys())
        {
            if !old.operations.contains_key(key) {
                return Err(format!("unknown migration source {key}"));
            }
        }
        for (path, sig) in &old.operations {
            if services.getters.contains(path) {
                if let Some(route) = routes.remove(path)
                    && (route.source != *path || route.adapter.is_some() || route.args.len() != 1)
                {
                    return Err(format!("{path}: cannot compose a changed getter"));
                }
                continue;
            }
            let service = services.methods.get(path);
            let target = rules
                .renames
                .get(path)
                .or_else(|| service.map(|m| &m.target))
                .unwrap_or(path);
            if !targets.insert(target) {
                return Err(format!("ambiguous migration to {target}"));
            }
            let mut route = routes.remove(path);
            if let Some(method) = service {
                let current = new
                    .operations
                    .get(target)
                    .ok_or_else(|| format!("missing service target {target}"))?;
                method.check(path, current, rules)?;
                if let Some(route) = &mut route {
                    if route.receiver.is_some()
                        || route.adapter.is_some()
                        || route.source != *path
                        || route.args.len() != sig.params.len()
                    {
                        return Err(format!(
                            "{path}: cannot compose a change to resource identity"
                        ));
                    }
                    route.args.remove(0);
                    route.receiver = Some(method.receiver.clone());
                    route.adapter = rules.adapters.get(path).cloned();
                }
            } else if let Some(adapter) = rules.adapters.get(path) {
                if route.as_ref().is_some_and(|r| r.receiver.is_some())
                    || index + 1 != versions.len() - 1
                    || syn::parse_str::<syn::Ident>(adapter).is_err()
                {
                    return Err(format!(
                        "{path} requires a direct adapter to the current host"
                    ));
                }
                if rules.renames.contains_key(path) {
                    let current = new
                        .operations
                        .get(target)
                        .ok_or_else(|| format!("{path}: missing adapter target {target}"))?;
                    if !sig.method_to_function(current) {
                        return Err(format!(
                            "{path} -> {target}: only a host method can be redirected to a standalone function"
                        ));
                    }
                    if let Some(route) = &mut route {
                        route.args.push(Argument::Target);
                    }
                }
                if let Some(route) = &mut route {
                    route.adapter = Some(adapter.clone());
                }
            } else {
                if let Some(reason) = rules.semantics.get(path) {
                    return Err(format!("{path} requires an adapter: {reason}"));
                }
                let current = new
                    .operations
                    .get(target)
                    .ok_or_else(|| format!("{path} was removed without an adapter"))?;
                if let Some(reason) = sig.change(current) {
                    if sig.method_to_function(current) {
                        return Err(format!(
                            "{path} -> {target} requires an adapter to validate the borrowed receiver"
                        ));
                    }
                    if route.as_ref().is_some_and(|r| r.receiver.is_some())
                        || sig.callback
                        || !current.params.starts_with(&sig.params)
                        || sig.result != current.result
                        || !sig.same_kind(current)
                    {
                        return Err(format!("{path} requires an adapter: {reason}"));
                    }
                    for (name, ty) in &current.params[sig.params.len()..] {
                        let key = format!("{path}/{name}");
                        let value = rules
                            .defaults
                            .get(&key)
                            .filter(|value| valid_default(&new, ty, value))
                            .ok_or_else(|| format!("{key} needs a valid explicit default"))?;
                        defaults.insert(key);
                        if let Some(route) = &mut route {
                            if new.enums.contains_key(ty) {
                                route.enum_params.insert(route.args.len(), name.clone());
                            }
                            route.args.push(Argument::Default(value.clone()));
                        }
                    }
                }
            }
            if let Some(mut route) = route {
                route.target = target.clone();
                next.insert(target.clone(), route);
            }
        }
        if let Some(unused) = rules.defaults.keys().find(|key| !defaults.contains(*key)) {
            return Err(format!("unused migration default {unused}"));
        }
        routes = next;
        old = new;
    }
    Ok(routes.into_values().collect())
}

#[cfg(test)]
mod tests;
