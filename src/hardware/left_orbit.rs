use std::sync::LazyLock;

use frontbox_core::prelude::*;
use frontbox_pinball::ShotSystem;
use frontbox_pinball::tags::*;

use crate::hardware::center_orbit;
use crate::hardware::colors;
use crate::hardware::more_tags::*;
use crate::hardware::planes;

const NAME: &'static str = "l_orbit";

hardware_defs! {
  pub SWITCH: SwitchDefinition = SwitchDefinition::new(NAME)
    .debounce(Duration::from_millis(20))
    .tag(Playfield)
    .location(Vec3::new(1.486, 14.724, 1.0).relative_to(&planes::PLAYFIELD));

  pub UPPER_SWITCH: SwitchDefinition = SwitchDefinition::new("l_orbit_upper")
    .tag(Playfield)
    .location(Vec3::new(15.015, 3.959, 0.0).relative_to(&planes::PLAYFIELD));

  pub HEX_LEDS: LedDefinition = LedDefinition::multi(NAME).correction(&colors::PCB_LEDS)
    .locations(LedLayout::ring(6, Vec3::new(3.507, 25.016, 0.0), 0.5, 190.0f32.to_radians(), LedLayoutDirection::Clockwise).relative_to(&planes::PLAYFIELD))
    .locations([Vec3::new(3.507, 25.016, 0.0).relative_to(&planes::PLAYFIELD)])
    .tag(Playfield)
    .tag(Insert)
    .tag(Hex)
    .tag(Lane);
}

pub static HEX_CENTER_LED: LazyLock<LightQ> = LazyLock::new(|| HEX_LEDS.child(6).unwrap().q());

pub static HEX_LINE_LEDS: LazyLock<LightQ> = LazyLock::new(|| {
  LightQ::names(vec![
    HEX_LEDS.child(2).unwrap().name(),
    HEX_LEDS.child(6).unwrap().name(),
    HEX_LEDS.child(5).unwrap().name(),
  ])
});

pub static HEX_CIRCLE_LEDS: LazyLock<LightQ> = LazyLock::new(|| {
  LightQ::names(vec![
    HEX_LEDS.child(5).unwrap().name(),
    HEX_LEDS.child(4).unwrap().name(),
    HEX_LEDS.child(3).unwrap().name(),
    HEX_LEDS.child(2).unwrap().name(),
    HEX_LEDS.child(1).unwrap().name(),
    HEX_LEDS.child(0).unwrap().name(),
  ])
});

/// Names the left orbit, for `ShotSystem<LeftOrbit>` and its events
pub struct LeftOrbit;

/// The center orbit feeds the left orbit from behind, so a ball crossing the left orbit's switch just after the center
/// orbit's is that ball coming through, not a left orbit shot
pub fn system() -> ShotSystem<LeftOrbit> {
  ShotSystem::new(SWITCH.name)
    .dedupe_time(Duration::from_millis(250))
    .back_entrance_switch(center_orbit::SWITCH.name, Duration::from_millis(800))
}
