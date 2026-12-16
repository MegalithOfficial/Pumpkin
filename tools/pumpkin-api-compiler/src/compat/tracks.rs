//! Reuse current Wasmtime host traits under frozen import names. Only changed
//! operations need their own typed registration.
use super::{
    Argument, Route, RustBindings, legacy::wire_type, schema::schema, services::interface_fn,
};
use heck::ToSnakeCase;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use wit_parser::{Resolve, WorldItem};

pub(crate) fn imports(
    old: &Resolve,
    current: &Resolve,
    routes: &[Route],
    bindings: &RustBindings,
) -> Result<TokenStream, String> {
    let before = schema(old)?;
    let after = schema(current)?;
    for (path, signature) in &after.operations {
        if signature.callback
            && before
                .operations
                .get(path)
                .is_none_or(|f| f.change(signature).is_some())
        {
            return Err(format!(
                "{path}: incompatible guest export requires a callback adapter"
            ));
        }
    }
    let world = old
        .worlds
        .iter()
        .find(|(_, w)| w.name == "plugin")
        .ok_or("missing historical plugin world")?
        .1;
    let mut code = TokenStream::new();
    for (key, item) in &world.imports {
        if matches!(item, WorldItem::Function(_)) {
            return Err(format!(
                "{}: root host imports require a world adapter",
                old.name_world_key(key)
            ));
        }
        let WorldItem::Interface { id, .. } = item else {
            continue;
        };
        let name = old.name_world_key(key);
        let Some(owner) = name.strip_prefix("pumpkin:plugin/") else {
            continue;
        };
        let module = format_ident!(
            "{}",
            owner
                .split('@')
                .next()
                .ok_or("missing interface name")?
                .to_snake_case()
        );
        let iface = &old.interfaces[*id];
        if iface.functions.is_empty()
            && !iface
                .types
                .values()
                .any(|id| matches!(old.types[*id].kind, wit_parser::TypeDefKind::Resource))
        {
            continue;
        }
        code.extend(quote!{
            crate::pumpkin::plugin::#module::add_to_linker_instance::<_,wasmtime::component::HasSelf<_>>(
                &mut linker.instance(#name)?, |state| state
            )?;
        });
    }
    code.extend(wrappers(old, current, None, routes, bindings)?);
    Ok(code)
}

pub(super) fn wrappers(
    old: &Resolve,
    current: &Resolve,
    patch: Option<&Resolve>,
    routes: &[Route],
    bindings: &RustBindings,
) -> Result<TokenStream, String> {
    let mut code = TokenStream::new();
    for route in routes {
        if route.receiver.is_some() {
            continue;
        }
        if route.source == route.target
            && route.adapter.is_none()
            && route.args.iter().all(|a| matches!(a, Argument::Input(_)))
        {
            continue;
        }
        if route.callback || route.adapter.is_some() {
            return Err(format!(
                "{}: unsupported cross-version callback or custom binding",
                route.source
            ));
        }
        let (owner, name) = route.source.rsplit_once('/').ok_or("missing source")?;
        let (target, method) = route.target.rsplit_once('/').ok_or("missing target")?;
        let f = interface_fn(old, owner, name)?;
        if patch.is_some_and(|world| interface_fn(world, owner, name).is_ok()) {
            return Err(format!(
                "{}: legacy import conflicts with active track",
                route.source
            ));
        }
        let instance = super::legacy::binding(patch.unwrap_or(old), owner)?;
        let module = format_ident!(
            "{}",
            target
                .rsplit('/')
                .next()
                .ok_or("missing target module")?
                .to_snake_case()
        );
        let target_fn = interface_fn(current, target, method)?;
        let method = if matches!(target_fn.kind, wit_parser::FunctionKind::Constructor(_)) {
            format_ident!("new")
        } else {
            format_ident!("{}", target_fn.item_name().to_snake_case())
        };
        let params = (0..f.params.len())
            .map(|i| format_ident!("arg_{i}"))
            .collect::<Vec<_>>();
        let types = f
            .params
            .iter()
            .map(|p| wire_type(old, p.ty))
            .collect::<Result<Vec<_>, _>>()?;
        let inputs = params.iter().map(|p| quote!(#p)).collect::<Vec<_>>();
        let args = bindings.arguments(route, &inputs)?;
        let map = f.result.is_some().then(|| quote!(.map(|value|(value,))));
        let resource = f
            .kind
            .resource()
            .map(|id| old.types[id].name.as_deref().ok_or("missing resource name"))
            .transpose()?;
        let suffix = if f.kind.is_async() { "WithStore" } else { "" };
        let host = format_ident!(
            "Host{}{}",
            heck::ToUpperCamelCase::to_upper_camel_case(resource.unwrap_or_default()),
            suffix
        );
        let host = quote!(crate::pumpkin::plugin::#module::#host);
        let tuple = quote!((#(#params,)*):(#(#types,)*));
        let registration = if f.kind.is_async() {
            quote!(func_wrap_concurrent(#name,|accessor,#tuple|Box::pin(async move {
                <wasmtime::component::HasSelf<PluginHostState> as #host<PluginHostState>>::#method(accessor,#(#args,)*).await #map
            })))
        } else {
            quote!(func_wrap(#name,|mut caller,#tuple|#host::#method(caller.data_mut(),#(#args,)*) #map))
        };
        if interface_fn(current, owner, name).is_ok() {
            code.extend(quote! {
                linker.allow_shadowing(true).instance(#instance)?.#registration?;
                linker.allow_shadowing(false);
            });
        } else {
            code.extend(quote!(linker.instance(#instance)?.#registration?;));
        }
    }
    Ok(code)
}
