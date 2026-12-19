use crate::{HostContext, HostResult, i18n::Locale};
use pumpkin_core::{
    command::{
        CommandSender as Sender,
        argument_builder::{ArgumentBuilder, CommandArgumentBuilder, argument, command, literal},
        argument_types::{
            block::BlockArgumentType,
            block_predicate::BlockPredicateArgumentType,
            component::ComponentArgumentType,
            coordinates::{
                block_pos::BlockPosArgumentType, rotation::RotationArgumentType,
                vec2::Vec2ArgumentType, vec3::Vec3ArgumentType,
            },
            core::{
                bool::BoolArgumentType, double::DoubleArgumentType, float::FloatArgumentType,
                integer::IntegerArgumentType, long::LongArgumentType, string::StringArgumentType,
            },
            entity::EntityArgumentType,
            entity_anchor::EntityAnchorArgumentType,
            game_profile::GameProfileArgumentType,
            gamemode::GameModeArgumentType,
            identifier::IdentifierArgumentType,
            item::ItemStackArgumentType,
            item_predicate::ItemPredicateArgumentType,
            time::TimeArgumentType,
        },
        context::command_context::CommandContext,
        node::{CommandExecutor, CommandExecutorResult, detached::DetachedNode},
        suggestion::{
            provider::SuggestionProvider,
            suggestions::{Suggestions, SuggestionsBuilder},
        },
    },
    server::Server,
};
use pumpkin_macros::api;
use ref_cast::RefCast;
use std::{
    collections::HashMap,
    sync::{Arc, Weak},
};

#[api]
#[derive(Debug)]
pub enum StringType {
    SingleWord,
    Quotable,
    Greedy,
}

#[api]
#[derive(Debug)]
pub enum ArgumentType {
    Bool,
    Float((Option<f32>, Option<f32>)),
    Double((Option<f64>, Option<f64>)),
    Integer((Option<i32>, Option<i32>)),
    Long((Option<i64>, Option<i64>)),
    String(StringType),
    Entities,
    Entity,
    Players,
    GameProfile,
    BlockPos,
    ColumnPos,
    Position3d,
    Position2d,
    BlockState,
    BlockPredicate,
    Item,
    ItemPredicate,
    Color,
    Component,
    Style,
    Message,
    NbtCompoundTag,
    NbtTag,
    NbtPath,
    Objective,
    ObjectiveCriteria,
    Operation,
    Particle,
    Angle,
    Rotation,
    ScoreboardSlot,
    ScoreHolder(bool),
    Swizzle,
    Team,
    ItemSlot,
    ResourceLocation,
    MobEffect,
    Function,
    EntityAnchor,
    IntRange,
    FloatRange,
    Dimension,
    Gamemode,
    Difficulty,
    Time(Option<i32>),
    Resource(String),
    ResourceOrTag(String),
    ResourceOrTagKey(String),
    ResourceKey(String),
    TemplateMirror,
    TemplateRotation,
    Uuid,
}
#[api(resource = "player")]
pub type Player = crate::players::Player;
#[api(resource = "world")]
pub type World = crate::worlds::World;
#[api(resource = "text")]
pub type TextComponent = pumpkin_util::text::TextComponent;
#[api(import = "common", name = "position")]
pub type Position = pumpkin_util::math::vector3::Vector3<f64>;
#[api(import = "command", name = "permission-level", structural)]
pub type PermissionLevel = pumpkin_util::PermissionLvl;
#[api(mapped)]
pub type CommandSenderType = Sender;
#[api(mapped)]
pub type Arg = crate::args::OwnedArg;

#[repr(transparent)]
#[derive(RefCast)]
pub struct CommandSender(pub Sender);

impl<'a> From<&'a Sender> for &'a CommandSender {
    fn from(sender: &'a Sender) -> Self {
        CommandSender::ref_cast(sender)
    }
}

#[api(resource = "command-sender", mapped)]
impl CommandSender {
    /// Returns the source, with owned handles for a player or a command block.
    #[must_use]
    pub fn get_command_sender_type(&self) -> CommandSenderType {
        self.0.clone()
    }

