//! One-to-one host conversions. Projections with defaults or custom ownership
//! still use their handwritten adapters until both directions can be generated.
use super::{Conversion, ResolvedEvent, Writeback};
use heck::{ToSnakeCase, ToUpperCamelCase};
use quote::{format_ident, quote};
use wit_encoder::Type as Wit;

fn needs_clone(ty: &Wit) -> bool {
    match ty {
        Wit::String | Wit::List(_) => true,
        Wit::Option(inner) => needs_clone(inner),
        _ => false,
    }
}

pub(super) fn generate(event: &ResolvedEvent<'_>) -> Result<Option<String>, String> {
    if !event.defaults.is_empty() {
        return Ok(None);
    }
    let mut encode = Vec::new();
    let mut decode = Vec::new();
    let mut assignments = Vec::new();
    let mut consumes = false;
    let mut allocations = Vec::new();
    let mut handles = Vec::new();
    let mut takes = Vec::new();
    for field in &event.fields {
        let [source] = field.sources.as_slice() else {
            return Ok(None);
        };
        let core = format_ident!("{}", source);
        let wire = format_ident!("{}", field.name.to_snake_case());
        let value = quote!(self.#core);
        let input = quote!(data.#wire);
        let direct = || {
            let output = if needs_clone(&field.ty) {
                quote!(#value.clone())
            } else {
                value.clone()
            };
            (output, input.clone())
        };
        let (outgoing, incoming) = match &field.conversion {
            Conversion::Direct => direct(),
            Conversion::Option(inner) | Conversion::List(inner)
                if **inner == Conversion::Direct =>
            {
                direct()
            }
            Conversion::BlockPosition => (
                quote!(to_wasm_block_position(#value)),
                quote!(from_wasm_block_position(#input)),
            ),
            Conversion::Position => (
                quote!(to_wasm_position(#value)),
                quote!(from_wasm_position(#input)),
            ),
            Conversion::BlockStateId => (
                quote!(#value.as_u16()),
                quote!(pumpkin_data::BlockStateId::new_or_air(#input)),
            ),
            Conversion::OwnedResource => {
                consumes |= field.writable;
                let handle = format_ident!("handle_{}", wire);
                // Failed allocations must release all earlier fields of this record.
                let add = if handles.is_empty() {
                    quote!(state.add(#value.clone())?)
                } else {
                    quote! {
                        match state.add(#value.clone()) {
                            Ok(handle) => handle,
                            Err(error) => {
                                #(#handles.cleanup_event(state);)*
                                return Err(error);
                            }
                        }
                    }
                };
                allocations.push(quote!(let #handle = #add;));
                // Delay error propagation until all incoming handles have been consumed.
                takes.push(quote!(let #handle = take_event_resource(state, #input);));
                handles.push(handle.clone());
                (quote!(#handle), quote!(#handle?))
            }
            _ => return Ok(None),
        };
        encode.push(quote!(#wire: #outgoing));
        decode.push(quote!(#core: #incoming));
        if field.writable {
            assignments.push((core, incoming));
        }
    }

    let payload = syn::parse_str::<syn::Path>(&event.core.path).map_err(|e| e.to_string())?;
    let record = format_ident!("{}", event.record.to_upper_camel_case());
    let state = if !handles.is_empty() {
        quote!(state)
    } else {
        quote!(_state)
    };
    let apply = if matches!(event.core.writeback, Writeback::Only(_)) {
        // Consume owned values exactly once. Read-only handles can be discarded
        // together when no writable field needs a value from the resource table.
        let prepare = if consumes {
            quote!(let returned = Self::from_wasm_event(data, state)?;)
        } else {
            quote!(data.cleanup_event(state);)
        };
        let writes = assignments.iter().map(|(name, incoming)| {
            if consumes {
                quote!(self.#name = returned.#name;)
            } else {
                quote!(self.#name = #incoming;)
            }
        });
        quote! {
            fn apply_wasm_event(&mut self, data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<()> {
                #prepare
                #(#writes)*
                Ok(())
            }
        }
    } else {
        quote!()
    };
    Ok(Some(
        quote! {
            impl ToFromWasmEvent for #payload {
                type Wit = pumpkin::plugin::event::#record;
                fn to_wasm_event(&self, #state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
                    #(#allocations)*
                    Ok(Self::Wit { #(#encode),* })
                }
                fn from_wasm_event(data: Self::Wit, #state: &mut PluginHostState) -> wasmtime::Result<Self> {
                    #(#takes)*
                    Ok(Self { #(#decode),* })
                }
                #apply
            }
        }
        .to_string(),
    ))
}
