//! Draws DMD screens into a PNG, for looking at a layout without the machine. Runs as a test that does nothing unless
//! `DMD_PREVIEW` names a folder to write `dmd.png` to:
//!
//! ```sh
//! DMD_PREVIEW=/tmp cargo test dmd::preview
//! ```

use std::sync::{Arc, Mutex};

use frontbox_core::prelude::*;
use frontbox_display::prelude::*;
use frontbox_display::{DeviceOutput, DisplayDevice, DisplayMirror, DisplaySize};
use frontbox_gfx::scene::Value;
use image::{Rgb, RgbImage};

use crate::systems::dmd::{DMD, DMD_HEIGHT, DMD_WIDTH};

/// A scene on the DMD at `z`, with `variables`. `scene` is its name in the content folder, or its text.
pub struct Shown {
  pub scene: String,
  pub z: i8,
  pub variables: Vec<(String, Value)>,
}

/// One screen of the sheet: `shown` played for `at` seconds
pub struct Shot {
  pub shown: Vec<Shown>,
  pub at: f32,
}

/// The resources lotko runs with: its content folder, frontbox's bundle and its generators
pub fn resources() -> Resources {
  let mut resources = Resources::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src/assets"));
  crate::add_resources(&mut resources);
  resources
}

/// Each shot drawn, one under the other, enlarged `scale` times with a gap between
pub fn sheet(shots: &[Shot], scale: u32) -> RgbImage {
  const GAP: u32 = 2;
  let row = DMD_HEIGHT + GAP;
  let mut sheet = RgbImage::from_pixel(
    DMD_WIDTH * scale,
    (row * shots.len() as u32) * scale,
    Rgb([40, 40, 48]),
  );
  for (index, shot) in shots.iter().enumerate() {
    let frame = draw(shot);
    for (at, pixel) in frame.iter().enumerate() {
      let (x, y) = (at as u32 % DMD_WIDTH, at as u32 / DMD_WIDTH);
      for dy in 0..scale {
        for dx in 0..scale {
          // a thin dark line between dots, as a DMD's pitch shows them
          let edge = scale > 3 && (dx == scale - 1 || dy == scale - 1);
          let Rgb([r, g, b]) = *pixel;
          let color = if edge {
            Rgb([r / 4, g / 4, b / 4])
          } else {
            *pixel
          };
          sheet.put_pixel(x * scale + dx, (y + index as u32 * row) * scale + dy, color);
        }
      }
    }
  }
  sheet
}

fn draw(shot: &Shot) -> Vec<Rgb<u8>> {
  let frames = Arc::new(Mutex::new(Vec::new()));
  let mut context = TestContext::default();
  context.set_resources(resources());
  context.insert_system(SceneSystem::new());
  context.insert_system(
    DisplaySystem::new()
      .display(DisplayDefinition::new(DMD, Device).mirror(Recorder(frames.clone()))),
  );
  let ctx = context.sys_ctx();
  ctx
    .systems
    .with::<DisplaySystem, _>(|displays| displays.on_spawn(&ctx));

  for shown in &shot.shown {
    let opened = match shown.scene.starts_with("Scene(") {
      true => Scene::load(&shown.scene)
        .map_err(|error| error.to_string())
        .and_then(|scene| {
          scene
            .with_assets(&ctx.resources)
            .map_err(|error| error.to_string())
        }),
      false => Scene::open(&ctx.resources, &shown.scene).map_err(|error| error.to_string()),
    };
    let mut scene = opened.unwrap_or_else(|error| panic!("{}: {error}", shown.scene));
    for layer in scene
      .layers
      .iter_mut()
      .filter_map(SceneLayer::as_display_mut)
    {
      layer.z = shown.z;
    }
    let scene = shown
      .variables
      .iter()
      .fold(PlayableScene::new(scene), |scene, (name, value)| {
        scene.variable(name.clone(), value.clone())
      });
    ctx
      .systems
      .with::<SceneSystem, _>(|scenes| scenes.start(1, &scene));
  }
  // in steps, as the machine moves scenes along
  let step = Duration::from_millis(67);
  let mut time = Duration::ZERO;
  while time.as_secs_f32() < shot.at {
    let delta = step.min(Duration::from_secs_f32(shot.at) - time);
    ctx
      .systems
      .with::<SceneSystem, _>(|scenes| scenes.on_tick(delta, &ctx));
    time += delta;
  }
  ctx
    .systems
    .with::<DisplaySystem, _>(|displays| displays.on_render(&ctx));
  frames.lock().unwrap().last().cloned().unwrap_or_default()
}

struct Device;

impl DisplayDevice for Device {
  fn size(&self) -> DisplaySize {
    DisplaySize {
      width: DMD_WIDTH,
      height: DMD_HEIGHT,
    }
  }

