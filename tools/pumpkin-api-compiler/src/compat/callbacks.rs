//! A callback may stop receiving an owned ambient service. All other guest
//! arguments and the result must keep their exact historical ABI.
use super::{Rules, schema::Signature, services::canonical};
use heck::ToSnakeCase;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use std::collections::BTreeMap;
use wit_parser::{Handle, Resolve, Type, TypeDefKind, TypeOwner, WorldItem};

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Context {
    index: usize,
    marker: String,
}

fn export<'a>(resolve: &'a Resolve, path: &str) -> Result<&'a wit_parser::Function, String> {
    let (world, name) = path
        .split_once("/export/")
        .ok_or("expected a world export")?;
    let (pkg, world) = world.split_once("/world:").ok_or("expected a world")?;
    let id = resolve
        .packages
        .iter()
        .find_map(|(_, p)| {
            (format!("{}:{}", p.name.namespace, p.name.name) == pkg)
                .then(|| p.worlds.get(world))
                .flatten()
        })
        .ok_or("unknown callback world")?;
    match resolve.worlds[*id]
        .exports
        .get(&wit_parser::WorldKey::Name(name.into()))
    {
        Some(WorldItem::Function(f)) => Ok(f),
        _ => Err(format!("{path}: expected a callback function")),
    }
}

pub(super) fn validate(
    resolve: &Resolve,
    path: &str,
    param: &str,
    old: &Signature,
    new: &Signature,
    rules: &Rules,
) -> Result<Context, String> {
    let f = export(resolve, path)?;
    let index = f
        .params
        .iter()
        .position(|p| p.name == param)
        .ok_or("unknown callback parameter")?;
    if !old.callback
        || !old.same_kind(new)
        || old.result != new.result
        || old.params.len() != new.params.len() + 1
        || old.params[..index] != new.params[..index]
        || old.params[index + 1..] != new.params[index..]
    {
        return Err("only the declared context parameter may change".into());
    }
    let Type::Id(id) = f.params[index].ty else {
        return Err("expected an owned context resource".into());
    };
    let TypeDefKind::Handle(Handle::Own(resource)) = resolve.types[canonical(resolve, id)].kind
    else {
        return Err("expected an owned context resource".into());
    };
    let def = &resolve.types[canonical(resolve, resource)];
    let TypeOwner::Interface(owner) = def.owner else {
        return Err("unbound context resource".into());
    };
    let interface = &resolve.interfaces[owner];
    let pkg = &resolve.packages[interface.package.ok_or("unbound context interface")?].name;
    let key = format!(
        "{}:{}/{}/type:{}",
        pkg.namespace,
        pkg.name,
        interface
            .name
            .as_deref()
            .ok_or("unnamed context interface")?,
        def.name.as_deref().ok_or("unnamed context resource")?
    );
    let marker = rules
        .services
        .get(&key)
        .and_then(|s| s.legacy_marker.clone())
        .ok_or_else(|| format!("{key} requires a historical service marker"))?;
    Ok(Context { index, marker })
}

pub(crate) fn bindings(
    current: &Resolve,
    plans: &BTreeMap<String, Context>,
    tracks: &[&str],
) -> Result<TokenStream, String> {
    let mut fields = TokenStream::new();
    let mut load = TokenStream::new();
    for (path, context) in plans {
        let f = export(current, path)?;
        let name = &f.name;
        let field = format_ident!("{}", name.to_snake_case());
        let params = f
            .params
            .iter()
            .map(|p| super::legacy::wire_type(current, p.ty))
            .collect::<Result<Vec<_>, _>>()?;
        let marker = syn::parse_str::<syn::Path>(&context.marker).map_err(|e| e.to_string())?;
        let mut old = params.clone();
        old.insert(
            context.index,
            quote!(wasmtime::component::Resource<#marker>),
        );
        let result = f
            .result
            .map(|ty| super::legacy::wire_type(current, ty))
            .transpose()?
            .map(|ty| quote!(#ty,));
        fields.extend(quote!(pub(super) #field: Callback<(#(#params,)*),(#(#old,)*),(#result)>,));
        let borrowed = f.params.iter().map(|param|matches!(param.ty,Type::Id(id) if matches!(current.types[canonical(current,id)].kind,TypeDefKind::Handle(Handle::Borrow(_))))).collect::<Vec<_>>();
        let mut old_borrowed = borrowed.clone();
        old_borrowed.insert(context.index, false);
        let asynchronous = f.kind.is_async();
        load.extend(quote!(#field: {
            let func=instance.get_func(&mut *store,#name).ok_or_else(||wasmtime::Error::msg(concat!("Missing callback ",#name)))?;
            let expected: &[bool]=if legacy { &[#(#old_borrowed),*] } else { &[#(#borrowed),*] };
            tracks::validate_callback(#name,&func.ty(&*store),#asynchronous,expected)?;
            if legacy {Callback::Legacy(func.typed(&*store)?)} else {Callback::Current(func.typed(&*store)?)}
        },));
    }
    if fields.is_empty() {
        return Ok(TokenStream::new());
    }
    Ok(quote! {
        #[allow(dead_code, reason = "All declared guest exports are checked at load time, including inactive hooks")]
        #[allow(clippy::type_complexity, reason = "Typed callback signatures follow the two WIT contracts")]
        pub struct Callbacks {
            pub(super) legacy: bool,
            #fields
        }
        impl Callbacks {
            pub(super) fn load(store:&mut wasmtime::Store<PluginHostState>, instance:&wasmtime::component::Instance,track:&str)->wasmtime::Result<Self>{
                let legacy=matches!(track,#(#tracks)|*);
                Ok(Self{legacy,#load})
            }
        }
    })
}
