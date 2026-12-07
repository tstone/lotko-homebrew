use std::f32::consts::TAU;

use frontbox_core::prelude::{Vec2, Vec3};
use frontbox_gfx::prelude::{Rgba, RgbaImage};
use frontbox_gfx::scene::{GeneratorFrame, GeneratorSetting, ImageGenerator};

/// One of the Meridian Basins' growing trays, as the scene image generator `basin`
///
/// It's a shallow glass tray of water with a row of crops growing out of its rim, a grow light over them, and a chrome
/// pipe under it. The image is `width` by `height` pixels, and clear around the basin. The pipe runs the full width, so
/// basins side by side join into one line of plumbing. The water and the glass above it are see-through, so whatever a
/// scene puts behind the basin shows through, darkened.
///
/// `growth` is how grown the crops are, from 0 (empty pots) to 1 (full grown), and their white roots hang down into the
/// water as far as they've grown. `plants` is how many there are, spaced evenly along the tray, and every one is the
/// same: nothing grows here that the city didn't plan. `hue` is their color in degrees around the color wheel (0 red,
/// 100 the farm's pale green, 240 blue). `light` is how bright the grow light is, from 0 (off) to 1.
///
/// The crops sway, and a glint runs along the water. `variant` picks when: basins side by side each want their own, or
/// they sway in step. Everything that moves repeats every `period` seconds, so it loops without a jump in a scene whose
/// duration is a multiple of that.
///
/// A row of them with depth is a scene's to make, a layer for each basin: one set back is drawn smaller, with a lower
/// `width` and `height`, behind the others and dimmed with a `Brightness` adjust.
///
/// It's shaded in a few flat tones with hard edges between them, as a DMD shows those better than a gradient.
#[derive(Debug, Default)]
pub struct BasinGenerator;

impl BasinGenerator {
  /// The name scenes use it by
  pub const NAME: &'static str = "basin";

  const SETTINGS: &'static [GeneratorSetting] = &[
    GeneratorSetting::new("growth", 1.0).range(0.0, 1.0),
    GeneratorSetting::new("plants", 3.0).range(1.0, 8.0),
    GeneratorSetting::new("hue", 100.0).range(0.0, 360.0),
    GeneratorSetting::new("light", 1.0).range(0.0, 1.0),
    GeneratorSetting::new("width", 24.0).range(8.0, 64.0),
    GeneratorSetting::new("height", 24.0).range(12.0, 32.0),
    GeneratorSetting::new("variant", 0.0).range(0.0, 999.0),
    GeneratorSetting::new("period", 4.0).range(0.5, 60.0),
  ];

  /// Samples along each side of a pixel, which its color is the average of, for smooth edges
  const SAMPLES: u32 = 4;
}

impl ImageGenerator for BasinGenerator {
  fn settings(&self) -> &[GeneratorSetting] {
    Self::SETTINGS
  }

  fn is_animated(&self) -> bool {
    true
  }

  fn generate(&self, frame: &GeneratorFrame) -> RgbaImage {
    let basin = Basin::set_by(frame);
    RgbaImage::from_fn(basin.size.x as u32, basin.size.y as u32, |x, y| {
      let samples = Self::SAMPLES;
      // color is summed weighted by its alpha, so that a clear sample doesn't darken its pixel
      let (mut sum, mut alpha) = (Vec3::ZERO, 0.0);
      for i in 0..samples * samples {
        let within = Vec2::new((i % samples) as f32, (i / samples) as f32) + 0.5;
        let at = Vec2::new(x as f32, y as f32) + within / samples as f32;
        if let Some((color, opacity)) = basin.color(at) {
          sum += color * opacity;
          alpha += opacity;
        }
      }
      if alpha == 0.0 {
        return Rgba([0, 0, 0, 0]);
      }
      let color = (sum / alpha).clamp(Vec3::ZERO, Vec3::ONE) * 255.0;
      let alpha = alpha / (samples * samples) as f32 * 255.0;
      Rgba([
        color.x.round() as u8,
        color.y.round() as u8,
        color.z.round() as u8,
        alpha.round() as u8,
      ])
    })
  }
}