    #[must_use]
    pub fn get_name(&self) -> String {
        self.0.to_string()
    }

    /// Consumes the message, including when the sender discards output.
    pub fn send_message(&self, text: TextComponent) {
        self.0.send_message(text);
    }

    /// Sends a message colored red.
    pub fn send_error(&self, text: TextComponent) {
        use pumpkin_util::text::color::{Color, NamedColor};
        self.send_message(text.color(Color::Named(NamedColor::Red)));
    }

    /// Sets the command block's success count. Other senders ignore it.
    pub fn set_success_count(&self, count: i32) {
        self.0.set_success_count(count.cast_unsigned());
    }

    #[must_use]
    pub const fn is_player(&self) -> bool {
        self.0.is_player()
    }

    #[must_use]
    pub const fn is_console(&self) -> bool {
        self.0.is_console()
    }

    /// Returns an independent player handle when a player issued the command.
    #[must_use]
    pub fn as_player(&self) -> Option<Player> {
        self.0.as_player()
    }

    #[must_use]
    pub fn permission_level(&self) -> PermissionLevel {
        self.0.permission_lvl()
    }

    #[must_use]
    pub fn has_permission_level(&self, level: PermissionLevel) -> bool {
        self.permission_level() >= level
    }

    /// Checks a named permission using the server's permission manager.
    #[api(blocking)]
    pub fn has_permission(&self, ctx: &HostContext<'_>, node: &str) -> HostResult<bool> {
        Ok(self.0.has_permission(ctx.require_server()?, node))
    }

    #[must_use]
    pub fn position(&self) -> Option<Position> {
        self.0.position()
    }

    #[must_use]
    pub fn world(&self) -> Option<World> {
        self.0.world()
    }

    #[must_use]
    pub fn get_locale(&self) -> Locale {
        self.0.get_locale()
    }

    #[must_use]
    pub fn should_receive_feedback(&self) -> bool {
        self.0.should_receive_feedback()
    }

    #[must_use]
    pub fn should_broadcast_console_to_ops(&self) -> bool {
        self.0.should_broadcast_console_to_ops()
    }

    #[must_use]
    pub const fn should_track_output(&self) -> bool {
        self.0.should_track_output()
    }
}

#[repr(transparent)]
#[derive(RefCast)]
pub struct ConsumedArgs(pub HashMap<String, Arg>);
impl<'a> From<&'a HashMap<String, Arg>> for &'a ConsumedArgs {
    fn from(args: &'a HashMap<String, Arg>) -> Self {
        ConsumedArgs::ref_cast(args)
    }
}
#[api(resource = "consumed-args", mapped)]
impl ConsumedArgs {
    /// Looks up a parsed argument by node name. Missing arguments yield an empty string.
    #[must_use]
    pub fn get_value(&self, key: &str) -> Arg {
        self.0
            .get(key)
            .cloned()
            .unwrap_or_else(|| Arg::Simple(String::new()))
    }
}

/// The backend invokes handlers in the plugin that registered the command.
pub trait CommandCallbacks: Send + Sync {
    fn execute(
        self: Arc<Self>,
        handler_id: u32,
        server: Arc<Server>,
        context: &CommandContext,
    ) -> CommandExecutorResult;
    fn suggest(
        self: Arc<Self>,
        handler_id: u32,
        server: Arc<Server>,
        context: &CommandContext,
        builder: SuggestionsBuilder,
    ) -> Suggestions;
}

struct Handler {
    // Builders can live in the owning plugin’s resource table.
    plugin: Weak<dyn CommandCallbacks>,
    server: Weak<Server>,
    id: u32,
}

impl Handler {
    fn new(ctx: &HostContext<'_>, id: u32) -> HostResult<Self> {
        let plugin = ctx
            .commands
            .as_ref()
            .and_then(Weak::upgrade)
            .ok_or("Plugin dropped")?;
        Ok(Self {
            plugin: Arc::downgrade(&plugin),
            server: Arc::downgrade(ctx.require_server()?),
            id,
        })
    }
}

