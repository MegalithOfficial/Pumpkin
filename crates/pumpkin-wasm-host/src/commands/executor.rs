use std::sync::Arc;
use wasmtime::component::Resource;

use pumpkin_util::text::{
    TextComponent,
    color::{Color, NamedColor},
};

use crate::pumpkin::plugin::command::{CommandError as CommandErrorWit, SuggestionRequest};
use crate::{args::build_consumed_args_from_context, plugin::WasmPlugin, state::PluginHostState};
use pumpkin_core::{
    command::{
        context::command_context::CommandContext,
        errors::error_types::DISPATCHER_PARSE_EXCEPTION,
        node::CommandExecutorResult,
        suggestion::suggestions::{Suggestions, SuggestionsBuilder},
    },
    server::Server,
};

fn map_command_result(
    state: &mut PluginHostState,
    result: Result<i32, CommandErrorWit>,
) -> wasmtime::Result<CommandExecutorResult> {
    Ok(match result {
        Ok(value) => Ok(value),
        Err(CommandErrorWit::InvalidConsumption(value)) => Err(DISPATCHER_PARSE_EXCEPTION
            .create_without_context(TextComponent::text(format!(
                "Invalid consumption: {value:?}"
            )))),
        Err(CommandErrorWit::InvalidRequirement) => Err(DISPATCHER_PARSE_EXCEPTION
            .create_without_context(TextComponent::text("Invalid requirement"))),
        Err(CommandErrorWit::PermissionDenied) => Err(DISPATCHER_PARSE_EXCEPTION
            .create_without_context(TextComponent::text("Permission denied"))),
        Err(CommandErrorWit::CommandFailed(resource)) => {
            Err(DISPATCHER_PARSE_EXCEPTION.create_without_context(state.take(resource)?))
        }
    })
}

fn command_handles(
    state: &mut PluginHostState,
    sender: pumpkin_core::command::CommandSender,
    server: Option<Arc<Server>>,
) -> wasmtime::Result<(
    Resource<crate::pumpkin::plugin::command::CommandSender>,
    Option<Resource<crate::server::Server>>,
)> {
    let sender = state.add(sender)?;
    match server.map(|server| state.add(server)).transpose() {
        Ok(server) => Ok((sender, server)),
        Err(error) => {
            state.discard(sender);
            Err(error)
        }
    }
}

impl pumpkin_plugin_host::command::CommandCallbacks for WasmPlugin {
    fn execute(
        self: Arc<Self>,
        handler_id: u32,
        server: Arc<Server>,
        context: &CommandContext,
    ) -> CommandExecutorResult {
        let sender = context.source.output.clone();

        let consumed_args = build_consumed_args_from_context(context);

        let plugin = Arc::clone(&self);

        tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async {
                self.store
                    .call_guest(move |mut guest| {
                        Box::pin(async move {
                            let instance = plugin.instance::<crate::Plugin>();
                            let (sender_resource, server_resource, args_resource) =
                                guest.with(|mut store| {
                                    let state = store.data_mut();
                                    let (sender, server) = command_handles(
                                        state,
                                        sender,
                                        instance.needs_server_handle().then_some(server),
                                    )?;
                                    match state.add(consumed_args) {
                                        Ok(args) => Ok((sender, server, args)),
                                        Err(error) => {
                                            state.discard(sender);
                                            if let Some(server) = server {
                                                state.discard(server);
                                            }
                                            Err(error)
                                        }
                                    }
                                })?;

                            let result = instance
                                .call_handle_command(
                                    &mut guest,
                                    handler_id,
                                    sender_resource,
                                    server_resource,
                                    args_resource,
                                )
                                .await;

                            guest.with(|mut store| {
                                result
                                    .and_then(|result| map_command_result(store.data_mut(), result))
                            })
                        })
                    })
                    .await
                    .map_err(|error| {
                        DISPATCHER_PARSE_EXCEPTION.create_without_context(
                            TextComponent::text(format!(
                                "Wasm command failed with following error: {error}"
                            ))
                            .color(Color::Named(NamedColor::Red)),
                        )
                    })?
            })
        })
    }
    fn suggest(
        self: Arc<Self>,
        handler_id: u32,
        server: Arc<Server>,
        context: &CommandContext,
        builder: SuggestionsBuilder,
    ) -> Suggestions {
        let runtime = server.runtime.clone();
        let sender = context.source.output.clone();

        let input = context.input.clone();
        let request = SuggestionRequest {
            input: input.clone(),
            cursor: input.len().try_into().unwrap_or(u32::MAX),
            start: builder.start.try_into().unwrap_or(u32::MAX),
            remaining: builder.remaining().to_string(),
        };

        let plugin = Arc::clone(&self);

        // The console asks for suggestions from its own thread, outside Tokio
        tokio::task::block_in_place(|| {
            runtime.block_on(async {
                match self
                    .store
                    .call_guest(move |mut guest| {
                        Box::pin(async move {
                            let instance = plugin.instance::<crate::Plugin>();
                            let (sender_resource, server_resource) = guest.with(|mut store| {
                                command_handles(
                                    store.data_mut(),
                                    sender,
                                    instance.needs_server_handle().then_some(server),
                                )
                            })?;
                            let response = instance
                                .call_handle_command_suggestion(
                                    &mut guest,
                                    handler_id,
                                    sender_resource,
                                    server_resource,
                                    request,
                                )
                                .await;
                            guest.with(|mut store| {
                                response.and_then(|response| {
                                    let mut builder = builder;
                                    let mut values = response.values.into_iter();
                                    while let Some(suggestion) = values.next() {
                                        if let Some(tooltip) = suggestion.tooltip {
                                            let text = match store.data_mut().take(tooltip) {
                                                Ok(text) => text,
                                                Err(error) => {
                                                    for handle in
                                                        values.filter_map(|item| item.tooltip)
                                                    {
                                                        store.data_mut().discard(handle);
                                                    }
                                                    return Err(error);
                                                }
                                            };
                                            builder = builder
                                                .suggest_with_tooltip(suggestion.value, text);
                                        } else {
                                            builder = builder.suggest(suggestion.value);
                                        }
                                    }
                                    Ok(builder.build())
                                })
                            })
                        })
                    })
                    .await
                {
                    Ok(suggestions) => suggestions,
                    Err(error) => {
                        tracing::error!("Wasm command suggestion failed: {error}");
                        Suggestions::empty()
                    }
                }
            })
        })
    }
}
