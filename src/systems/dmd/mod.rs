mod dmd_quest_status_system;
mod dmd_screen;
mod dmd_status_pages_system;
mod flavor_panel;
#[cfg(test)]
pub mod preview;
mod quest_cards;
mod track_credit_system;
mod turn_end_score_system;

pub use dmd_quest_status_system::*;
pub use dmd_screen::*;
pub use dmd_status_pages_system::*;
pub use flavor_panel::*;
pub use track_credit_system::*;
pub use turn_end_score_system::*;

use frontbox_core::prelude::*;
use frontbox_scene::prelude::*;
use frontbox_scene::{Images, Scenes};

use crate::systems::game::PlaceScene;

/// The DMD layer for the attract mode and game score screens
pub const BASE_DMD_LAYER: i8 = 0;

/// The DMD layer for the flavor panel at the left of the score, and the quest strip along its bottom
pub const FLAVOR_DMD_LAYER: i8 = 1;

/// The DMD layer for the track playing, shown over the quest strip when the music changes
pub const NOW_PLAYING_DMD_LAYER: i8 = 2;

/// The DMD layer for the status pages a held flipper shows, over the whole score screen
pub const STATUS_PAGES_DMD_LAYER: i8 = 3;

/// The DMD layer for the end-of-turn screens, above the game score
pub const TURN_END_DMD_LAYER: i8 = 4;

/// The DMD layer for announcements during a game (tilt, extra ball, a mode's intro), above the end-of-turn screens
pub const ANNOUNCEMENT_DMD_LAYER: i8 = 5;

/// The DMD layer for the mode select menu, above everything else during play
pub const MENU_DMD_LAYER: i8 = 6;

/// The DMD layer for the mode select menu's countdown, over its pages as they turn
pub const MENU_COUNTDOWN_DMD_LAYER: i8 = 7;

/// The DMD layer for initials entry when a game ends, above whatever the game left up
pub const INITIALS_ENTRY_DMD_LAYER: i8 = 8;

/// The scene `name` from the app's resources, with its display layers at `z` and `variables` set. `None`, and logged,
/// when it doesn't open.
pub fn dmd_scene(
  resources: &Resources,
  name: &str,
  z: i8,
  variables: Vec<(String, Value)>,
) -> Option<PlayableScene> {
  let mut scene = match Scene::open(resources, name) {
    Ok(scene) => scene,
    Err(error) => {
      log::error!("Couldn't open {name}: {error}");
      return None;
    }
  };
  for layer in scene
    .layers
    .iter_mut()
    .filter_map(SceneLayer::as_display_mut)
  {
    layer.z = z;
  }
  let scene = variables
    .into_iter()
    .fold(PlayableScene::new(scene), |scene, (name, value)| {
      scene.variable(name, value)
    });
  Some(scene)
}

/// [`dmd_scene`] for a scene that plays through and completes. `None`, and logged, when it doesn't open or doesn't
/// complete.
pub fn completing_dmd_scene(
  resources: &Resources,
  name: &str,
  z: i8,
) -> Option<PlayableScene<Completes>> {
  let scene = dmd_scene(resources, name, z, vec![])?;
  PlayableScene::completing(scene.scene().clone())
    .inspect_err(|error| log::error!("{name} can't be played: {error}"))
    .ok()
}

/// A place's scene (see [`PlaceScene`]) through once, with its display layers at `z`. Until its plate is made, only its
/// lights and sounds play, so a place lights the playfield before it has its art. `None`, and logged, when it doesn't
/// open or doesn't complete.
pub fn place_scene(
  resources: &Resources,
  place: &PlaceScene,
  z: i8,
) -> Option<PlayableScene<Completes>> {
  let plate_made = place
    .plate_names()
    .iter()
    .any(|plate| resources.find::<Images>(plate).is_ok());
  if plate_made {
    return completing_dmd_scene(resources, &place.scene, z);
  }
  // read without its assets, as the plate it names isn't there
  let read = resources
    .get::<Scenes>(&place.scene)
    .map_err(|error| error.to_string())
    .and_then(|source| Scene::load(&source).map_err(|error| error.to_string()))
    .and_then(|mut scene| {
      scene.layers.retain(|layer| !matches!(layer, SceneLayer::Display(_)));
      scene.with_assets(resources).map_err(|error| error.to_string())
    });
  let scene = match read {
    Ok(scene) => scene,
    Err(error) => {
      log::error!("Couldn't open {}: {error}", place.scene);
      return None;
    }
  };
  PlayableScene::completing(scene)
    .inspect_err(|error| log::error!("{} can't be played: {error}", place.scene))
    .ok()
}

/// Plays only the display layers of a scene through once over everything during play, leaving out its lights and
/// sounds, such as an attract screen replayed as a game starts while the playfield's own lights carry on
pub fn play_display_layers(name: &str, ctx: &SystemContext) {
  let Some(scene) = completing_dmd_scene(&ctx.resources, name, ANNOUNCEMENT_DMD_LAYER) else {
    return;
  };
  let mut scene = Scene::clone(scene.scene());
  scene.layers.retain(|layer| matches!(layer, SceneLayer::Display(_)));
  match PlayableScene::completing(scene) {
    Ok(scene) => ctx.play_scene(&scene),
    Err(error) => log::error!("{name} can't be played: {error}"),
  }
}

/// Plays a DMD scene through once over everything during play, such as a plate as a multiball or a takeover starts
/// (see design/art/). Nothing plays if it doesn't open.
pub fn play_announcement(name: &str, ctx: &SystemContext) {
  if let Some(scene) = completing_dmd_scene(&ctx.resources, name, ANNOUNCEMENT_DMD_LAYER) {
    ctx.play_scene(&scene);
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  /// The jukebox's song scenes are lotko's own, under the bundled names, so they can light the playfield and speakers
  #[test]
  fn the_jukebox_song_scenes_light_the_playfield_and_speakers() {
    let mut resources = Resources::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src/assets"));
    frontbox_display::add_bundle(&mut resources);
    for name in ["beats", "equalizer", "pulse"] {
      let name = format!("frontbox/128x32/jukebox/{name}.scene");
      let scene = Scene::open(&resources, &name).unwrap();
      let planes: Vec<_> = scene
        .layers
        .iter()
        .filter_map(|layer| layer.as_lights()?.surface.plane())
        .collect();
      assert!(planes.contains(&"Playfield") && planes.contains(&"Backbox"), "{name}");
    }
  }

  #[test]
  fn the_extra_ball_leaderboard_and_tier_one_completion_scenes_open() {
    let mut resources = Resources::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src/assets"));
    frontbox_display::add_bundle(&mut resources);
    for name in [
      "dmd/extra_ball.scene",
      "dmd/drop_sweep.scene",
      "attract/leaderboard.scene",
      "frontbox/128x32/attract/leaderboard.scene",
      "leds/meridian_basins/completion.scene",
      "leds/cargo_quay/completion.scene",
    ] {
      Scene::open(&resources, name).unwrap();
    }
  }
}
