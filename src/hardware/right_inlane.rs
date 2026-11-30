use frontbox_core::prelude::ChannelOrder::GRB;
use frontbox_core::prelude::*;
use frontbox_pinball::tags::*;

use crate::hardware::colors;
use crate::hardware::more_tags::*;
use crate::hardware::planes;

const NAME: &'static str = "r_inlane";

hardware_defs! {
  pub SWITCH: SwitchDefinition = SwitchDefinition::new(NAME)
    .tag(Playfield)
    .tag(Circle)
    .tag(Lane)
    .location(Vec3::new(15.756, 32.38, 0.0).relative_to(&planes::PLAYFIELD));

  pub ENTRANCE_LED: LedDefinition = LedDefinition::single(NAME)
    .correction(&colors::FAST_SINGLES)
    .tag(Playfield)
    .tag(Insert)
    .tag(Circle)
    .tag(Lane)
    .location(Vec3::new(15.776, 30.803, 0.0).relative_to(&planes::PLAYFIELD));

  pub LANE_LED1: LedDefinition = LedDefinition::single("r_inlane_lane1")
    .correction(&colors::FAST_SINGLES)
    .channel_order(GRB)
    .tag(Playfield)
    .tag(GeneralIllumination)
    .location(Vec3::new(15.666, 35.661, 0.0).relative_to(&planes::PLAYFIELD));

  pub LANE_LED2: LedDefinition = LedDefinition::single("r_inlane_lane2")
    .correction(&colors::FAST_SINGLES)
    .channel_order(GRB)
    .tag(Playfield)
    .tag(GeneralIllumination)
    .location(Vec3::new(14.118, 36.718, 0.0).relative_to(&planes::PLAYFIELD));
}
