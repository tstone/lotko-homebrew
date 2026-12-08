use frontbox_core::prelude::Resources;
use frontbox_scene::{Completes, PlayableScene, Scene, SceneLayer, sound_length};

use crate::steward::StewardGenerator;
use crate::systems::dmd::ANNOUNCEMENT_DMD_LAYER;

/// The Steward saying a line, as a scene: it slides out from the left of the DMD, says the line with its slit
/// following its voice, and slides back once it's said it (design/art/flavor.md, The Steward). The queue of lines plays
/// it once the chime before the line has played (`CalloutRequest::scene`).
///
/// The higher the player has got up the city, the worse the Steward holds together: from tier 2 its voice drops out
/// here and there, more often and deeper the higher they are, and it looks more of a foe.
pub struct SpeakingScene;

impl SpeakingScene {
  /// Seconds the Steward takes to slide out or back
  const SLIDE: f32 = 0.2;

  /// Where the middle of its image stops once it's out: its body against the DMD's left edge, so it covers little of
  /// what's behind it, and the cables on its left run off the edge as if it's plugged in there
  const OUT_X: f32 = 10.0;

  /// Seconds after it's said the last word that it starts to slide back
  const LINGER: f32 = 0.15;

  /// The scene of the Steward saying `keys`, one after another, as one line. Each is the name of a line in the
  /// `callouts` folder (`Callout::key`). `route_step` is how far up the city the player has got, from 0 for tier 1 to
  /// 5 for the finale. The error says why it couldn't be made, such as a line that couldn't be read.
  pub fn new(
    resources: &Resources,
    keys: &[&str],
    route_step: usize,
  ) -> Result<PlayableScene<Completes>, String> {
    let breakdown = Breakdown::at(route_step);
    let mut voices = Vec::new();
    let mut at = Self::SLIDE;
    for (index, key) in keys.iter().enumerate() {
      let sound = format!("callouts/{key}.mp3");
      let length = sound_length(resources, &sound).map_err(|error| error.to_string())?;
      // the slit follows the first, by its name
      let name = match index {
        0 => "Voice".to_string(),
        _ => format!("Voice {}", index + 1),
      };
      voices.push(format!(
        r#"Sound(name: "{name}", sound: "{sound}", start: {at}, volume: {volume}, callout: true),"#,
        volume = breakdown.volume(),
      ));
      at += length;
    }
    let leaves = at + Self::LINGER;
    let duration = leaves + Self::SLIDE;
    // out from the left with its middle at `OUT_X`, and back
    let slide = format!(
      "Keyframes(keys: [(at: 0.0, value: (-16.0, 16.0)), (at: {out}, value: ({x}, 16.0), curve: EaseOut), \
       (at: {leaves}, value: ({x}, 16.0)), (at: {duration}, value: (-16.0, 16.0), curve: EaseIn)], cycle: Once)",
      out = Self::SLIDE,
      x = Self::OUT_X,
    );
    // the voice's dropouts: a noise that's mostly high with short dips, as many a second as the breakdown has
    let dips = (duration * breakdown.dips_a_second).ceil().max(1.0) as usize;
    let seed: u32 = keys.iter().flat_map(|key| key.bytes()).map(u32::from).sum();
    let source = format!(
      r#"Scene(
        version: 2,
        modulators: {{
          "Dropouts": (waveform: (attack: Reflect(Compose(Noise({dips}, {seed}), EaseIn))), rate: 1.0),
        }},
        timing: (duration: {duration}, cycle: Once),
        layers: [
          Display(display: "Dmd", layer: (
            name: "Steward",
            fill: (base: External(
              generator: "{generator}",
              settings: {{
                "speech": ExternalEnvelope(
                  source: Sound(layer: "Voice"),
                  spread: Float(0.0, 1.0),
                  attack: 0.02,
                  release: 0.12,
                ),
                "menace": Fixed({menace}),
              }},
              size: Native,
            )),
            region: (transform: [Translate({slide})], base: Rect(width: Fixed(32.0), height: Fixed(32.0))),
          )),
          // the speaker rings pulse red with the voice, over everything on them but a tilt warning
          // (src/systems/speaker_rings.rs)
          Lights(
            lights: Tag("Speaker"),
            z: 9,
            surface: Sequence,
            layer: (
              name: "Speakers",
              fill: (
                base: Solid(Fixed(255, 0, 0, 255)),
                adjust: [
                  Opacity(ExternalEnvelope(
                    source: Sound(layer: "Voice"),
                    spread: Float(0.0, 1.0),
                    attack: 0.02,
                    release: 0.12,
                  )),
                ],
              ),
            ),
          ),
          {voices}
        ],
      )"#,
      generator = StewardGenerator::NAME,
      menace = breakdown.menace,
      voices = voices.join("\n"),
    );
    let mut scene = Scene::load(&source).map_err(|error| error.to_string())?;
    for layer in scene.layers.iter_mut().filter_map(SceneLayer::as_display_mut) {
      layer.z = ANNOUNCEMENT_DMD_LAYER;
    }
    let scene = scene.with_assets(resources).map_err(|error| error.to_string())?;
    PlayableScene::completing(scene).map_err(|error| error.to_string())
  }
}