impl CommandExecutor for Handler {
    fn execute(&self, context: &CommandContext) -> CommandExecutorResult {
        let (Some(plugin), Some(server)) = (self.plugin.upgrade(), self.server.upgrade()) else {
            return Err(
                pumpkin_core::command::errors::error_types::DISPATCHER_PARSE_EXCEPTION
                    .create_without_context(TextComponent::text("Command owner unavailable")),
            );
        };
        plugin.execute(self.id, server, context)
    }
}

impl SuggestionProvider for Handler {
    fn suggest(&self, context: &CommandContext, builder: SuggestionsBuilder) -> Suggestions {
        let (Some(plugin), Some(server)) = (self.plugin.upgrade(), self.server.upgrade()) else {
            return Suggestions::empty();
        };
        plugin.suggest(self.id, server, context, builder)
    }
}

pub struct Command {
    pub(crate) names: Vec<String>,
    pub(crate) builder: CommandArgumentBuilder,
}

#[api(resource = "command")]
impl Command {
    /// The first name is the primary command. Additional names are aliases.
    #[api(constructor)]
    #[must_use]
    pub fn new(names: Vec<String>, description: String) -> Self {
        let builder = command(names.first().cloned().unwrap_or_default(), description);
        Self { names, builder }
    }

    /// Attaches a child, consuming its entire subtree.
    pub fn then(&mut self, node: CommandNode) {
        let builder = std::mem::replace(&mut self.builder, command("", ""));
        self.builder = builder.then(node.0.into_detached_node());
    }

    /// Runs this handler when no child argument is supplied.
    pub fn execute_with_handler_id(
        &mut self,
        ctx: &HostContext<'_>,
        handler_id: u32,
    ) -> HostResult<()> {
        let handler = Handler::new(ctx, handler_id)?;
        let builder = std::mem::replace(&mut self.builder, command("", ""));
        self.builder = builder.executes(handler);
        Ok(())
    }
}

pub struct CommandNode(Node);
#[api(resource = "command-node")]
impl CommandNode {
    /// Matches a fixed word.
    #[must_use]
    pub fn literal(name: String) -> Self {
        Self(Node::Literal(literal(name)))
    }

