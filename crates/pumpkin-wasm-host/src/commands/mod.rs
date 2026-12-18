use crate::{
    args::OwnedArg,
    pumpkin::{
        self,
        plugin::{
            command::{Arg, CommandSenderType},
            common::BlockPos as WitBlockPos,
        },
    },
    state::PluginHostState,
};
use pumpkin_core::command::CommandSender;

mod executor;

impl CommandSenderType {
    pub(crate) fn from_host(
        state: &mut PluginHostState,
        sender: CommandSender,
    ) -> wasmtime::Result<Self> {
        Ok(match sender {
            CommandSender::Console => Self::Console,
            CommandSender::Dummy => Self::Dummy,
            CommandSender::Player(player) => Self::Player(state.add(player)?),
            CommandSender::CommandBlock(block, world) => {
                let block = state.add(block)?;
                let world = match state.add(world) {
                    Ok(world) => world,
                    Err(error) => {
                        state.discard(block);
                        return Err(error);
                    }
                };
                Self::CommandBlock((block, world))
            }
        })
    }
}

impl Arg {
    #[expect(clippy::too_many_lines)]
    pub(crate) fn from_host(
        state: &mut PluginHostState,
        owned_arg: OwnedArg,
    ) -> wasmtime::Result<Self> {
        Ok(match owned_arg {
            OwnedArg::Simple(s) => Self::Simple(s),
            OwnedArg::Msg(s) => Self::Msg(s),
            OwnedArg::Bool(b) => Self::Bool(b),
            OwnedArg::Item(s) => Self::Item(s),
            OwnedArg::ItemPredicate(s) => Self::ItemPredicate(s),
            OwnedArg::ResourceLocation(s) => Self::ResourceLocation(s),
            OwnedArg::Block(s) => Self::Block(s),
            OwnedArg::BlockPredicate(s) => Self::BlockPredicate(s),
            OwnedArg::Time(t) => Self::Time(t),
            OwnedArg::Num(n) => {
                use crate::args::{NotInBounds, Number};
                let convert_num = |n: Number| match n {
                    Number::F64(v) => pumpkin::plugin::command::Number::Float64(v),
                    Number::F32(v) => pumpkin::plugin::command::Number::Float32(v),
                    Number::I32(v) => pumpkin::plugin::command::Number::Int32(v),
                    Number::I64(v) => pumpkin::plugin::command::Number::Int64(v),
                };
                Self::Num(n.map(convert_num).map_err(|e| match e {
                    NotInBounds::LowerBound(a, b) => {
                        pumpkin::plugin::command::NotInBounds::LowerBound((
                            convert_num(a),
                            convert_num(b),
                        ))
                    }
                    NotInBounds::UpperBound(a, b) => {
                        pumpkin::plugin::command::NotInBounds::UpperBound((
                            convert_num(a),
                            convert_num(b),
                        ))
                    }
                }))
            }
            OwnedArg::BlockPos(p) => Self::BlockPos(WitBlockPos {
                x: p.0.x,
                y: p.0.y,
                z: p.0.z,
            }),
            OwnedArg::Pos3D(v) => Self::Pos3d((v.x, v.y, v.z)),
            OwnedArg::Pos2D(v) => Self::Pos2d((v.x, v.y)),
            OwnedArg::Rotation(a, b, c, d) => Self::Rotation((a, b, c, d)),
            OwnedArg::GameMode(g) => Self::Gamemode(g.into()),
            OwnedArg::Difficulty(d) => Self::Difficulty(d.into()),
            OwnedArg::Players(players) => Self::Players(state.add_many(players)?),
            OwnedArg::Particle(p) => Self::Particle(format!("{p:?}")),
            OwnedArg::TextComponent(t) => Self::TextComponent(state.add(t)?),
            OwnedArg::BossbarColor(c) => Self::BossbarColor(match c {
                pumpkin_core::world::bossbar::BossbarColor::Pink => {
                    pumpkin::plugin::command::BossbarColor::Pink
                }
                pumpkin_core::world::bossbar::BossbarColor::Blue => {
                    pumpkin::plugin::command::BossbarColor::Blue
                }
                pumpkin_core::world::bossbar::BossbarColor::Red => {
                    pumpkin::plugin::command::BossbarColor::Red
                }
                pumpkin_core::world::bossbar::BossbarColor::Green => {
                    pumpkin::plugin::command::BossbarColor::Green
                }
                pumpkin_core::world::bossbar::BossbarColor::Yellow => {
                    pumpkin::plugin::command::BossbarColor::Yellow
                }
                pumpkin_core::world::bossbar::BossbarColor::Purple => {
                    pumpkin::plugin::command::BossbarColor::Purple
                }
                pumpkin_core::world::bossbar::BossbarColor::White => {
                    pumpkin::plugin::command::BossbarColor::White
                }
            }),
            OwnedArg::BossbarStyle(s) => Self::BossbarStyle(match s {
                pumpkin_core::world::bossbar::BossbarDivisions::NoDivision => {
                    pumpkin::plugin::command::BossbarStyle::NoDivision
                }
                pumpkin_core::world::bossbar::BossbarDivisions::Notches6 => {
                    pumpkin::plugin::command::BossbarStyle::Notches6
                }
                pumpkin_core::world::bossbar::BossbarDivisions::Notches10 => {
                    pumpkin::plugin::command::BossbarStyle::Notches10
                }
                pumpkin_core::world::bossbar::BossbarDivisions::Notches12 => {
                    pumpkin::plugin::command::BossbarStyle::Notches12
                }
                pumpkin_core::world::bossbar::BossbarDivisions::Notches20 => {
                    pumpkin::plugin::command::BossbarStyle::Notches20
                }
            }),
            OwnedArg::SoundCategory(s) => Self::SoundCategory(match s {
                pumpkin_data::sound::SoundCategory::Master
                | pumpkin_data::sound::SoundCategory::Ui => {
                    pumpkin::plugin::command::SoundCategory::Master
                }
                pumpkin_data::sound::SoundCategory::Music => {
                    pumpkin::plugin::command::SoundCategory::Music
                }
                pumpkin_data::sound::SoundCategory::Records => {
                    pumpkin::plugin::command::SoundCategory::Records
                }
                pumpkin_data::sound::SoundCategory::Weather => {
                    pumpkin::plugin::command::SoundCategory::Weather
                }
                pumpkin_data::sound::SoundCategory::Blocks => {
                    pumpkin::plugin::command::SoundCategory::Blocks
                }
                pumpkin_data::sound::SoundCategory::Hostile => {
                    pumpkin::plugin::command::SoundCategory::Hostile
                }
                pumpkin_data::sound::SoundCategory::Neutral => {
                    pumpkin::plugin::command::SoundCategory::Neutral
                }
                pumpkin_data::sound::SoundCategory::Players => {
                    pumpkin::plugin::command::SoundCategory::Players
                }
                pumpkin_data::sound::SoundCategory::Ambient => {
                    pumpkin::plugin::command::SoundCategory::Ambient
                }
                pumpkin_data::sound::SoundCategory::Voice => {
                    pumpkin::plugin::command::SoundCategory::Voice
                }
            }),
            OwnedArg::DamageType(d) => Self::DamageType(d.message_id.to_string()),
            OwnedArg::Effect(e) => Self::Effect(e.minecraft_name.to_string()),
            OwnedArg::Enchantment(e) => Self::Enchantment(e.name.to_string()),
            OwnedArg::Advancement(a) => Self::Advancement(a.to_string()),
            OwnedArg::EntityAnchor(a) => Self::EntityAnchor(match a {
                pumpkin_core::command::argument_types::entity_anchor::EntityAnchor::Eyes => {
                    pumpkin::plugin::command::EntityAnchor::Eyes
                }
                pumpkin_core::command::argument_types::entity_anchor::EntityAnchor::Feet => {
                    pumpkin::plugin::command::EntityAnchor::Feet
                }
            }),
            // These types don't have direct WIT resource mappings yet
            OwnedArg::Entities(_) | OwnedArg::Entity(_) | OwnedArg::GameProfiles(_) => {
                Self::Simple(String::new())
            }
        })
    }
}
