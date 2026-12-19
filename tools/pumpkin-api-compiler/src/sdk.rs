//! Reuse wit-bindgen's world aliases so the SDK and the guest share resource types.
use heck::{ToSnakeCase, ToUpperCamelCase};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use wit_parser::{FunctionKind, Handle, Resolve, Type, TypeDefKind, WorldItem};

pub(crate) fn generate(package: &Resolve) -> Result<TokenStream, String> {
    let world = package
        .worlds
        .iter()
        .find_map(|(_, w)| (w.name == "plugin").then_some(w))
        .ok_or("missing plugin world")?;
    let mut imports = TokenStream::new();
    for item in world.imports.values() {
        let WorldItem::Interface { id, .. } = item else {
            continue;
        };
        let interface = &package.interfaces[*id];
        let module = format_ident!(
            "{}",
            interface
                .name
                .as_deref()
                .ok_or("anonymous import")?
                .to_snake_case()
        );
        // SDK facades expose declarations of the interface, excluding its 'use' dependencies.
        let types = interface.types.iter().filter_map(|(name, ty)| {
            if let TypeDefKind::Type(Type::Id(target)) = package.types[*ty].kind
                && package.types[target].owner != package.types[*ty].owner
            {
                return None;
            }
            Some(format_ident!("{}", name.to_upper_camel_case()))
        });
        let functions = interface
            .functions
            .values()
            .filter(|f| {
                matches!(
                    f.kind,
                    FunctionKind::Freestanding | FunctionKind::AsyncFreestanding
                )
            })
            .map(|f| format_ident!("{}", f.name.to_snake_case()));
        let items = types.chain(functions);
        imports.extend(quote!((#module) => { pub use $crate::host::#module::{#(#items),*}; };));
    }

    let mut methods = TokenStream::new();
    for item in world.exports.values() {
        let WorldItem::Function(f) = item else {
            continue;
        };
        let name = format_ident!("{}", f.name.to_snake_case());
        let args = (0..f.params.len())
            .map(|i| format_ident!("arg{i}"))
            .collect::<Vec<_>>();
        let params = f
            .params
            .iter()
            .map(|p| guest_type(package, p.ty))
            .collect::<Result<Vec<_>, _>>()?;
        let result = f
            .result
            .map(|ty| guest_type(package, ty))
            .transpose()?
            .map(|ty| quote!(-> #ty));
        let asynchronous = f.kind.is_async().then(|| quote!(async));
        let wait = f.kind.is_async().then(|| quote!(.await));
        methods.extend(quote! {
            #asynchronous fn #name(#(#args: #params),*) #result {
                dispatch!(#name(#(#args),*)) #wait
            }
        });
    }
    Ok(quote! {
        macro_rules! sdk_exports { #imports }
        macro_rules! sdk_guest_methods { () => { #methods }; }
    })
}

fn guest_type(package: &Resolve, ty: Type) -> Result<TokenStream, String> {
    let Type::Id(id) = ty else {
        return crate::rust_primitive(ty);
    };
    let def = &package.types[id];
    if let Some(name) = &def.name {
        let ident = format_ident!("{}", name.to_upper_camel_case());
        return Ok(quote!($crate::wit::#ident));
    }
    let mapped = |ty| guest_type(package, ty);
    Ok(match &def.kind {
        TypeDefKind::Handle(Handle::Own(resource)) => mapped(Type::Id(*resource))?,
        TypeDefKind::Handle(Handle::Borrow(resource)) => {
            let inner = mapped(Type::Id(*resource))?;
            quote!(&#inner)
        }
        TypeDefKind::Result(result) => {
            let ok = result
                .ok
                .map(mapped)
                .transpose()?
                .unwrap_or_else(|| quote!(()));
            let err = result
                .err
                .map(mapped)
                .transpose()?
                .unwrap_or_else(|| quote!(()));
            quote!(::core::result::Result<#ok,#err>)
        }
        other => return Err(format!("unsupported guest callback type {other:?}")),
    })
}