/// How badly the Steward holds together at a step of the route
#[derive(Debug, Clone, Copy, PartialEq)]
struct Breakdown {
  /// How far its voice drops in a dropout, from 0 (it doesn't) to 1 (to silence)
  dropout: f32,
  /// Dropouts a second, roughly
  dips_a_second: f32,
  /// How much of a foe it looks (`StewardGenerator`'s `menace`)
  menace: f32,
}

impl Breakdown {
  /// At `route_step`, from 0 for tier 1 to 5 for the finale: whole through tier 1 and gate 1, then breaking down a little
  /// in tier 2 and more with each step after
  fn at(route_step: usize) -> Self {
    const STEPS: [Breakdown; 6] = [
      // tier 1
      Breakdown { dropout: 0.0, dips_a_second: 0.0, menace: 0.0 },
      // gate 1
      Breakdown { dropout: 0.0, dips_a_second: 0.0, menace: 0.1 },
      // tier 2
      Breakdown { dropout: 0.5, dips_a_second: 1.2, menace: 0.3 },
      // tier 3
      Breakdown { dropout: 0.8, dips_a_second: 2.5, menace: 0.55 },
      // gate 2
      Breakdown { dropout: 0.9, dips_a_second: 3.5, menace: 0.75 },
      // the finale
      Breakdown { dropout: 1.0, dips_a_second: 4.5, menace: 1.0 },
    ];
    STEPS[route_step.min(STEPS.len() - 1)]
  }

  /// The voice's volume, in a scene: as recorded, or dropping out with the scene's "Dropouts" modulator
  fn volume(&self) -> String {
    match self.dropout > 0.0 {
      true => format!(
        r#"Modulated(modulator: "Dropouts", spread: Float({}, 1.0), phase: Fixed(0.0))"#,
        1.0 - self.dropout
      ),
      false => "Fixed(1.0)".to_string(),
    }
  }
}

#[cfg(test)]
mod tests {
  use std::sync::Arc;

  use frontbox_gfx::scene::Prop;
  use frontbox_scene::ImageGenerators;

  use super::*;

  fn resources() -> Resources {
    let mut resources = Resources::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src/assets"));
    resources.add::<ImageGenerators>(StewardGenerator::NAME, Arc::new(StewardGenerator));
    resources
  }

  /// The scene's voices: each one's start and whether its volume moves
  fn voices(scene: &PlayableScene<Completes>) -> Vec<(f32, bool)> {
    scene
      .scene()
      .layers
      .iter()
      .filter_map(SceneLayer::as_sound)
      .map(|voice| {
        assert!(voice.callout, "{} is a voice", voice.sound);
        (voice.start, !matches!(voice.volume, Prop::Fixed(_)))
      })
      .collect()
  }

  #[test]
  fn it_slides_out_says_the_line_and_slides_back() {
    let line = "all-systems-within-operational-tolerance";
    let scene = SpeakingScene::new(&resources(), &[line], 0).unwrap();
    let length = sound_length(&resources(), &format!("callouts/{line}.mp3")).unwrap();
    let expected = SpeakingScene::SLIDE + length + SpeakingScene::LINGER + SpeakingScene::SLIDE;
    assert!((scene.length().as_secs_f32() - expected).abs() < 0.01);
    assert_eq!(voices(&scene), [(SpeakingScene::SLIDE, false)]);
  }

  #[test]
  fn several_lines_are_said_one_after_another() {
    let lines = ["generic/four", "generic/of", "generic/six"];
    let scene = SpeakingScene::new(&resources(), &lines, 0).unwrap();
    let starts: Vec<f32> = voices(&scene).into_iter().map(|(start, _)| start).collect();
    assert_eq!(starts.len(), 3);
    assert!(starts.windows(2).all(|pair| pair[1] > pair[0]), "{starts:?}");
  }

  #[test]
  fn its_voice_drops_out_from_tier_2() {
    let line = ["growth-contained"];
    let at = |step| voices(&SpeakingScene::new(&resources(), &line, step).unwrap())[0].1;
    assert!(!at(0) && !at(1), "whole through tier 1 and gate 1");
    assert!(at(2) && at(5));
  }

  #[test]
  fn it_breaks_down_more_with_each_step_up_the_city() {
    for step in 2..5 {
      let (lower, higher) = (Breakdown::at(step), Breakdown::at(step + 1));
      assert!(higher.dropout > lower.dropout && higher.dips_a_second > lower.dips_a_second);
    }
    assert_eq!(Breakdown::at(9), Breakdown::at(5));
  }

  #[test]
  fn a_line_that_isnt_there_is_an_error() {
    assert!(SpeakingScene::new(&resources(), &["not-a-line"], 0).is_err());
  }
}
