use frontbox_core::prelude::*;
use frontbox_pinball::ShotSystem;
use frontbox_pinball::tags::*;

use crate::hardware::colors;
use crate::hardware::more_tags::*;
use crate::hardware::planes;

hardware_defs! {
  pub TARGET_SWITCH: SwitchDefinition = SwitchDefinition::new("cap_ball_target")
    .tag(Playfield)
    .location(Vec3::new(10.311, 6.034, 0.0).relative_to(&planes::PLAYFIELD));

  pub REST_SWITCH: SwitchDefinition = SwitchDefinition::new("cap_ball_rest")
    .initially_closed()
    .debounce(Duration::from_millis(50))
    .tag(DoesNotCancelSkillshot)
    .location(Vec3::new(10.304, 8.47, 0.0).relative_to(&planes::PLAYFIELD));

  pub LEFT_BOLT: LedDefinition = LedDefinition::single("l_cap_ball_bolt")
    .correction(&colors::FAST_SINGLES)
    .tag(Bolt)
    .tag(Insert)
    .tag(Playfield)
    .location(Vec3::new(9.724, 11.797, 0.0).relative_to(&planes::PLAYFIELD));

  pub RIGHT_BOLT: LedDefinition = LedDefinition::single("r_cap_ball_bolt")
    .correction(&colors::FAST_SINGLES)
    .tag(Bolt)
    .tag(Insert)
    .tag(Playfield)
    .location(Vec3::new(10.509, 12.933, 0.0).relative_to(&planes::PLAYFIELD));
}

/// Names the captive ball's target, for `ShotSystem<CaptiveBall>` and its events
pub struct CaptiveBall;

pub fn system() -> ShotSystem<CaptiveBall> {
  ShotSystem::new(TARGET_SWITCH.name).dedupe_time(Duration::from_millis(250))
}
