use frontbox_core::prelude::*;
use frontbox_lighting::prelude::*;
use frontbox_pinball::tags::*;

use crate::hardware::colors;
use crate::hardware::more_tags::*;
use crate::hardware::planes;

hardware_defs! {
  pub SOLARIUM_ATRIUMS: LedDefinition = LedDefinition::single("sol_atriums")
    .correction(&colors::FAST_SINGLES)
    .tag(Playfield)
    .tag(Insert)
    .tag(Circle)
    .tag(CityMap)
    .location(Vec3::new(8.851, 24.224, 0.0).relative_to(&planes::PLAYFIELD));

  pub SKYRAIL_STATION: LedDefinition = LedDefinition::single("skyrail")
    .correction(&colors::FAST_SINGLES)
    .tag(Playfield)
    .tag(Insert)
    .tag(Circle)
    .tag(CityMap)
    .location(Vec3::new(6.327, 27.505, 0.0).relative_to(&planes::PLAYFIELD));

  pub NIMBUS_PROMENADE: LedDefinition = LedDefinition::single("nim_prom")
    .correction(&colors::FAST_SINGLES)
    .tag(Playfield)
    .tag(Insert)
    .tag(Circle)
    .tag(CityMap)
    .location(Vec3::new(7.773, 29.201, 0.0).relative_to(&planes::PLAYFIELD));

  pub MERIDIAN_BASINS: LedDefinition = LedDefinition::single("meridian_basin")
    .correction(&colors::FAST_SINGLES)
    .tag(Playfield)
    .tag(Insert)
    .tag(Circle)
    .tag(CityMap)
    .location(Vec3::new(5.623, 31.04, 0.0).relative_to(&planes::PLAYFIELD));

  pub HYDRO_CORE: LedDefinition = LedDefinition::single("hydro_core")
    .correction(&colors::FAST_SINGLES)
    .tag(Playfield)
    .tag(Insert)
    .tag(Circle)
    .tag(CityMap)
    .location(Vec3::new(11.829, 31.639, 0.0).relative_to(&planes::PLAYFIELD));

  pub APEX_TERRACES: LedDefinition = LedDefinition::single("apex_terraces")
    .correction(&colors::FAST_SINGLES)
    .tag(Playfield)
    .tag(Insert)
    .tag(Circle)
    .tag(CityMap)
    .location(Vec3::new(12.311, 27.882, 0.0).relative_to(&planes::PLAYFIELD));

  pub SPORE_COUNT_BAR: LedDefinition = LedDefinition::multi("spore_count").correction(&colors::PCB_LEDS)
    .locations(LedLayout::strip(16, Vec3::new(10.891, 33.849, 0.0), 180.0f32.to_radians(), 0.25).relative_to(&planes::PLAYFIELD))
    .tag(Playfield)
    .tag(CityMap);
}

/// How many LEDs [`SPORE_COUNT_BAR`] has
const SPORE_COUNT_LEDS: f32 = 16.0;

/// Lights `progress`, from 0 to 1, of the spore count bar. The scene's shape is around the start of the bar, and to light
/// a number of LEDs its edge goes between the last of them and the next.
pub fn spore_count_scene(color: Rgba<u8>, progress: f32) -> PlayableScene {
  let lit = (progress * SPORE_COUNT_LEDS).round();
  scene!("spore_bar.scene").variable("color", color).variable(
    "width",
    (2.0 * (lit - 0.5) / (SPORE_COUNT_LEDS - 1.0)).max(0.0),
  )
}

/// Shows a mode's `progress`, from 0 to 1, on the spore count bar for a moment, over the charge it shows the rest of
/// the time (TODO.md, decision 3)
pub fn mode_progress_scene(color: Rgba<u8>, progress: f32) -> PlayableScene<Completes> {
  let lit = (progress * SPORE_COUNT_LEDS).round();
  completing_scene!("mode_progress.scene")
    .variable("color", color)
    .variable(
      "width",
      (2.0 * (lit - 0.5) / (SPORE_COUNT_LEDS - 1.0)).max(0.0),
    )
}