/// A basin as it's drawn for one image. Rows and columns are whole pixels from the image's top left, and a range of
/// them runs from its first up to, but not including, its last.
struct Basin {
  /// How big the image is, in whole pixels
  size: Vec2,
  /// How bright the grow light is, 0 to 1
  light: f32,
  /// The rows the light glows down over, under its bar
  glow: f32,
  /// The first row of the pipe, which runs to the bottom
  pipe: f32,
  /// The tray's top row, its metal rim
  rim: f32,
  /// The row under the tray's bottom glass, between it and the pipe
  bottom: f32,
  /// The water's top row
  surface: f32,
  /// The tray's first and last columns, its glass sides
  sides: (f32, f32),
  /// How far through the period it is, 0 to 1
  phase: f32,
  /// What sets its sway and glint apart from another basin's
  variant: f32,
  plants: Vec<Plant>,
  /// The tones of the crops, from their stems to the lit side of their leaves
  tones: [Vec3; 3],
}

impl Basin {
  /// How tall the light's bar is: its housing over the glowing strip
  const BAR: f32 = 2.0;

  fn set_by(frame: &GeneratorFrame) -> Self {
    let size = Vec2::new(
      frame.setting("width").round(),
      frame.setting("height").round(),
    );
    let pipe = size.y - if size.y >= 24.0 { 3.0 } else { 2.0 };
    let bottom = pipe - 1.0;
    let rim = bottom - (size.y * 0.3).round().clamp(4.0, 9.0);
    let surface = rim + if bottom - rim >= 5.0 { 2.0 } else { 1.0 };
    let sides = (1.0, size.x - 2.0);
    let variant = frame.setting("variant");
    let phase = (frame.time / frame.setting("period")).fract();
    let color = hue_color(frame.setting("hue"));
    let mut basin = Self {
      size,
      light: frame.setting("light"),
      glow: if size.y >= 20.0 { 2.0 } else { 1.0 },
      pipe,
      rim,
      bottom,
      surface,
      sides,
      phase,
      variant,
      plants: Vec::new(),
      tones: [color * 0.4, color * 0.58, color.lerp(Vec3::ONE, 0.3) * 0.95],
    };
    let count = frame.setting("plants").round().max(1.0);
    let spacing = (sides.1 - sides.0 - 1.0) / count;
    // the tallest they get, short of the light's glow
    let tallest = rim - Self::BAR - 1.0;
    let height = tallest * frame.setting("growth");
    basin.plants = (0..count as u32)
      .map(|index| {
        // on a pixel's middle, so that a stem is one sharp pixel wide
        let x = (sides.0 + 1.0 + (index as f32 + 0.5) * spacing).floor() + 0.5;
        let sway = 0.5 + 0.04 * height;
        let swaying = sway * (TAU * (phase + variant * 0.37 + index as f32 * 0.11)).sin();
        Plant::grown(
          Vec2::new(x, rim),
          height,
          spacing,
          swaying,
          (bottom - 1.0 - surface) * frame.setting("growth"),
        )
      })
      .collect();
    basin
  }

  /// Its color and how opaque it is at `at`, in pixels from the image's top left. `None` outside it.
  fn color(&self, at: Vec2) -> Option<(Vec3, f32)> {
    if !(0.0..self.size.x).contains(&at.x) || !(0.0..self.size.y).contains(&at.y) {
      return None;
    }
    let (row, column) = (at.y.floor(), at.x.floor());
    if row < Self::BAR {
      return self.light_color(row, column);
    }
    if row >= self.pipe {
      return Some(self.pipe_color(row, column));
    }
    if row >= self.bottom {
      // the tray stands on two brackets
      let brackets = [self.sides.0 + 2.0, self.sides.1 - 2.0];
      return brackets.contains(&column).then_some((METAL[1], 1.0));
    }
    if row >= self.rim {
      if column < self.sides.0 || column > self.sides.1 {
        return None;
      }
      return Some(self.tray_color(at, row, column));
    }
    if let Some(tone) = self.plants.iter().find_map(|plant| plant.tone(at)) {
      return Some((self.tones[tone], 1.0));
    }
    self.glow_color(row, column)
  }

  /// The grow light's bar, `row` 0 or 1 of it: a metal housing over a strip that glows as bright as the light is
  fn light_color(&self, row: f32, column: f32) -> Option<(Vec3, f32)> {
    let inset = (self.size.x * 0.1).round().max(1.0);
    if column < inset || column >= self.size.x - inset {
      return None;
    }
    Some(if row < 1.0 {
      (METAL[1], 1.0)
    } else {
      (SEAM.lerp(LIGHT, self.light), 1.0)
    })
  }

