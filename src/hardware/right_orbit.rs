use std::sync::LazyLock;

use frontbox_core::prelude::*;
use frontbox_pinball::ShotSystem;
use frontbox_pinball::tags::*;

use crate::hardware::colors;
use crate::hardware::more_tags::*;
use crate::hardware::planes;

const NAME: &'static str = "r_orbit";

hardware_defs! {

  pub SWITCH: SwitchDefinition = SwitchDefinition::new(NAME)
    .debounce(Duration::from_millis(20))
    .tag(Playfield)
    .location(Vec3::new(15.572, 1.916, 1.0).relative_to(&planes::PLAYFIELD));

  pub HEX_LEDS: LedDefinition = LedDefinition::multi(NAME).correction(&colors::PCB_LEDS)
    .locations(LedLayout::ring(6, Vec3::new(18.031, 15.394, 0.0), 0.5, 42.0f32.to_radians(), LedLayoutDirection::Clockwise).relative_to(&planes::PLAYFIELD))
    .locations([Vec3::new(18.031, 15.394, 0.0).relative_to(&planes::PLAYFIELD)])
    .tag(Playfield)
    .tag(Insert)
    .tag(Hex)
    .tag(Lane);
}

pub static HEX_CENTER_LED: LazyLock<LightQ> = LazyLock::new(|| HEX_LEDS.child(6).unwrap().q());

pub static HEX_LINE_LEDS: LazyLock<LightQ> = LazyLock::new(|| {
  LightQ::names(vec![
    HEX_LEDS.child(5).unwrap().name(),
    HEX_LEDS.child(6).unwrap().name(),
    HEX_LEDS.child(2).unwrap().name(),
  ])
});

pub static HEX_CIRCLE_LEDS: LazyLock<LightQ> = LazyLock::new(|| {
  LightQ::names(vec![
    HEX_LEDS.child(2).unwrap().name(),
    HEX_LEDS.child(1).unwrap().name(),
    HEX_LEDS.child(0).unwrap().name(),
    HEX_LEDS.child(5).unwrap().name(),
    HEX_LEDS.child(4).unwrap().name(),
    HEX_LEDS.child(3).unwrap().name(),
  ])
});

/// Names the right orbit, for `ShotSystem<RightOrbit>` and its events
pub struct RightOrbit;

pub fn system() -> ShotSystem<RightOrbit> {
  ShotSystem::new(SWITCH.name).dedupe_time(Duration::from_millis(250))
}