  fn open(&mut self) -> Result<(), String> {
    Ok(())
  }

  fn write(&mut self, _frame: &[Rgb<u8>], _output: &DeviceOutput) -> Result<(), String> {
    Ok(())
  }
}

/// Keeps each frame it's shown
struct Recorder(Arc<Mutex<Vec<Vec<Rgb<u8>>>>>);

impl DisplayMirror for Recorder {
  fn attach(&mut self, _display: &str, _size: DisplaySize) {}

  fn show(&mut self, frame: &[Rgb<u8>]) {
    self.0.lock().unwrap().push(frame.to_vec());
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn shown(scene: &str, z: i8, variables: &[(&str, Value)]) -> Shown {
    Shown {
      scene: scene.into(),
      z,
      variables: variables
        .iter()
        .map(|(name, value)| (name.to_string(), value.clone()))
        .collect(),
    }
  }

  /// Pips named `prefix_1` on, the first `lit` of `count` in `color` and the rest dim
  fn pips(prefix: &str, count: usize, lit: usize, color: &str) -> Vec<(String, Value)> {
    (1..=count)
      .map(|n| {
        let value = if n <= lit { color } else { "dim" };
        (format!("{prefix}_{n}"), Value::named(value))
      })
      .collect()
  }

  fn with(mut shown: Shown, variables: Vec<(String, Value)>) -> Shown {
    shown.variables.extend(variables);
    shown
  }

  #[test]
  fn preview() {
    let Ok(directory) = std::env::var("DMD_PREVIEW") else {
      return;
    };
    let points = |score: i64, players: i64| {
      let mut variables = vec![
        ("score", Value::Int(score)),
        ("player", Value::Int(1)),
        ("ball", Value::Int(2)),
        ("score_1", Value::Int(score)),
      ];
      let visible = [
        "player_1_visible",
        "player_2_visible",
        "player_3_visible",
        "player_4_visible",
      ];
      for (index, name) in visible.into_iter().enumerate() {
        variables.push((name, Value::Bool(players > 1 && (index as i64) < players)));
      }
      shown("frontbox/128x32/points.scene", 0, &variables)
    };
    let roots = || {
      [
        pips("roots_1", 6, 4, "lit"),
        pips("roots_2", 6, 1, "lit"),
        pips("roots_3", 6, 6, "lit"),
      ]
      .concat()
    };
    let saves = || [pips("save_1", 8, 5, "grown"), pips("save_2", 8, 8, "saved")].concat();
    let strip = || {
      with(
        shown("dmd/status/strip.scene", 1, &[]),
        [roots(), saves()].concat(),
      )
    };
    let helix = |level: f32| {
      shown(
        "dmd/flavor/helix_vaults.scene",
        1,
        &[("vat_level", Value::Float(level))],
      )
    };
    let basins = shown(
      "dmd/flavor/meridian_basins.scene",
      1,
      &[
        ("basin_1", Value::Float(1.0)),
        ("basin_2", Value::Float(1.0)),
        ("basin_5", Value::Float(1.0)),
      ],
    );
    let page = |title: &str, line_1: &str, line_2: &str, page: &str| {
      let text = |text: &str| Value::Text(text.into());
      shown(
        "dmd/status/page.scene",
        2,
        &[
          ("title", text(title)),
          ("line_1", text(line_1)),
          ("line_2", text(line_2)),
          ("page", text(page)),
        ],
      )
    };
    let root_card = |growth: f32| {
      let mut variables = roots();
      variables.push(("root_growth".into(), Value::Float(growth)));
      with(shown("dmd/status/roots_card.scene", 1, &[]), variables)
    };
    let shots = [
      Shot {
        shown: vec![
          points(42_310_890, 1),
          shown(
            "dmd/turn_end_score.scene",
            3,
            &[
              ("label", Value::Text("PLAYER 1".into())),
              ("score", Value::Int(42_310_890)),
            ],
          ),
        ],
        at: 2.0,
      },
      Shot {
        shown: vec![shown("dmd/bonus.scene", 3, &[])],
        at: 0.0,
      },
      Shot {
        shown: vec![
          points(42_310_890, 1),
          strip(),
          shown(
            "dmd/flavor/halcyon_vents.scene",
            1,
            &[
              ("blade_1", Value::Float(20.0)),
              ("blade_2", Value::Float(140.0)),
              ("blade_3", Value::Float(260.0)),
            ],
          ),
        ],
        at: 0.0,
      },
      Shot {
        shown: vec![
          points(42_310_890, 1),
          strip(),
          shown(
            "dmd/flavor/halcyon_vents.scene",
            1,
            &[
              ("blade_1", Value::Float(75.0)),
              ("blade_2", Value::Float(195.0)),
              ("blade_3", Value::Float(315.0)),
              ("blade_1_visible", Value::Bool(false)),
              ("blade_1_broken", Value::Bool(true)),
              ("blade_3_visible", Value::Bool(false)),
              ("blade_3_broken", Value::Bool(true)),
            ],
          ),
        ],
        at: 0.0,
      },
      Shot {
        shown: vec![points(42_310_890, 1), strip(), root_card(0.3)],
        at: 0.15,
      },
      Shot {
        shown: vec![points(42_310_890, 1), strip(), root_card(0.3)],
        at: 1.0,
      },
      Shot {
        shown: vec![points(42_310_890, 1), strip(), root_card(0.65)],
        at: 1.0,
      },
      Shot {
        shown: vec![points(42_310_890, 1), strip(), root_card(1.0)],
        at: 1.0,
      },
      Shot {
        shown: vec![points(42_310_890, 1), strip()],
        at: 0.0,
      },
      Shot {
        shown: vec![points(1_234_567_890, 1), strip(), helix(0.6)],
        at: 1.0,
      },
      Shot {
        shown: vec![points(318_250_000, 1), strip(), basins],
        at: 1.0,
      },
      Shot {
        shown: vec![
          points(42_310_890, 1),
          strip(),
          shown("dmd/flavor/steward.scene", 1, &[]),
        ],
        at: 0.0,
      },
      Shot {
        shown: vec![
          points(42_310_890, 1),
          strip(),
          with(shown("dmd/status/roots_card.scene", 1, &[]), roots()),
        ],
        at: 0.5,
      },
      Shot {
        shown: vec![
          points(42_310_890, 1),
          strip(),
          with(shown("dmd/status/saves_card.scene", 1, &[]), saves()),
        ],
        at: 0.5,
      },
      Shot {
        shown: vec![points(42_310_890, 3), helix(0.3)],
        at: 1.0,
      },
      Shot {
        shown: vec![
          page("ROOTS", "GROUNDSWELL: 2 OF 3", "LASH ARMED", "1/2"),
          with(shown("dmd/status/roots_card.scene", 2, &[]), roots()),
        ],
        at: 0.5,
      },
      Shot {
        shown: vec![
          page("OUTLANE SAVES", "LEFT: 10 OF 18 HITS", "RIGHT: LIT", "2/2"),
          with(shown("dmd/status/saves_card.scene", 2, &[]), saves()),
        ],
        at: 0.5,
      },
    ];
    sheet(&shots, 6)
      .save(format!("{directory}/dmd.png"))
      .unwrap();
  }

  /// Each bundled font, writing a score at its design size in the score's 96 pixels
  #[test]
  fn fonts() {
    let Ok(directory) = std::env::var("DMD_FONTS") else {
      return;
    };
    let fonts = [
      "16bfZX",
      "5x5PixelFont",
      "ByteSize",
      "CorePixel",
      "DMDSmall",
      "ImpactBits",
      "LCDBlock",
      "ldcBlackRound",
      "Minimal4",
      "monobit",
      "MooseNooks",
      "NESCyrillic",
      "OwlsNInk",
      "SirClive",
      "TenFatGuys",
      "TimesNewPixel",
      "TinyPix",
      "TinyTim",
      "VSansSerif8bold",
      "Webslinger",
    ];
    let text = |font: &str, y: f32, text: &str| {
      format!(
        r#"Display(display: "Dmd", layer: (fill: (base: Solid(Fixed(0, 175, 231, 255))), region: (transform: [Translate(Fixed(80.0, {y}))], base: Text(text: Fixed("{text}"), font: "frontbox/fonts/{font}.ttf", size: Fixed(16.0), width: Fixed(96.0), height: Fixed(16.0), align: Right, vertical_align: Middle)))), Display(display: "Dmd", layer: (fill: (base: Solid(Fixed(252, 200, 0, 255))), region: (transform: [Translate(Fixed(16.0, {y}))], base: Text(text: Fixed("{font}"), font: "frontbox/fonts/5x5PixelFont.ttf", size: Fixed(16.0), width: Fixed(32.0), height: Fixed(16.0), align: Left, vertical_align: Middle))))"#
      )
    };
    let shots: Vec<Shot> = fonts
      .iter()
      .map(|font| Shot {
        shown: vec![Shown {
          scene: format!(
            "Scene(version: 2, layers: [{}, {}])",
            text(font, 8.0, "1,234,567,890"),
            text(font, 24.0, "42,310,890")
          ),
          z: 0,
          variables: vec![],
        }],
        at: 0.0,
      })
      .collect();
    sheet(&shots, 4)
      .save(format!("{directory}/fonts.png"))
      .unwrap();
  }
}