  /// The light falling from the bar, wider and fainter the further down it is
  fn glow_color(&self, row: f32, column: f32) -> Option<(Vec3, f32)> {
    let down = row - Self::BAR;
    if self.light <= 0.0 || down >= self.glow {
      return None;
    }
    let inset = (self.size.x * 0.1).round().max(1.0) - 1.0 - down;
    if column < inset || column >= self.size.x - inset {
      return None;
    }
    Some((LIGHT, self.light * if down < 1.0 { 0.3 } else { 0.15 }))
  }

  /// The pipe, round like a tube, with a coupling at each end where it joins the next basin's
  fn pipe_color(&self, row: f32, column: f32) -> (Vec3, f32) {
    if column < 1.0 || column >= self.size.x - 1.0 {
      return (SEAM, 1.0);
    }
    let tones: &[Vec3] = if self.size.y - self.pipe >= 3.0 {
      &[METAL[3], METAL[1], METAL[0]]
    } else {
      &[METAL[2], METAL[0]]
    };
    (tones[(row - self.pipe) as usize], 1.0)
  }

  /// The tray at `at`, which is in its `row` and `column`: a metal rim with a pot for each plant, glass sides and
  /// bottom, and the water inside with the roots in it
  fn tray_color(&self, at: Vec2, row: f32, column: f32) -> (Vec3, f32) {
    if row < self.rim + 1.0 {
      let pot = self.plants.iter().any(|plant| plant.has_pot_at(at.x));
      return (if pot { METAL[0] } else { METAL[2] }, 1.0);
    }
    if column < self.sides.0 + 1.0 {
      return (GLASS_LIT, 0.9);
    }
    if column >= self.sides.1 {
      return (GLASS_SHADED, 0.9);
    }
    if row >= self.bottom - 1.0 {
      return (GLASS_SHADED, 0.9);
    }
    let (color, opacity) = self.contents(at, row);
    // a streak of light runs down the front glass, at a slant
    let slant = (at.x - self.sides.0) + (at.y - self.rim);
    if (2.5..3.5).contains(&slant) {
      (color.lerp(Vec3::ONE, 0.35), opacity.max(0.6))
    } else {
      (color, opacity)
    }
  }

  /// What's in the tray at `at`, in its `row`: the roots, the water with a glint on its surface, or the air over it
  fn contents(&self, at: Vec2, row: f32) -> (Vec3, f32) {
    if row < self.surface {
      return (EMPTY, 0.5);
    }
    if self
      .plants
      .iter()
      .any(|plant| plant.has_root_at(at, self.surface))
    {
      return (WATER.lerp(ROOT, 0.7), 0.9);
    }
    if row < self.surface + 1.0 {
      // the glint is two pixels wide, and slides along the water
      let (left, right) = (self.sides.0 + 1.0, self.sides.1);
      let glint = left + (self.phase + self.variant * 0.29).fract() * (right - left);
      let near = (at.x - glint).abs() < 1.0 || (at.x - glint + right - left).abs() < 1.0;
      return (WATER.lerp(Vec3::ONE, if near { 0.75 } else { 0.4 }), 0.9);
    }
    (WATER, 0.8)
  }
}

/// One crop: a stem with pairs of leaves up it, smaller toward the top, and roots under it
struct Plant {
  /// Where its stem meets the tray's rim
  base: Vec2,
  /// How tall it stands over the rim
  height: f32,
  /// How far its top leans to the side, which a point on the stem does less of the lower it is
  sway: f32,
  /// How wide its pot is, to either side of its stem
  pot: f32,
  /// How deep its roots hang into the water
  roots: f32,
  leaves: Vec<Leaf>,
}

impl Plant {
  /// The most pairs of leaves one has, however tall
  const MOST_PAIRS: u32 = 5;

  /// One standing at `base`, `height` tall, with `spacing` to the next one and its top leaning `sway` to the side, and
  /// roots `roots` deep
  fn grown(base: Vec2, height: f32, spacing: f32, sway: f32, roots: f32) -> Self {
    let mut plant = Self {
      base,
      height,
      sway,
      pot: (spacing * 0.18).clamp(0.5, 1.5),
      roots,
      leaves: Vec::new(),
    };
    if height < 0.5 {
      return plant;
    }
    let longest = (spacing * 0.5).min(height * 0.55 + 1.0);
    let pairs = ((height / 3.0).round() as u32).clamp(1, Self::MOST_PAIRS);
    for pair in 0..pairs {
      // how far up the stem, 0 to 1
      let up = 0.3 + 0.55 * pair as f32 / (pairs - 1).max(1) as f32;
      let length = longest * (1.0 - 0.35 * up);
      // higher ones stand more upright
      let angle = (25.0 + 25.0 * up).to_radians();
      let from = plant.stem_at(up);
      for side in [-1.0, 1.0] {
        let along = Vec2::new(side * angle.cos(), -angle.sin());
        plant.leaves.push(Leaf {
          center: from + along * length / 2.0 + Vec2::X * plant.sway * up * 0.2,
          along,
          length: length / 2.0,
          width: (length * 0.22).max(0.6),
        });
      }
    }
    // a bud at the top, standing straight up
    plant.leaves.push(Leaf {
      center: plant.stem_at(1.0),
      along: Vec2::NEG_Y,
      length: (longest * 0.35).max(0.8),
      width: (longest * 0.25).max(0.6),
    });
    plant
  }

