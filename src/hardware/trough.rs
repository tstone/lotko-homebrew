use frontbox_core::prelude::*;
use frontbox_pinball::TroughSystem;
use frontbox_pinball::tags::*;

use crate::hardware::{colors, more_tags::*, planes};

hardware_defs! {
  pub DRAIN_LED: LedDefinition = LedDefinition::single("drain")
    .correction(&colors::FAST_SINGLES)
    .tag(Circle)
    .tag(Playfield)
    .location(Vec3::new(9.143, 39.724, 0.0).relative_to(&planes::PLAYFIELD));

  pub SWITCH1: SwitchDefinition = TroughSystem::switch_definition("trough_1")
    .initially_closed()
    .location(Vec3::new(16.029, 41.306, 0.0).relative_to(&planes::PLAYFIELD));

  pub SWITCH2: SwitchDefinition = TroughSystem::switch_definition("trough_2")
    .initially_closed()
    .location(Vec3::new(15.321, 41.842, 0.0).relative_to(&planes::PLAYFIELD));

  pub SWITCH3: SwitchDefinition = TroughSystem::switch_definition("trough_3")
    .initially_closed()
    .location(Vec3::new(14.578, 42.299, 0.0).relative_to(&planes::PLAYFIELD));

  pub SWITCH4: SwitchDefinition = TroughSystem::switch_definition("trough_4")
    .initially_closed()
    .location(Vec3::new(13.834, 42.758, 0.0).relative_to(&planes::PLAYFIELD));

  pub SWITCH5: SwitchDefinition = TroughSystem::switch_definition("trough_5")
    .initially_closed()
    .location(Vec3::new(13.152, 43.313, 0.0).relative_to(&planes::PLAYFIELD));

  pub SWITCH6: SwitchDefinition = TroughSystem::switch_definition("trough_6")
    .initially_closed()
    .location(Vec3::new(12.436, 43.87, 0.0).relative_to(&planes::PLAYFIELD));

  pub COIL: DriverDefinition = TroughSystem::eject_coil_definition("trough_coil")
    .location(Vec3::new(17.377, 40.193, 0.0).relative_to(&planes::PLAYFIELD));
}