    /// Parses a named value for the handler. Unsupported argument types trap during registration.
    pub fn argument(name: String, type_: ArgumentType) -> HostResult<Self, String> {
        let node = match type_ {
            ArgumentType::Bool => Node::Argument(argument(name, BoolArgumentType)),
            ArgumentType::Float((min, max)) => Node::Argument(argument(
                name,
                FloatArgumentType::new(min.unwrap_or(f32::MIN), max.unwrap_or(f32::MAX)),
            )),
            ArgumentType::Double((min, max)) => Node::Argument(argument(
                name,
                DoubleArgumentType::new(min.unwrap_or(f64::MIN), max.unwrap_or(f64::MAX)),
            )),
            ArgumentType::Integer((min, max)) => Node::Argument(argument(
                name,
                IntegerArgumentType::new(min.unwrap_or(i32::MIN), max.unwrap_or(i32::MAX)),
            )),
            ArgumentType::Long((min, max)) => Node::Argument(argument(
                name,
                LongArgumentType::new(min.unwrap_or(i64::MIN), max.unwrap_or(i64::MAX)),
            )),
            ArgumentType::String(st) => match st {
                StringType::SingleWord => {
                    Node::Argument(argument(name, StringArgumentType::SingleWord))
                }
                StringType::Quotable => {
                    Node::Argument(argument(name, StringArgumentType::QuotablePhrase))
                }
                StringType::Greedy => {
                    Node::Argument(argument(name, StringArgumentType::GreedyPhrase))
                }
            },
            ArgumentType::Entities => Node::Argument(argument(name, EntityArgumentType::Entities)),
            ArgumentType::Entity => Node::Argument(argument(name, EntityArgumentType::Entity)),
            ArgumentType::Players => Node::Argument(argument(name, EntityArgumentType::Players)),
            ArgumentType::GameProfile => Node::Argument(argument(name, GameProfileArgumentType)),
            ArgumentType::BlockPos => Node::Argument(argument(name, BlockPosArgumentType)),
            ArgumentType::Position3d => Node::Argument(argument(name, Vec3ArgumentType::Default)),
            ArgumentType::Position2d => Node::Argument(argument(name, Vec2ArgumentType::Default)),
            ArgumentType::BlockState => Node::Argument(argument(name, BlockArgumentType)),
            ArgumentType::BlockPredicate => {
                Node::Argument(argument(name, BlockPredicateArgumentType))
            }
            ArgumentType::Item => Node::Argument(argument(name, ItemStackArgumentType)),
            ArgumentType::ItemPredicate => {
                Node::Argument(argument(name, ItemPredicateArgumentType))
            }
            ArgumentType::Component => Node::Argument(argument(name, ComponentArgumentType)),
            ArgumentType::Rotation => Node::Argument(argument(name, RotationArgumentType)),
            ArgumentType::ResourceLocation | ArgumentType::Resource(_) => {
                Node::Argument(argument(name, IdentifierArgumentType))
            }
            ArgumentType::EntityAnchor => Node::Argument(argument(name, EntityAnchorArgumentType)),
            ArgumentType::Gamemode => Node::Argument(argument(name, GameModeArgumentType)),
            ArgumentType::Difficulty => {
                Node::Argument(argument(name, StringArgumentType::SingleWord))
            }
            ArgumentType::Time(min) => {
                Node::Argument(argument(name, TimeArgumentType::new(min.unwrap_or(0))))
            }
            _ => {
                return Err(format!("Unimplemented argument type: {type_:?}"));
            }
        };

        Ok(Self(node))
    }

    /// Attaches a child, consuming its entire subtree.
    pub fn then(&mut self, node: Self) {
        self.0 = self.take().then(node.0);
    }

    /// Runs this handler if parsing ends at this node.
    pub fn execute_with_handler_id(
        &mut self,
        ctx: &HostContext<'_>,
        handler_id: u32,
    ) -> HostResult<()> {
        let handler = Handler::new(ctx, handler_id)?;
        self.0 = self.take().executes(handler);
        Ok(())
    }

    /// Supplies completions for an argument. Literal nodes use their fixed name.
    pub fn suggest_with_handler_id(
        &mut self,
        ctx: &HostContext<'_>,
        handler_id: u32,
    ) -> HostResult<()> {
        let handler = Handler::new(ctx, handler_id)?;
        self.0 = self.take().suggests(handler);
        Ok(())
    }
}

impl CommandNode {
    fn take(&mut self) -> Node {
        std::mem::replace(&mut self.0, Node::Literal(literal("")))
    }
}

enum Node {
    Literal(pumpkin_core::command::argument_builder::LiteralArgumentBuilder),
    Argument(pumpkin_core::command::argument_builder::RequiredArgumentBuilder),
}

impl Node {
    #[must_use]
    fn then(self, child: Self) -> Self {
        match self {
            Self::Literal(b) => Self::Literal(b.then(child.into_detached_node())),
            Self::Argument(b) => Self::Argument(b.then(child.into_detached_node())),
        }
    }

    #[must_use]
    fn executes(self, executor: Handler) -> Self {
        match self {
            Self::Literal(b) => Self::Literal(b.executes(executor)),
            Self::Argument(b) => Self::Argument(b.executes(executor)),
        }
    }

    #[must_use]
    fn suggests(self, provider: Handler) -> Self {
        match self {
            Self::Literal(b) => Self::Literal(b),
            Self::Argument(b) => Self::Argument(b.suggests(provider)),
        }
    }

    #[must_use]
    fn into_detached_node(self) -> DetachedNode {
        match self {
            Self::Literal(b) => DetachedNode::Literal(b.build()),
            Self::Argument(b) => DetachedNode::Argument(b.build()),
        }
    }
}