  /// The point on its stem `up` it, 0 at the base and 1 at the top
  fn stem_at(&self, up: f32) -> Vec2 {
    self.base + Vec2::new(self.sway * up * up, -self.height * up)
  }

  /// Which of a basin's tones it is at `at`: 0 its stem, 1 the shaded side of a leaf, and 2 the lit side. `None` off it.
  fn tone(&self, at: Vec2) -> Option<usize> {
    let up = (self.base.y - at.y) / self.height.max(0.01);
    if (0.0..1.0).contains(&up) && (at.x - self.stem_at(up).x).abs() < 0.5 {
      return Some(0);
    }
    self.leaves.iter().find_map(|leaf| leaf.tone(at))
  }

  fn has_pot_at(&self, x: f32) -> bool {
    (x - self.base.x).abs() < self.pot
  }

  /// Whether one of its roots is at `at`, under the water's `surface`. It has two, fine and a little wavy, either side
  /// of its stem.
  fn has_root_at(&self, at: Vec2, surface: f32) -> bool {
    if at.y >= surface + self.roots {
      return false;
    }
    [-1.0, 1.0].into_iter().any(|side: f32| {
      let wave = 0.3 * (TAU * (at.y * 0.2 + side * 0.25)).sin();
      (at.x - (self.base.x + side * self.pot * 0.6 + wave)).abs() < 0.3
    })
  }
}

/// A leaf, an ellipse
struct Leaf {
  center: Vec2,
  /// Which way it points from its stem, one long
  along: Vec2,
  /// Half of how long it is
  length: f32,
  /// Half of how wide it is
  width: f32,
}

impl Leaf {
  /// 1 on its shaded underside and 2 on its lit top, as a plant's tones are. `None` off it.
  fn tone(&self, at: Vec2) -> Option<usize> {
    let from = at - self.center;
    // across it, toward its top
    let up = if self.along.x <= 0.0 {
      Vec2::new(-self.along.y, self.along.x)
    } else {
      Vec2::new(self.along.y, -self.along.x)
    };
    let (u, v) = (
      from.dot(self.along) / self.length,
      from.dot(up) / self.width,
    );
    if u * u + v * v >= 1.0 {
      return None;
    }
    Some(if v > 0.0 { 2 } else { 1 })
  }
}

/// The dark line where two parts meet
const SEAM: Vec3 = Vec3::new(0.13, 0.14, 0.17);

/// The tones of silver metal, from in shadow to its highlight
const METAL: [Vec3; 4] = [
  Vec3::new(0.2, 0.22, 0.28),
  Vec3::new(0.38, 0.42, 0.5),
  Vec3::new(0.6, 0.64, 0.71),
  Vec3::new(0.93, 0.95, 1.0),
];

/// The grow light at its brightest, the farm's yellow
const LIGHT: Vec3 = Vec3::new(1.0, 0.86, 0.35);

/// The edge of the glass with the light on it
const GLASS_LIT: Vec3 = Vec3::new(0.62, 0.7, 0.8);

/// The edge of the glass away from the light
const GLASS_SHADED: Vec3 = Vec3::new(0.3, 0.35, 0.45);

/// What shows through the glass over the water, where nothing's behind it
const EMPTY: Vec3 = Vec3::new(0.03, 0.04, 0.06);

/// The water the crops grow in, a clear blue-green
const WATER: Vec3 = Vec3::new(0.06, 0.4, 0.46);

/// The crops' roots, a pale white
const ROOT: Vec3 = Vec3::new(0.85, 0.88, 0.78);

