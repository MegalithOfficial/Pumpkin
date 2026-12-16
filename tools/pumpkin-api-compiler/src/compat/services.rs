//! Lower an explicit receiver migration into the ordinary adjacent route plan.
use super::{
    Rules,
    schema::{self, Schema, Signature},
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use wit_parser::{FunctionKind, Handle, Resolve, Type, TypeDefKind as Kind};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Service {
    pub to: String,
    pub getter: String,
    #[serde(default)]
    pub suspend: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct Receiver {
    pub resource: String,
    pub getter: String,
    pub asynchronous: bool,
}

#[derive(Default)]
pub(super) struct Services {
    pub getters: BTreeSet<String>,
    pub methods: BTreeMap<String, Method>,
}

pub(super) struct Method {
    pub target: String,
    pub receiver: Receiver,
    signature: Signature,
    suspend: bool,
}

impl Method {
    pub fn check(&self, path: &str, current: &Signature, rules: &Rules) -> Result<(), String> {
        let old = &self.signature;
        if !old.method_to_function(current) || rules.semantics.contains_key(path) {
            return Err(format!(
                "{path}: expected a host method and an ambient function"
            ));
        }
        if old.kind.is_async() != current.kind.is_async() && (old.kind.is_async() || !self.suspend)
        {
            return Err(format!(
                "{path}: execution change requires explicit suspension policy"
            ));
        }
        let mut params = &old.params[1..];
        let mut target = current.params.as_slice();
        if let Some(adapter) = rules.adapters.get(path) {
            let (Some((last, rest)), Some((replacement, remaining))) =
                (params.split_last(), target.split_last())
            else {
                return Err(format!("{path}: missing conversion argument"));
            };
            if syn::parse_str::<syn::Ident>(adapter).is_err()
                || last.0 != replacement.0
                || last.1 == replacement.1
            {
                return Err(format!("{path}: invalid conversion for final parameter"));
            }
            params = rest;
            target = remaining;
        }
        if params != target || old.result != current.result {
            return Err(format!(
                "{path}: incompatible parameter or return type, requires a custom adapter"
            ));
        }
        Ok(())
    }
}

pub(super) fn canonical(resolve: &Resolve, mut id: wit_parser::TypeId) -> wit_parser::TypeId {
    while let Kind::Type(Type::Id(inner)) = resolve.types[id].kind {
        id = inner;
    }
    id
}

pub(super) fn expand(old: &Resolve, new: &Schema, rules: &Rules) -> Result<Services, String> {
    let mut result = Services::default();
    if rules.services.is_empty() {
        return Ok(result);
    }
    let mut moves = BTreeMap::new();
    let mut methods = Vec::new();
    for (source, service) in &rules.services {
        let (owner, name) = source
            .split_once("/type:")
            .ok_or_else(|| format!("invalid resource {source}"))?;
        let interface = interface(old, owner)?;
        let resource = *interface
            .types
            .get(name)
            .ok_or_else(|| format!("unknown resource {source}"))?;
        if !matches!(old.types[resource].kind, Kind::Resource)
            || new.declarations.contains_key(source)
        {
            return Err(format!("{source}: expected a removed resource"));
        }
        let (provider, getter) = service.getter.rsplit_once('/').ok_or("invalid getter")?;
        let get = interface_fn(old, provider, getter)?;
        let owned = matches!(get.result,Some(Type::Id(id)) if matches!(old.types[id].kind,Kind::Handle(Handle::Own(r)) if canonical(old,r)==resource));
        if !matches!(get.kind, FunctionKind::Method(_))
            || get.params.len() != 1
            || !owned
            || !result.getters.insert(service.getter.clone())
            || new.operations.contains_key(&service.getter)
            || rules.renames.contains_key(&service.getter)
            || rules.adapters.contains_key(&service.getter)
            || rules.semantics.contains_key(&service.getter)
        {
            return Err(format!(
                "{}: expected a unique removed getter returning own<{name}>",
                service.getter
            ));
        }
        // Only local value declarations can move with their interface.
        // Imported aliases keep the identity of their original definition.
        for (ty, id) in &interface.types {
            if matches!(old.types[*id].kind, Kind::Resource) {
                continue;
            }
            let key = format!("{owner}/type:{ty}");
            if !new.declarations.contains_key(&key)
                && new
                    .declarations
                    .contains_key(&format!("{}/type:{ty}", service.to))
                && let Some(previous) = moves.insert(key.clone(), service.to.clone())
                && previous != service.to
            {
                return Err(format!("ambiguous type move for {key}"));
            }
        }
        let before = methods.len();
        for (method, f) in &interface.functions {
            if f.kind.resource() != Some(resource) {
                continue;
            }
            if !matches!(
                f.kind,
                FunctionKind::Method(_) | FunctionKind::AsyncMethod(_)
            ) {
                return Err(format!(
                    "{source}: unsupported static method or constructor"
                ));
            }
            methods.push((
                format!("{owner}/{method}"),
                service,
                format!("{}/{}", service.to, f.item_name()),
                Receiver {
                    resource: source.clone(),
                    getter: service.getter.clone(),
                    asynchronous: f.kind.is_async(),
                },
            ));
        }
        if before == methods.len() {
            return Err(format!("{source}: no methods to migrate"));
        }
    }
    let mut relocated = schema::relocated(old, &moves)?;
    for (path, service, target, receiver) in methods {
        if rules.adapters.contains_key(&path) {
            let (owner, name) = path.rsplit_once('/').ok_or("missing method")?;
            let f = interface_fn(old, owner, name)?;
            let Some(Type::Id(id)) = f.params.last().map(|p| p.ty) else {
                return Err("missing converter input".into());
            };
            let def = &old.types[canonical(old, id)];
            let wit_parser::TypeOwner::Interface(id) = def.owner else {
                return Err("missing converter owner".into());
            };
            let key = format!(
                "{}/{}/type:{}",
                owner.split_once('/').ok_or("missing package")?.0,
                old.interfaces[id]
                    .name
                    .as_deref()
                    .ok_or("anonymous interface")?,
                def.name.as_deref().ok_or("anonymous record")?
            );
            if !matches!(def.kind, Kind::Record(_))
                || new.declarations.get(&key) != relocated.declarations.get(&key)
            {
                return Err(format!("{path}: legacy converter input {key} changed"));
            }
        }
        let signature = relocated.operations.remove(&path).ok_or("unknown method")?;
        result.methods.insert(
            path,
            Method {
                target,
                receiver,
                signature,
                suspend: service.suspend,
            },
        );
    }
    Ok(result)
}

pub(super) fn interface<'a>(
    resolve: &'a Resolve,
    path: &str,
) -> Result<&'a wit_parser::Interface, String> {
    let (pkg, name) = path.split_once('/').ok_or("invalid interface path")?;
    resolve
        .packages
        .iter()
        .find_map(|(_, p)| {
            (format!("{}:{}", p.name.namespace, p.name.name) == pkg)
                .then(|| p.interfaces.get(name))
                .flatten()
        })
        .map(|id| &resolve.interfaces[*id])
        .ok_or_else(|| format!("unknown interface {path}"))
}
pub(super) fn interface_fn<'a>(
    resolve: &'a Resolve,
    owner: &str,
    name: &str,
) -> Result<&'a wit_parser::Function, String> {
    interface(resolve, owner)?
        .functions
        .get(name)
        .ok_or_else(|| format!("missing operation {owner}/{name}"))
}

#[cfg(test)]
#[test]
fn released_services_match_the_development_package() -> Result<(), Box<dyn std::error::Error>> {
    let mut old = Resolve::default();
    old.push_str(
        "legacy.wit",
        include_str!("../../contracts/v0_2/legacy.wit"),
    )?;
    let mut new = Resolve::default();
    new.push_dir(crate::CURRENT.wit_dir())?;
    let migration: crate::versions::Migration =
        serde_json::from_str(include_str!("../../contracts/v0_2/legacy.json"))?;
    let routes = super::plan(&[&old, &new], &[migration.rules])?;
    assert!(routes.iter().all(|r| r.receiver.is_some()));
    Ok(())
}
