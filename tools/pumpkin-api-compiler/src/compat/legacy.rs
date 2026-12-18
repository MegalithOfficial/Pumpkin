//! Compatibility imports are compiled together with the active Wasmtime bindings.
use super::{
    Route,
    services::{canonical, interface, interface_fn},
    types::{self, Definitions, Layout},
};
use crate::api::{Execution, Interface, Kind, Parameter, Value};
use heck::{ToSnakeCase, ToUpperCamelCase};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use std::collections::BTreeMap;
use wit_parser::{Handle, Resolve, Type, TypeDefKind, TypeOwner};

pub(super) fn binding(resolve: &Resolve, owner: &str) -> Result<String, String> {
    let i = interface(resolve, owner)?;
    let package = i.package.ok_or("missing binding package")?;
    let name = i.name.as_deref().ok_or("anonymous interface")?;
    let id = resolve.packages[package].interfaces[name];
    if !resolve.worlds.iter().any(|(_, w)| {
        w.name == "plugin"
            && w.imports.values().any(
                |item| matches!(item,wit_parser::WorldItem::Interface{id:import,..} if *import==id),
            )
    }) {
        return Err(format!("{owner} is not imported by the current world"));
    }
    Ok(resolve.id_of_name(package, name))
}

pub(crate) fn emit(
    old: &Resolve,
    current: &Resolve,
    namespace: &Resolve,
    modules: &[Interface],
    routes: &[Route],
    bindings: &super::RustBindings,
    definitions: &mut Definitions,
) -> Result<TokenStream, String> {
    let mut markers = TokenStream::new();
    let mut groups = BTreeMap::<_, TokenStream>::new();
    for route in routes {
        bindings.check_migration(route)?;
        let Some(receiver) = &route.receiver else {
            continue;
        };
        let (owner, resource) = receiver
            .resource
            .split_once("/type:")
            .ok_or("missing resource")?;
        let handle = format_ident!(
            "{}{}",
            owner.rsplit('/').next().unwrap().to_upper_camel_case(),
            resource.to_upper_camel_case()
        );
        let source_name = binding(namespace, owner)?;
        let code = groups.entry(&receiver.resource).or_default();
        if code.is_empty() {
            if let Some(path) = &receiver.getter {
                let (provider, getter) = path.rsplit_once('/').ok_or("missing provider")?;
                let provider_name = binding(namespace, provider)?;
                let provider_module =
                    format_ident!("{}", provider.rsplit('/').next().unwrap().to_snake_case());
                let get = interface_fn(old, provider, getter)?;
                let ty = get.kind.resource().ok_or("missing getter receiver")?;
                let ty = format_ident!(
                    "{}",
                    old.types[ty]
                        .name
                        .as_ref()
                        .ok_or("missing type")?
                        .to_upper_camel_case()
                );

                markers.extend(quote! {
                    struct #handle;
                    impl FromResource for #handle {type Internal=Arc<pumpkin_core::server::Server>;}
                });
                code.extend(quote! {
                    let mut instance = manager::<#handle, crate::pumpkin::plugin::#provider_module::#ty>(
                        linker, #provider_name, #getter, #source_name, #resource
                    )?;
                });
            } else {
                let module = format_ident!("{}", owner.rsplit('/').next().unwrap().to_snake_case());
                let ty = format_ident!("{}", resource.to_upper_camel_case());
                markers.extend(quote!(type #handle=crate::pumpkin::plugin::#module::#ty;));
                code.extend(quote!(let mut instance=linker.instance(#source_name)?;));
            }
        }
        code.extend(method(
            old,
            current,
            modules,
            route,
            &handle,
            receiver.asynchronous,
            definitions,
        )?);
    }
    let groups = groups.into_values();
    let mut defs = BTreeMap::new();
    let wrappers =
        super::tracks::wrappers(old, current, Some(namespace), routes, bindings, &mut defs)?;
    if !defs.is_empty() {
        return Err("changed wire types require a separate version track".into());
    }
    Ok(quote! { #markers #(#groups)* #wrappers })
}

fn method(
    old: &Resolve,
    current: &Resolve,
    modules: &[Interface],
    route: &Route,
    handle: &syn::Ident,
    asynchronous: bool,
    definitions: &mut Definitions,
) -> Result<TokenStream, String> {
    let (owner, legacy) = route.source.rsplit_once('/').ok_or("missing source")?;
    if let Some(adapter) = &route.adapter {
        let adapter = syn::parse_str::<syn::Ident>(adapter).map_err(|e| e.to_string())?;
        return typed_method(
            old,
            interface_fn(old, owner, legacy)?,
            handle,
            quote!(super::migrations::#adapter),
            legacy,
            Some((&route.layout, definitions)),
        );
    }
    let (target, name) = route.target.rsplit_once('/').ok_or("missing target")?;
    let module_name = target.rsplit('/').next().unwrap();
    let module = format_ident!("{}", module_name.to_snake_case());
    let method = format_ident!("{}", name.to_snake_case());
    if asynchronous {
        let f = interface_fn(current, target, name)?;
        if !f.kind.is_async() {
            return Err(format!("{legacy}: expected an async service target"));
        }
        let call = quote!(<HasSelf<PluginHostState> as crate::pumpkin::plugin::#module::HostWithStore<PluginHostState>>::#method);
        return typed_method(current, f, handle, call, legacy, None);
    }
    let Some(op) = modules
        .iter()
        .find(|m| m.name == module_name)
        .and_then(|m| {
            m.operations
                .iter()
                .find(|op| op.kind == Kind::Function && op.name == name)
        })
    else {
        return Err(format!(
            "{} requires resolved Rust execution metadata",
            route.target
        ));
    };
    let mut args = Vec::new();
    let mut types = Vec::new();
    let mut inputs = Vec::new();
    for (index, param) in op.params.iter().enumerate() {
        match param {
            Parameter::Context { .. } => inputs.push(quote!(&snapshot.context())),
            Parameter::Guest(_, Value::Resource { .. }) => {
                return Err(format!(
                    "{legacy}: resource arguments require explicit ownership handling"
                ));
            }
            Parameter::Guest(_, ty) => {
                let arg = format_ident!("arg_{index}");
                types.push(ty.rust(&module));
                inputs.push(ty.convert(quote!(#arg)));
                args.push(arg);
            }
        }
    }
    let params = quote!((handle,#(#args,)*):(Resource<#handle>,#(#types,)*));
    let map = (op.result != Value::Unit).then(|| quote!(.map(single)));
    let registration = if op.execution == Execution::Sync {
        quote! {
            instance.func_wrap(#legacy,|mut caller,#params|{
                let state=caller.data_mut();
                validate(state,&handle)?;
                crate::pumpkin::plugin::#module::Host::#method(state,#(#args,)*) #map
            })?;
        }
    } else if op.execution == Execution::Blocking {
        let path = syn::parse_str::<syn::Path>(&op.path).map_err(|e| e.to_string())?;
        let mut call = quote!(#path(#(#inputs,)*));
        if op.host_result {
            call = quote!(#call.map_err(wasmtime::Error::msg)?);
        }
        let ret = op.result.rust(&module);
        let result = op.result.convert(quote!(value));
        let output = if op.result == Value::Unit {
            quote!(())
        } else {
            quote!((result,))
        };
        quote! {
            instance.func_wrap_async(#legacy,|caller,#params|{
                let work=service_snapshot(caller.data(),&handle);
                Box::new(async move {
                    let (snapshot,plugin)=work?;
                    run_service(plugin,move ||{
                        let value=#call;
                        let result:#ret=#result;
                        Ok(#output)
                    }).await?
                })
            })?;
        }
    } else {
        return Err(format!(
            "{legacy}: synchronous guests cannot call an async implementation"
        ));
    };
    Ok(registration)
}
pub(super) fn wire_type(resolve: &Resolve, ty: Type) -> Result<TokenStream, String> {
    let Type::Id(id) = ty else {
        let rust = match ty {
            Type::String => "String",
            Type::Bool => "bool",
            Type::Char => "char",
            Type::U8 => "u8",
            Type::U16 => "u16",
            Type::U32 => "u32",
            Type::U64 => "u64",
            Type::S8 => "i8",
            Type::S16 => "i16",
            Type::S32 => "i32",
            Type::S64 => "i64",
            Type::F32 => "f32",
            Type::F64 => "f64",
            _ => return Err(format!("unsupported historical type {ty:?}")),
        };
        let ident = format_ident!("{rust}");
        return Ok(quote!(#ident));
    };
    let def = &resolve.types[canonical(resolve, id)];
    if let (TypeOwner::Interface(owner), Some(name)) = (def.owner, &def.name) {
        let module = format_ident!(
            "{}",
            resolve.interfaces[owner]
                .name
                .as_ref()
                .ok_or("anonymous interface")?
                .to_snake_case()
        );
        let name = format_ident!("{}", name.to_upper_camel_case());
        return Ok(quote!(crate::pumpkin::plugin::#module::#name));
    }
    match &def.kind {
        TypeDefKind::Option(inner) => {
            let inner = wire_type(resolve, *inner)?;
            Ok(quote!(Option<#inner>))
        }
        TypeDefKind::List(inner) => {
            let inner = wire_type(resolve, *inner)?;
            Ok(quote!(Vec<#inner>))
        }
        TypeDefKind::Handle(Handle::Own(t) | Handle::Borrow(t)) => {
            let ty = wire_type(resolve, Type::Id(*t))?;
            Ok(quote!(wasmtime::component::Resource<#ty>))
        }
        TypeDefKind::Result(result) => {
            let ok = result_type(resolve, result.ok)?;
            let err = result_type(resolve, result.err)?;
            Ok(quote!(Result<#ok,#err>))
        }
        _ => Err("unsupported anonymous historical type".into()),
    }
}

pub(super) fn result_type(resolve: &Resolve, ty: Option<Type>) -> Result<TokenStream, String> {
    ty.map(|t| wire_type(resolve, t))
        .unwrap_or_else(|| Ok(quote!(())))
}

// A rejected receiver still transfers all owned guest inputs. Never delete
// borrowed handles, and fail closed for containers with no cleanup strategy.
pub(super) fn discard(
    resolve: &Resolve,
    ty: Type,
    value: TokenStream,
    layout: Option<&Layout>,
) -> Result<TokenStream, String> {
    let Type::Id(id) = ty else {
        return Ok(TokenStream::new());
    };
    match &resolve.types[canonical(resolve, id)].kind {
        TypeDefKind::Handle(Handle::Own(_)) => Ok(quote!(state.discard(#value);)),
        TypeDefKind::Record(record) => {
            let mut code = TokenStream::new();
            for field in &record.fields {
                let name = format_ident!("{}", field.name.to_snake_case());
                code.extend(discard(resolve, field.ty, quote!(#value.#name), layout)?);
            }
            Ok(code)
        }
        TypeDefKind::Variant(variant) => {
            let mut cases = Vec::new();
            for case in &variant.cases {
                let Some(payload) = case.ty else { continue };
                let code = discard(resolve, payload, quote!(item), layout)?;
                if !code.is_empty() {
                    cases.push((format_ident!("{}", case.name.to_upper_camel_case()), code));
                }
            }
            if cases.is_empty() {
                return Ok(TokenStream::new());
            }
            let path = if let Some(layout) = layout {
                types::wire(resolve, ty, layout, &mut Definitions::new())?
            } else {
                wire_type(resolve, ty)?
            };
            if let [(name, code)] = cases.as_slice()
                && variant.cases.len() > 1
            {
                return Ok(quote!(if let #path::#name(item) = #value { #code }));
            }
            let fallback = (cases.len() < variant.cases.len()).then(|| quote!(_ => {}));
            let arms = cases
                .iter()
                .map(|(name, code)| quote!(#path::#name(item) => {#code},));
            Ok(quote!(match #value {#(#arms)* #fallback}))
        }
        TypeDefKind::Option(t) | TypeDefKind::List(t) => {
            let code = discard(resolve, *t, quote!(item), layout)?;
            if code.is_empty() {
                return Ok(code);
            }
            if matches!(
                resolve.types[canonical(resolve, id)].kind,
                TypeDefKind::Option(_)
            ) {
                Ok(quote!(if let Some(item)=#value{#code}))
            } else {
                Ok(quote!(for item in #value{#code}))
            }
        }
        _ if wit_bindgen_core::Types::default()
            .type_info(resolve, &ty)
            .has_own_handle =>
        {
            Err("unsupported ownership in legacy argument".into())
        }
        _ => Ok(TokenStream::new()),
    }
}

fn typed_method(
    resolve: &Resolve,
    f: &wit_parser::Function,
    handle: &syn::Ident,
    target: TokenStream,
    legacy: &str,
    mut custom: Option<(&Layout, &mut Definitions)>,
) -> Result<TokenStream, String> {
    let mut args = Vec::new();
    let mut types = Vec::new();
    let mut cleanup = TokenStream::new();
    for (index, param) in f
        .params
        .iter()
        .skip(usize::from(custom.is_some()))
        .enumerate()
    {
        let arg = format_ident!("arg_{index}");
        let ty = if let Some((layout, defs)) = &mut custom {
            types::wire(resolve, param.ty, layout, defs)?
        } else {
            wire_type(resolve, param.ty)?
        };
        types.push(ty);
        cleanup.extend(discard(
            resolve,
            param.ty,
            quote!(#arg),
            custom.as_ref().map(|(layout, _)| *layout),
        )?);
        args.push(arg);
    }
    let check = if f.kind.is_async() {
        quote!(accessor.with(|mut host| validate(host.get(), &handle)))
    } else {
        quote!(validate(state, &handle))
    };
    let check = if cleanup.is_empty() {
        quote!(#check?;)
    } else {
        let discard = if f.kind.is_async() {
            quote!(accessor.with(|mut host|{let state=host.get(); #cleanup});)
        } else {
            cleanup
        };
        quote!(if let Err(error)=#check { #discard return Err(error); })
    };
    let ret = result_type(resolve, f.result)?;
    let params = quote!((handle,#(#args,)*):(Resource<#handle>,#(#types,)*));
    let map = f.result.is_some().then(|| quote!(.map(single)));
    Ok(if f.kind.is_async() {
        quote! {
            instance.func_wrap_concurrent(#legacy,|accessor,#params|{
                Box::pin(async move {
                    #check
                    let result:wasmtime::Result<#ret>=#target(accessor,#(#args,)*).await;
                    result #map
                })
            })?;
        }
    } else {
        quote! {
            instance.func_wrap(#legacy,|mut caller,#params|{
                let state=caller.data_mut();
                #check
                let result:wasmtime::Result<#ret>=#target(state,#(#args,)*);
                result #map
            })?;
        }
    })
}