/// The brightest, purest color at `hue` degrees around the color wheel
fn hue_color(hue: f32) -> Vec3 {
  let channel = |offset: f32| {
    let at = (hue / 60.0 + offset).rem_euclid(6.0);
    (2.0 - (at - 3.0).abs()).clamp(0.0, 1.0)
  };
  Vec3::new(channel(3.0), channel(1.0), channel(5.0))
}

#[cfg(test)]
mod tests {
  use std::sync::Arc;

  use frontbox_core::prelude::Resources;
  use frontbox_scene::{ImageGenerators, Scene};

  use super::*;

  /// What a basin is set to, with every setting at its default
  #[derive(Clone, Copy)]
  struct Set {
    time: f32,
    growth: f32,
    plants: f32,
    hue: f32,
    light: f32,
    width: f32,
    height: f32,
    variant: f32,
    period: f32,
  }

  impl Default for Set {
    fn default() -> Self {
      Self {
        time: 0.0,
        growth: 1.0,
        plants: 3.0,
        hue: 100.0,
        light: 1.0,
        width: 24.0,
        height: 24.0,
        variant: 0.0,
        period: 4.0,
      }
    }
  }

  fn drawn(set: Set) -> RgbaImage {
    let values = [
      set.growth,
      set.plants,
      set.hue,
      set.light,
      set.width,
      set.height,
      set.variant,
      set.period,
    ];
    BasinGenerator.generate(&GeneratorFrame::new(
      set.time,
      0,
      0,
      BasinGenerator::SETTINGS,
      &values,
    ))
  }

  /// Whether any pixel in `rows` is drawn
  fn drawn_in(image: &RgbaImage, rows: std::ops::Range<u32>) -> bool {
    rows
      .into_iter()
      .any(|y| (0..image.width()).any(|x| image.get_pixel(x, y)[3] > 0))
  }

  // At the default size, the light's bar is rows 0 and 1 and glows over 2 and 3, the crops stand over the rim at row
  // 13, the water runs from row 15, the bottom glass is row 19, and the pipe is rows 21 to 23.

  #[test]
  fn its_as_big_as_its_set_to_be() {
    let image = drawn(Set::default());
    assert_eq!((image.width(), image.height()), (24, 24));
    let small = drawn(Set {
      width: 10.0,
      height: 14.0,
      ..Set::default()
    });
    assert_eq!((small.width(), small.height()), (10, 14));
  }

  #[test]
  fn the_pipe_runs_the_full_width_and_the_tray_doesnt() {
    let image = drawn(Set::default());
    assert_eq!(image.get_pixel(0, 22)[3], 255);
    assert_eq!(image.get_pixel(23, 22)[3], 255);
    assert_eq!(image.get_pixel(0, 16)[3], 0);
    assert_eq!(image.get_pixel(23, 16)[3], 0);
  }

  #[test]
  fn ungrown_its_pots_are_empty() {
    let empty = drawn(Set {
      growth: 0.0,
      ..Set::default()
    });
    assert!(!drawn_in(&empty, 4..13));
    // and there are no roots in the water, which is the same all along the tray but for its glint and glass streak
    let grown = drawn(Set::default());
    assert!(drawn_in(&grown, 4..13));
    assert_ne!(empty.get_pixel(12, 17), grown.get_pixel(12, 17));
  }

  #[test]
  fn its_hue_colors_the_crops_and_nothing_else() {
    let (green, blue) = (
      drawn(Set::default()),
      drawn(Set {
        hue: 240.0,
        ..Set::default()
      }),
    );
    // the middle plant's stem
    let [red, green_in, blue_in, _] = blue.get_pixel(12, 11).0;
    assert!(
      blue_in > green_in && blue_in > red,
      "{red} {green_in} {blue_in}"
    );
    // the light, the rim beside a pot, the water, and the pipe
    for (x, y) in [(12, 1), (9, 13), (5, 17), (12, 22)] {
      assert_eq!(green.get_pixel(x, y), blue.get_pixel(x, y), "at ({x}, {y})");
    }
  }

  #[test]
  fn the_grow_light_is_as_bright_as_its_set_to_be() {
    let off = drawn(Set {
      light: 0.0,
      ..Set::default()
    });
    let on = drawn(Set::default());
    assert!(on.get_pixel(12, 1)[0] > 200);
    assert!(off.get_pixel(12, 1)[0] < 60);
    // and off, it doesn't glow
    assert_eq!(off.get_pixel(1, 2)[3], 0);
    assert!(on.get_pixel(1, 2)[3] > 0);
  }

