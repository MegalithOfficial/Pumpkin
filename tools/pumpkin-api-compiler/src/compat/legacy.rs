//! Compatibility imports are compiled together with the active Wasmtime bindings.
use super::{
    Route, plan,
    services::{canonical, interface, interface_fn},
};
use crate::{
    api::{Execution, Interface, Kind, Parameter, Value},
    versions::Migration,
};
use heck::{ToSnakeCase, ToUpperCamelCase};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use std::collections::BTreeMap;
use wit_parser::{Resolve, Type, TypeOwner};

const HISTORY: &str = include_str!("../../contracts/v0_2/legacy.wit");
const MIGRATION: &str = include_str!("../../contracts/v0_2/legacy.json");

pub(crate) fn generate(current: &Resolve, modules: &[Interface]) -> Result<TokenStream, String> {
    let mut old = Resolve::default();
    let package = old
        .push_str("legacy.wit", HISTORY)
        .map_err(|e| e.to_string())?;
    let migration: Migration = serde_json::from_str(MIGRATION).map_err(|e| e.to_string())?;
    let name = &old.packages[package].name;
    if name.version.as_ref().map(ToString::to_string).as_ref() != Some(&migration.from) {
        return Err("legacy package version does not match migration".into());
    }
    let version = name.version.as_ref().ok_or("missing historical version")?;
    let active = current
        .packages
        .iter()
        .find(|(_, p)| p.name.namespace == name.namespace && p.name.name == name.name)
        .and_then(|(_, p)| p.name.version.as_ref())
        .ok_or("missing current package version")?;
    if (version.major, version.minor) != (active.major, active.minor)
        || version > active
        || version.pre != active.pre
    {
        return Err("incompatible Wasmtime version track requires a separate world adapter".into());
    }
    let routes = plan(&[&old, current], &[migration.rules])?;
    emit(&old, current, modules, &routes)
}

fn binding(resolve: &Resolve, owner: &str) -> Result<String, String> {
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

pub(super) fn emit(
    old: &Resolve,
    current: &Resolve,
    modules: &[Interface],
    routes: &[Route],
) -> Result<TokenStream, String> {
    let mut markers = TokenStream::new();
    let mut groups = BTreeMap::<_, TokenStream>::new();
    for route in routes {
        let Some(receiver) = &route.receiver else {
            return Err(format!("{}: missing resource migration", route.source));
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
        let (provider, getter) = receiver.getter.rsplit_once('/').ok_or("missing provider")?;
        let provider_name = binding(current, provider)?;
        let source_name = binding(current, owner)?;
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
        let code=groups.entry(&receiver.resource).or_insert_with(||{
            markers.extend(quote!{
                struct #handle;
                impl FromResource for #handle {type Internal=Arc<pumpkin_core::server::Server>;}
            });
            quote!{
                let mut instance=manager::<#handle,crate::pumpkin::plugin::#provider_module::#ty>(linker,#provider_name,#getter,#source_name,#resource)?;
            }
        });
        code.extend(method(old, modules, route, &handle, receiver.asynchronous)?);
    }
    let groups = groups.into_values();
    Ok(quote! {
        #markers
        pub(super) fn add_to_linker(linker:&mut Linker<PluginHostState>)->wasmtime::Result<()>{
            #(#groups)*
            Ok(())
        }
    })
}

fn method(
    old: &Resolve,
    modules: &[Interface],
    route: &Route,
    handle: &syn::Ident,
    asynchronous: bool,
) -> Result<TokenStream, String> {
    let (owner, legacy) = route.source.rsplit_once('/').ok_or("missing source")?;
    let (target, name) = route.target.rsplit_once('/').ok_or("missing target")?;
    let module_name = target.rsplit('/').next().unwrap();
    let module = format_ident!("{}", module_name.to_snake_case());
    let method = format_ident!("{}", name.to_snake_case());
    let op = modules
        .iter()
        .find(|m| m.name == module_name)
        .and_then(|m| {
            m.operations
                .iter()
                .find(|op| op.kind == Kind::Function && op.name == name)
        })
        .ok_or_else(|| format!("missing resolved implementation for {}", route.target))?;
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
    let mut convert = TokenStream::new();
    if let Some(adapter) = &route.adapter {
        if !asynchronous {
            return Err(format!(
                "{legacy}: conversion requires an async host method"
            ));
        }
        let f = interface_fn(old, owner, legacy)?;
        let Some(Type::Id(id)) = f.params.last().map(|p| p.ty) else {
            return Err("expected a named legacy argument".into());
        };
        let def = &old.types[canonical(old, id)];
        let TypeOwner::Interface(id) = def.owner else {
            return Err("expected interface type".into());
        };
        let origin = format_ident!(
            "{}",
            old.interfaces[id]
                .name
                .as_ref()
                .ok_or("unnamed owner")?
                .to_snake_case()
        );
        let ty = format_ident!(
            "{}",
            def.name
                .as_ref()
                .ok_or("unnamed type")?
                .to_upper_camel_case()
        );
        *types.last_mut().ok_or("missing parameter")? =
            quote!(crate::pumpkin::plugin::#origin::#ty);
        let arg = args.last().ok_or("missing conversion input")?;
        let adapter = format_ident!("{adapter}");
        convert = quote!(let #arg=accessor.with(|mut host| #adapter(host.get(),#arg))?;);
    }
    let params = quote!((handle,#(#args,)*):(Resource<#handle>,#(#types,)*));
    let map = (op.result != Value::Unit).then(|| quote!(.map(single)));
    let registration = if asynchronous {
        quote! {
            instance.func_wrap_concurrent(#legacy,|accessor,#params|{
                Box::pin(async move {
                    #convert
                    accessor.with(|mut host|validate(host.get(),&handle))?;
                    <HasSelf<PluginHostState> as crate::pumpkin::plugin::#module::HostWithStore<PluginHostState>>::#method(accessor,#(#args,)*).await #map
                })
            })?;
        }
    } else if op.execution == Execution::Sync {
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
