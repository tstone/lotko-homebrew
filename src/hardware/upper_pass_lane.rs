use frontbox_core::prelude::*;
use frontbox_pinball::tags::*;

use crate::hardware::colors;
use crate::hardware::more_tags::*;
use crate::hardware::planes;

hardware_defs! {
  pub SPINNER: LedDefinition = LedDefinition::single("upper_pass_spinner")
    .correction(&colors::FAST_SINGLES)
    .tag(Circle)
    .tag(Lane)
    .tag(Insert)
    .tag(Playfield)
    .location(Vec3::new(5.836, 16.294, 0.0).relative_to(&planes::PLAYFIELD));

  pub ARROW_LED1: LedDefinition = LedDefinition::single("upper_pass_arrow1")
    .correction(&colors::FAST_SINGLES)
    .tag(SmallArrow)
    .tag(Lane)
    .tag(Insert)
    .tag(Playfield)
    .location(Vec3::new(9.548, 16.845, 0.0).relative_to(&planes::PLAYFIELD));

  pub ARROW_LED2: LedDefinition = LedDefinition::single("upper_pass_arrow2")
    .correction(&colors::FAST_SINGLES)
    .tag(SmallArrow)
    .tag(Lane)
    .tag(Insert)
    .tag(Playfield)
    .location(Vec3::new(7.677, 16.61, 0.0).relative_to(&planes::PLAYFIELD));
}