  #[test]
  fn it_moves_and_comes_back_around_each_period() {
    let at = |time: f32| {
      drawn(Set {
        time,
        ..Set::default()
      })
    };
    assert_ne!(at(0.0), at(1.0));
    assert_eq!(at(1.0), at(5.0));
  }

  #[test]
  fn a_variant_moves_its_own_way() {
    let other = drawn(Set {
      variant: 1.0,
      ..Set::default()
    });
    assert_ne!(drawn(Set::default()), other);
  }

  #[test]
  fn the_scenes_using_it_open() {
    let mut resources = Resources::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src/assets"));
    resources.add::<ImageGenerators>(BasinGenerator::NAME, Arc::new(BasinGenerator));
    // for the menu screen's font
    frontbox_display::add_bundle(&mut resources);
    Scene::open(&resources, "dmd/basin_test.scene").unwrap();
    Scene::open(&resources, "dmd/mode_select/meridian_basins.scene").unwrap();
    // which draws the menu screen inside it
    let prism = Scene::open(&resources, "dmd/prism_test.scene").unwrap();
    if let Ok(directory) = std::env::var("BASIN_PREVIEW") {
      use frontbox_gfx::scene::{NestedScene, Variables};
      let times = [1.0, 1.6, 1.65, 1.7, 1.75, 1.9];
      let mut sheet = RgbaImage::from_pixel(128, 34 * times.len() as u32, Rgba([40, 40, 40, 255]));
      for (row, time) in times.into_iter().enumerate() {
        let frame = prism.draw(128, 32, time, 0, &Variables::new(), None);
        image::imageops::overlay(&mut sheet, &frame, 0, 34 * row as i64);
      }
      let enlarged = image::imageops::resize(
        &sheet,
        sheet.width() * 6,
        sheet.height() * 6,
        image::imageops::FilterType::Nearest,
      );
      enlarged.save(format!("{directory}/prism.png")).unwrap();
    }
  }

  /// Writes basins to PNGs to look at, enlarged, when `BASIN_PREVIEW` names a directory to put them in
  #[test]
  fn preview() {
    let Ok(directory) = std::env::var("BASIN_PREVIEW") else {
      return;
    };
    const SCALE: u32 = 8;
    // (x, y, width, height, growth, plants, hue, light, brightness), as a scene might lay them out
    let basins = [
      (0, 0, 24.0, 24.0, 1.0, 3.0, 100.0, 1.0, 1.0),
      (26, 0, 24.0, 24.0, 0.5, 3.0, 100.0, 0.6, 1.0),
      (52, 0, 24.0, 24.0, 0.15, 3.0, 100.0, 0.0, 1.0),
      (78, 0, 32.0, 32.0, 1.0, 4.0, 125.0, 1.0, 1.0),
      (112, 4, 16.0, 18.0, 1.0, 2.0, 100.0, 1.0, 0.45),
      (0, 24, 10.0, 14.0, 1.0, 1.0, 125.0, 1.0, 1.0),
      (10, 24, 10.0, 14.0, 0.6, 1.0, 100.0, 1.0, 1.0),
      (20, 24, 10.0, 14.0, 0.0, 1.0, 100.0, 1.0, 1.0),
    ];
    let times = [0.0, 1.0, 2.0, 3.0];
    let row_height = 40;
    let mut sheet =
      RgbaImage::from_pixel(128, row_height * times.len() as u32, Rgba([8, 10, 16, 255]));
    for (row, time) in times.into_iter().enumerate() {
      for (index, (x, y, width, height, growth, plants, hue, light, brightness)) in
        basins.into_iter().enumerate()
      {
        let basin = drawn(Set {
          time,
          growth,
          plants,
          hue,
          light,
          width,
          height,
          variant: index as f32,
          ..Set::default()
        });
        for (basin_x, basin_y, pixel) in basin.enumerate_pixels() {
          let under = sheet.get_pixel_mut(x + basin_x, y + basin_y + row_height * row as u32);
          let alpha = pixel[3] as f32 / 255.0;
          for channel in 0..3 {
            let over = pixel[channel] as f32 * brightness;
            under[channel] = (over * alpha + under[channel] as f32 * (1.0 - alpha)).round() as u8;
          }
        }
      }
    }
    let enlarged = image::imageops::resize(
      &sheet,
      sheet.width() * SCALE,
      sheet.height() * SCALE,
      image::imageops::FilterType::Nearest,
    );
    enlarged.save(format!("{directory}/basins.png")).unwrap();
  }
}
