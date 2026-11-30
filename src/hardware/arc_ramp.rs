use std::sync::LazyLock;

use frontbox_core::prelude::*;
use frontbox_pinball::ShotSystem;
use frontbox_pinball::tags::*;

use crate::hardware::colors;
use crate::hardware::more_tags;
use crate::hardware::planes;

hardware_defs! {
  pub RAMP_OPTO: SwitchDefinition = SwitchDefinition::new("arc_opto")
    .inverted()
    .debounce(Duration::from_millis(2))
    .tag(Playfield)
    .location(Vec3::new(7.607, 5.339, 1.5).relative_to(&planes::PLAYFIELD));

  /// detects when the ball has entered the arc subway
  pub SUBWAY_OPTO: SwitchDefinition = SwitchDefinition::new("arc_subway")
    .inverted()
    .tag(Playfield)
    .location(Vec3::new(1.703, 7.966, -1.75).relative_to(&planes::PLAYFIELD));

  pub SUBWAY_LEDS: LedDefinition = LedDefinition::multi("arc_subway").correction(&colors::FLEXIBLE_STRIPS)
    .locations(LedLayout::strip(11, Vec3::new(1.545, 15.809, -2.25), 76.0f32.to_radians(), 0.55).relative_to(&planes::PLAYFIELD))
    .tag(more_tags::ArcRamp)
    .tag(Playfield);

  /// Wired from the left end, by the subway, to the right end, as the port runs from the left flasher to the center one
  pub ARC_LEDS: LedDefinition = LedDefinition::multi("arc").correction(&colors::FLEXIBLE_STRIPS)
    .locations(LedLayout::arc(18, Vec3::new(4.072, 0.059, 0.0), 3.5, 180.0f32.to_radians(), 180.0f32.to_radians(), LedLayoutDirection::Clockwise).relative_to(&planes::ARC_RAMP))
    .tag(more_tags::ArcRamp)
    .tag(Playfield);

  pub HEX_LEDS: LedDefinition = LedDefinition::multi("arc_ramp_lane").correction(&colors::PCB_LEDS)
    .tag(Playfield)
    .tag(Insert)
    .tag(Lane)
    .locations(LedLayout::ring(6, Vec3::new(8.336, 10.633, 0.0), 0.5, 80.0f32.to_radians(), LedLayoutDirection::Clockwise).relative_to(&planes::PLAYFIELD))
    .locations([Vec3::new(8.336, 10.633, 0.0).relative_to(&planes::PLAYFIELD)]);
}

pub static HEX_CENTER_LED: LazyLock<LightQ> = LazyLock::new(|| HEX_LEDS.child(6).unwrap().q());

pub static HEX_LINE_LEDS: LazyLock<LightQ> = LazyLock::new(|| {
  LightQ::names(vec![
    HEX_LEDS.child(0).unwrap().name(),
    HEX_LEDS.child(6).unwrap().name(),
    HEX_LEDS.child(3).unwrap().name(),
  ])
});

pub static HEX_CIRCLE_LEDS: LazyLock<LightQ> = LazyLock::new(|| {
  LightQ::names(vec![
    HEX_LEDS.child(3).unwrap().name(),
    HEX_LEDS.child(2).unwrap().name(),
    HEX_LEDS.child(1).unwrap().name(),
    HEX_LEDS.child(0).unwrap().name(),
    HEX_LEDS.child(5).unwrap().name(),
    HEX_LEDS.child(4).unwrap().name(),
  ])
});

/// Names the arc ramp, for `ShotSystem<ArcRamp>` and its events
pub struct ArcRamp;

/// The ball can roll up the ramp and straight back down, crossing the opto twice. By the time the dedupe time is up,
/// it has either gone into the subway or dropped into the wireform.
pub fn system() -> ShotSystem<ArcRamp> {
  ShotSystem::new(RAMP_OPTO.name).dedupe_time(Duration::from_millis(1500))
}

/// Names the arc ramp's subway, for `ShotSystem<ArcSubway>` and its events
pub struct ArcSubway;

pub fn subway_system() -> ShotSystem<ArcSubway> {
  ShotSystem::new(SUBWAY_OPTO.name)
}
