//! One-to-one host conversions. Projections with defaults or custom ownership
//! still use their handwritten adapters until both directions can be generated.
use super::{Conversion, ResolvedEvent, Writeback};
use heck::{ToSnakeCase, ToUpperCamelCase};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use wit_encoder::Type as Wit;

fn needs_clone(ty: &Wit) -> bool {
    match ty {
        Wit::String | Wit::List(_) => true,
        Wit::Option(inner) => needs_clone(inner),
        _ => false,
    }
}

fn direct(conversion: &Conversion) -> bool {
    match conversion {
        Conversion::Direct => true,
        Conversion::Option(inner) | Conversion::List(inner) => direct(inner),
        _ => false,
    }
}

// Each layer either finishes with all its handles or cleans up its own partial result.
fn resource(
    conversion: &Conversion,
    value: TokenStream,
    input: TokenStream,
) -> Option<(TokenStream, Option<TokenStream>)> {
    match conversion {
        Conversion::OwnedResource => Some((
            quote!(state.add(#value.clone())),
            Some(quote!(take_event_resource(state, #input))),
        )),
        Conversion::SharedItemStack => Some((
            quote!(state.add(Arc::new(tokio::sync::Mutex::new(#value.clone())))),
            None,
        )),
        Conversion::Option(inner) => {
            let (add, take) = resource(inner, quote!(item), quote!(handle))?;
            Some((
                quote!(#value.as_ref().map(|item| #add).transpose()),
                take.map(|expr| quote!(#input.map(|handle| #expr).transpose())),
            ))
        }
        Conversion::List(inner) => {
            let (add, take) = resource(inner, quote!(item), quote!(handle))?;
            Some((
                quote!(map_event_resources(state, #value.iter(), |state, item| #add)),
                take.map(|expr| {
                    let callback = if **inner == Conversion::OwnedResource {
                        quote!(take_event_resource)
                    } else {
                        quote!(|state, handle| #expr)
                    };
                    quote!(consume_event_resources(state, #input, #callback))
                }),
            ))
        }
        _ => None,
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
    let mut reconstruct = true;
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
        let (outgoing, incoming) = match &field.conversion {
            conversion if direct(conversion) => {
                let output = if needs_clone(&field.ty) {
                    quote!(#value.clone())
                } else {
                    value
                };
                (output, input)
            }
            Conversion::Bytes => (quote!(#value.to_vec()), quote!(#input.into())),
            Conversion::Option(inner) if **inner == Conversion::Bytes => (
                quote!(#value.as_ref().map(|bytes| bytes.to_vec())),
                quote!(#input.map(Into::into)),
            ),
            Conversion::Option(inner) if **inner == Conversion::BlockPosition => (
                quote!(#value.map(to_wasm_block_position)),
                quote!(#input.map(from_wasm_block_position)),
            ),
            Conversion::List(inner) if **inner == Conversion::BlockPosition => (
                quote!(#value.iter().copied().map(to_wasm_block_position).collect()),
                quote!(#input.into_iter().map(from_wasm_block_position).collect()),
            ),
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
            conversion => {
                let Some((allocate, take)) = resource(conversion, value, input) else {
                    return Ok(None);
                };
                consumes |= field.writable;
                let handle = format_ident!("handle_{}", wire);
                // Failed allocations must release all earlier fields of this record.
                let add = if handles.is_empty() {
                    quote!(#allocate?)
                } else {
                    quote! {
                        match #allocate {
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
                if let Some(take) = take {
                    takes.push(quote!(let #handle = #take;));
                } else {
                    reconstruct = false;
                }
                handles.push(handle.clone());
                (quote!(#handle), quote!(#handle?))
            }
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
    let from = if reconstruct {
        quote! {
            fn from_wasm_event(data: Self::Wit, #state: &mut PluginHostState) -> wasmtime::Result<Self> {
                #(#takes)*
                Ok(Self { #(#decode),* })
            }
        }
    } else if consumes || matches!(event.core.writeback, Writeback::Replace) {
        return Ok(None);
    } else {
        quote!()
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
                #from
                #apply
            }
        }
        .to_string(),
    ))
}
