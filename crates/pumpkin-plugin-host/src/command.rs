pub struct Command {
    pub names: Vec<String>,
    pub builder: pumpkin_core::command::argument_builder::CommandArgumentBuilder,
}

impl Command {
    #[must_use]
    pub fn new(names: Vec<String>, description: String) -> Self {
        let primary = names.first().cloned().unwrap_or_default();
        let builder = pumpkin_core::command::argument_builder::command(primary, description);
        Self { names, builder }
    }

    #[must_use]
    pub fn then(mut self, child: CommandNode) -> Self {
        use pumpkin_core::command::argument_builder::ArgumentBuilder;
        self.builder = self.builder.then(child.into_detached_node());
        self
    }

    #[must_use]
    pub fn executes(
        mut self,
        executor: impl pumpkin_core::command::node::CommandExecutor + 'static,
    ) -> Self {
        use pumpkin_core::command::argument_builder::ArgumentBuilder;
        self.builder = self.builder.executes(executor);
        self
    }
}

pub enum CommandNode {
    Literal(pumpkin_core::command::argument_builder::LiteralArgumentBuilder),
    Argument(pumpkin_core::command::argument_builder::RequiredArgumentBuilder),
}

impl CommandNode {
    #[must_use]
    pub fn then(self, child: Self) -> Self {
        use pumpkin_core::command::argument_builder::ArgumentBuilder;
        match self {
            Self::Literal(b) => Self::Literal(b.then(child.into_detached_node())),
            Self::Argument(b) => Self::Argument(b.then(child.into_detached_node())),
        }
    }

    #[must_use]
    pub fn executes(
        self,
        executor: impl pumpkin_core::command::node::CommandExecutor + 'static,
    ) -> Self {
        use pumpkin_core::command::argument_builder::ArgumentBuilder;
        match self {
            Self::Literal(b) => Self::Literal(b.executes(executor)),
            Self::Argument(b) => Self::Argument(b.executes(executor)),
        }
    }

    #[must_use]
    pub fn suggests(
        self,
        provider: impl pumpkin_core::command::suggestion::provider::SuggestionProvider + 'static,
    ) -> Self {
        match self {
            Self::Literal(b) => Self::Literal(b),
            Self::Argument(b) => Self::Argument(b.suggests(provider)),
        }
    }

    #[must_use]
    pub fn into_detached_node(self) -> pumpkin_core::command::node::detached::DetachedNode {
        use pumpkin_core::command::argument_builder::ArgumentBuilder;
        match self {
            Self::Literal(b) => {
                pumpkin_core::command::node::detached::DetachedNode::Literal(b.build())
            }
            Self::Argument(b) => {
                pumpkin_core::command::node::detached::DetachedNode::Argument(b.build())
            }
        }
    }
}
