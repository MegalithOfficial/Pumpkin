//! Reuse wit-bindgen's world aliases so the SDK and the guest share resource types.
use heck::{ToSnakeCase, ToUpperCamelCase};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use wit_parser::{Function, FunctionKind, Handle, Resolve, Type, TypeDefKind, WorldItem};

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
        let types = types.collect::<Vec<_>>();
        imports
            .extend(quote!((types #module) => { pub use $crate::host::#module::{#(#types),*}; };));
        let functions = functions.collect::<Vec<_>>();
        let reexports = (!functions.is_empty())
            .then(|| quote!(pub use $crate::host::#module::{#(#functions),*};));
        imports.extend(quote!((#module) => { sdk_exports!(types #module); #reexports };));
    }

    let mut methods = TokenStream::new();
    let mut interfaces = TokenStream::new();
    for item in world.exports.values() {
        match item {
            WorldItem::Function(f) => methods.extend(guest_method(package, f, None)?),
            WorldItem::Interface { id, .. } => {
                let interface = &package.interfaces[*id];
                let module = format_ident!(
                    "{}",
                    interface
                        .name
                        .as_deref()
                        .ok_or("anonymous export")?
                        .to_snake_case()
                );
                let scope = quote!($crate::wit::exports::pumpkin::plugin::#module);
                let mut body = TokenStream::new();
                for f in interface.functions.values() {
                    body.extend(guest_method(package, f, Some(&module))?);
                }
                interfaces.extend(quote! {
                    impl<P: Plugin> #scope::Guest for Component<P> { #body }
                });
            }
            WorldItem::Type { .. } => {}
        }
    }
    Ok(quote! {
        macro_rules! sdk_exports { #imports }
        macro_rules! sdk_guest_bindings { () => {
            impl<P: Plugin> $crate::wit::Guest for Component<P> { #methods }
            #interfaces
        }; }
    })
}

fn guest_method(
    package: &Resolve,
    f: &Function,
    module: Option<&syn::Ident>,
) -> Result<TokenStream, String> {
    if f.kind.resource().is_some() {
        return Err(format!("unsupported guest resource method {}", f.name));
    }
    let scope = match module {
        Some(module) => quote!($crate::wit::exports::pumpkin::plugin::#module),
        None => quote!($crate::wit),
    };
    let name = format_ident!("{}", f.name.to_snake_case());
    let args = (0..f.params.len())
        .map(|i| format_ident!("arg{i}"))
        .collect::<Vec<_>>();
    let params = f
        .params
        .iter()
        .map(|p| guest_type(package, p.ty, &scope))
        .collect::<Result<Vec<_>, _>>()?;
    let result = f
        .result
        .map(|ty| guest_type(package, ty, &scope))
        .transpose()?
        .map(|ty| quote!(-> #ty));
    let asynchronous = f.kind.is_async().then(|| quote!(async));
    let wait = f.kind.is_async().then(|| quote!(.await));
    Ok(quote! {
        #asynchronous fn #name(#(#args: #params),*) #result {
            dispatch!(#module #name(#(#args),*)) #wait
        }
    })
}

fn guest_type(package: &Resolve, ty: Type, scope: &TokenStream) -> Result<TokenStream, String> {
    let Type::Id(id) = ty else {
        return crate::rust_primitive(ty);
    };
    let def = &package.types[id];
    if let Some(name) = &def.name {
        let ident = format_ident!("{}", name.to_upper_camel_case());
        return Ok(quote!(#scope::#ident));
    }
    let mapped = |ty| guest_type(package, ty, scope);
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
