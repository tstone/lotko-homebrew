use frontbox_core::prelude::{Vec2, Vec3};
use frontbox_gfx::prelude::{Rgba, RgbaImage};
use frontbox_gfx::scene::{GeneratorFrame, GeneratorSetting, ImageGenerator};

/// The Steward, as the scene image generator `steward`
///
/// It's the city's design language made into an object: a polished pillar with rounded ends, seen straight on, with a
/// silver ring around a vent in its top and one red slit from below the ring down to its base. Its shell is split into
/// panels, with a column of small red status lights on one and a vent grille on another, and cables and tubes run out
/// of its sides and off the image, wiring it into the city. The image is [`Self::WIDTH`] by [`Self::HEIGHT`] pixels,
/// sized for a DMD 32 pixels tall. The pillar and its cables have a black outline, so they stand out from whatever a
/// scene puts behind them, and the image is clear beyond that.
///
/// The red is what a scene moves. `speech` is how hard it's speaking, from 0 (silent) to 1: a scene has it follow the
/// loudness of the Steward's line with an external envelope, and the slit brightens and spills red over the shell
/// with every syllable. `idle` is how bright the slit is when it's silent. The top status light follows it too.
///
/// `menace` is how much of a foe it looks, from 0 (the servant it presents itself as) to 1: its white shell darkens
/// to gunmetal, the red it spills tightens around the slit, and the light on it moves from above to below.
///
/// It's shaded in a few flat tones with hard edges between them, as a DMD shows those better than a gradient.
///
/// Nothing about it changes with time: the same settings are the same image.
#[derive(Debug, Default)]
pub struct StewardGenerator;

impl StewardGenerator {
  /// The name scenes use it by
  pub const NAME: &'static str = "steward";

  /// How many pixels wide its image is
  pub const WIDTH: u32 = 32;

  /// How many pixels tall its image is
  pub const HEIGHT: u32 = 32;

  const SETTINGS: &'static [GeneratorSetting] = &[
    GeneratorSetting::new("speech", 0.0).range(0.0, 1.0),
    GeneratorSetting::new("idle", 0.3).range(0.0, 1.0),
    GeneratorSetting::new("menace", 0.0).range(0.0, 1.0),
  ];

  /// Samples along each side of a pixel, which its color is the average of, for smooth edges
  const SAMPLES: u32 = 4;
}

impl ImageGenerator for StewardGenerator {
  fn settings(&self) -> &[GeneratorSetting] {
    Self::SETTINGS
  }

  fn generate(&self, frame: &GeneratorFrame) -> RgbaImage {
    let idle = frame.setting("idle");
    let level = idle + (1.0 - idle) * frame.setting("speech");
    let pillar = Pillar::new(level, frame.setting("menace"));
    RgbaImage::from_fn(Self::WIDTH, Self::HEIGHT, |x, y| {
      let samples = Self::SAMPLES;
      let (mut sum, mut covered) = (Vec3::ZERO, 0.0);
      for i in 0..samples * samples {
        let within = Vec2::new((i % samples) as f32, (i / samples) as f32) + 0.5;
        let at = Vec2::new(x as f32, y as f32) + within / samples as f32;
        if let Some(color) = pillar.color(at).or_else(|| pillar.cable_color(at)) {
          sum += color;
          covered += 1.0;
        } else if Pillar::outside(at) < Pillar::OUTLINE || pillar.near_cable(at, Cable::OUTLINE) {
          // the outline adds black
          covered += 1.0;
        }
      }
      if covered == 0.0 {
        return Rgba([0, 0, 0, 0]);
      }
      let color = (sum / covered).clamp(Vec3::ZERO, Vec3::ONE) * 255.0;
      let alpha = covered / (samples * samples) as f32 * 255.0;
      Rgba([
        color.x.round() as u8,
        color.y.round() as u8,
        color.z.round() as u8,
        alpha.round() as u8,
      ])
    })
  }
}

/// The Steward as it's drawn for one image
struct Pillar {
  /// How bright its slit is, 0 to 1
  level: f32,
  /// How much of a foe it looks, 0 to 1
  menace: f32,
  /// Where the light falls from, toward the viewer
  light: Vec3,
  /// What runs out of its sides, behind it
  cables: Vec<Cable>,
}

impl Pillar {
  /// The x it's mirrored around
  const CENTER_X: f32 = 16.0;

  /// Half of how wide it is
  const HALF_WIDTH: f32 = 8.0;

  /// How wide the black line around it is
  const OUTLINE: f32 = 1.0;

  /// The y of its top and bottom
  const TOP: f32 = 1.2;
  const BOTTOM: f32 = 31.0;

  /// The radius its ends are rounded off with
  const CORNER: f32 = 3.2;

  /// The middle of the top's face, an ellipse seen nearly edge on
  const CAP: Vec2 = Vec2::new(Self::CENTER_X, 3.2);

  /// Half of how wide and tall the top's face is
  const CAP_RADII: Vec2 = Vec2::new(6.6, 1.4);

  /// Where the band around its top meets the shell, in the middle
  const BAND: f32 = 5.8;

  /// Where the seam around its waist is, in the middle. The side panels run from the band down to it.
  const WAIST: f32 = 20.6;

  /// How far out from the middle the side panels' seams are, on a pixel's middle so they stay sharp
  const PANEL_X: f32 = 4.5;

  /// The status lights, on the right panel, top first
  const LIGHTS: [Vec2; 3] = [
    Vec2::new(22.5, 10.5),
    Vec2::new(22.5, 12.5),
    Vec2::new(22.5, 14.5),
  ];

  /// The vent grille's slots, on the left below the waist: each one's y, and the x they run between
  const GRILLE: [f32; 3] = [24.4, 26.0, 27.6];
  const GRILLE_X: (f32, f32) = (10.2, 13.6);

  fn new(level: f32, menace: f32) -> Self {
    // from up and to the left, moving to below as it turns
    let light = Vec3::new(-0.5, -0.5, 0.7).lerp(Vec3::new(-0.2, 0.6, 0.7), menace);
    Self {
      level,
      menace,
      light: light.normalize(),
      // drawn in this order, so one earlier in the list is in front where two cross
      cables: vec![
        // a red wire out of the left, stepping down and off the side
        Cable::wire(
          &[Vec2::new(8.4, 13.0), Vec2::new(4.0, 13.0), Vec2::new(4.0, 17.5), Vec2::new(-1.0, 17.5)],
          CableKind::RedWire,
        ),
        // a dark wire beside it
        Cable::wire(
          &[Vec2::new(8.4, 15.0), Vec2::new(5.6, 15.0), Vec2::new(5.6, 19.5), Vec2::new(-1.0, 19.5)],
          CableKind::DarkWire,
        ),
        // a dark wire out of the right, down off the bottom
        Cable::wire(
          &[Vec2::new(23.6, 28.0), Vec2::new(26.0, 28.0), Vec2::new(26.0, 34.0)],
          CableKind::DarkWire,
        ),
        // a red wire beside it
        Cable::wire(
          &[Vec2::new(23.6, 24.5), Vec2::new(27.6, 24.5), Vec2::new(27.6, 34.0)],
          CableKind::RedWire,
        ),
        // a ribbed conduit out of the left, down off the bottom
        Cable::tube(
          [Vec2::new(8.4, 24.0), Vec2::new(4.0, 24.0), Vec2::new(2.6, 27.0), Vec2::new(2.6, 34.0)],
          1.25,
          CableKind::Conduit,
        ),
        // a hose out of the top of the left, drooping off the side
        Cable::tube(
          [Vec2::new(8.4, 8.5), Vec2::new(5.0, 8.5), Vec2::new(2.5, 9.0), Vec2::new(-1.5, 12.0)],
          1.0,
          CableKind::Hose,
        ),
        // a hose out of the right, down off the bottom
        Cable::tube(
          [Vec2::new(23.6, 17.5), Vec2::new(28.0, 17.5), Vec2::new(30.3, 20.0), Vec2::new(30.3, 34.0)],
          1.0,
          CableKind::Hose,
        ),
        // a ribbed conduit out of the top of the right, drooping off the side
        Cable::tube(
          [Vec2::new(23.6, 8.5), Vec2::new(27.5, 8.5), Vec2::new(30.0, 9.5), Vec2::new(33.5, 14.5)],
          1.1,
          CableKind::Conduit,
        ),
      ],
    }
  }

  /// Whether `at` is within `margin` of any of its cables' edges
  fn near_cable(&self, at: Vec2, margin: f32) -> bool {
    self
      .cables
      .iter()
      .any(|cable| cable.near(at, margin).is_some())
  }

  /// The color of the cable at `at`, the first that covers it. `None` where there's none.
  fn cable_color(&self, at: Vec2) -> Option<Vec3> {
    self.cables.iter().find_map(|cable| {
      let near = cable.near(at, 0.0)?;
      Some(cable.color(&near, |normal| self.lit(normal)))
    })
  }

  /// How far `at` is outside its outline, in pixels: 0 or less inside it
  fn outside(at: Vec2) -> f32 {
    // a rectangle with its corners rounded off
    let half = Vec2::new(Self::HALF_WIDTH, (Self::BOTTOM - Self::TOP) / 2.0) - Self::CORNER;
    let middle = Vec2::new(Self::CENTER_X, (Self::TOP + Self::BOTTOM) / 2.0);
    let beyond = ((at - middle).abs() - half).max(Vec2::ZERO);
    beyond.length() - Self::CORNER
  }

  /// Its color at `at`, in pixels from the image's top left. `None` outside it.
  fn color(&self, at: Vec2) -> Option<Vec3> {
    if Self::outside(at) > 0.0 {
      return None;
    }
    let across = (at.x - Self::CENTER_X) / Self::HALF_WIDTH;
    // how far into a rounded end it is, up (-1) or down (1), 0 along its straight side
    let end = if at.y < Self::TOP + Self::CORNER {
      (at.y - Self::TOP - Self::CORNER) / Self::CORNER
    } else if at.y > Self::BOTTOM - Self::CORNER {
      (at.y - Self::BOTTOM + Self::CORNER) / Self::CORNER
    } else {
      0.0
    };
    // facing across, and up or down where the ends round off
    let normal = Vec2::new(across, end * 0.8);

    let cap = (at - Self::CAP) / Self::CAP_RADII;
    if cap.length_squared() <= 1.0 {
      return Some(self.top(at, cap));
    }
    // the band curves with the shell, as the top's face does
    let band = Self::BAND + 0.8 * (1.0 - across * across).max(0.0).sqrt();
    if at.y < band - 0.3 {
      // the band's upper edge is chamfered, and catches the light as a bright line
      if at.y < Self::CAP.y + 0.5 && cap.length_squared() < 1.5 {
        return Some(metal(self.lit(normal) + 0.4));
      }
      return Some(metal(self.lit(normal)));
    }
    if at.y < band + 0.3 {
      return Some(SEAM);
    }

    let distance = Slit::distance(at);
    if distance < 0.0 {
      return Some(Slit::glass(self.level, -distance / Slit::RADIUS));
    }
    if distance < Slit::BEZEL {
      return Some(SEAM.lerp(Vec3::new(0.6, 0.05, 0.04), 0.3 * self.level));
    }
    if let Some(light) = self.status_light(at) {
      return Some(light);
    }
    let surface = if self.on_panel_seam(at, across) {
      SEAM
    } else {
      self.shell(normal)
    };
    Some(self.cast_on(surface, distance))
  }

  /// A status light at `at`, or its dark bezel. The top one follows the slit, and the others hold steady.
  fn status_light(&self, at: Vec2) -> Option<Vec3> {
    let levels = [0.25 + 0.75 * self.level, 0.9, 0.45];
    Self::LIGHTS
      .iter()
      .zip(levels)
      .find_map(|(light, level)| match at.distance(*light) {
        d if d < 0.55 => Some(Slit::glass(level, 1.0)),
        d if d < 0.85 => Some(SEAM),
        _ => None,
      })
  }

  /// Whether `at` is on a line between the shell's panels: the waist, the side panels' edges, or the grille's slots
  fn on_panel_seam(&self, at: Vec2, across: f32) -> bool {
    // the waist curves with the shell, as the band does
    let waist = Self::WAIST + 0.8 * (1.0 - across * across).max(0.0).sqrt();
    if (at.y - waist).abs() < 0.3 {
      return true;
    }
    let side = (at.x - Self::CENTER_X).abs();
    if at.y > Self::BAND && at.y < waist && (side - Self::PANEL_X).abs() < 0.3 {
      return true;
    }
    let (left, right) = Self::GRILLE_X;
    at.x > left && at.x < right && Self::GRILLE.iter().any(|y| (at.y - y).abs() < 0.3)
  }

  /// The top's face: a silver ring around a dark vent, `cap` across it from its middle (0) to its edge (length 1)
  fn top(&self, at: Vec2, cap: Vec2) -> Vec3 {
    let vent = cap.length_squared();
    if vent < 0.42 {
      // the vent's far side shows a lip of the ring
      return if cap.y < -0.45 { METAL[1] } else { SEAM };
    }
    if vent < 0.55 {
      return METAL[0];
    }
    // the light catches the ring's near left
    let catch = at.x < Self::CENTER_X - 1.5 && cap.y > -0.2;
    METAL[if catch { 3 } else { 2 }].lerp(METAL[1], self.menace * 0.6)
  }

  /// The shell at `normal`: white, darkening to gunmetal with menace, with a hard highlight where the light catches
  /// it
  fn shell(&self, normal: Vec2) -> Vec3 {
    let lit = self.lit(normal);
    let tone = tone(lit);
    let base = PLASTIC[tone].lerp(GUNMETAL[tone], self.menace);
    // the highlight is a narrow line down the lit side
    let shine = lit > 0.93 && normal.y.abs() < 0.3;
    if shine { base.lerp(METAL[3], 0.8) } else { base }
  }

  /// `color` with the red the slit casts on the shell around it, `distance` outside it. The red is two bands, which
  /// reach farther and deepen the brighter it is, and tighten around the slit with menace.
  fn cast_on(&self, color: Vec3, distance: f32) -> Vec3 {
    let reach = (0.6 + 2.2 * self.level * self.level) * (1.0 - 0.55 * self.menace);
    let from = distance - Slit::BEZEL;
    let cast = if from < reach * 0.45 {
      0.65
    } else if from < reach {
      0.35
    } else {
      0.0
    };
    color.lerp(Slit::CAST, cast * self.level)
  }

  /// How much light a surface gets, 0 to 1, where `normal` is how far across and down it faces: (0, 0) faces the
  /// viewer, and a length of 1 faces sideways
  fn lit(&self, normal: Vec2) -> f32 {
    let normal = normal.clamp_length_max(1.0);
    let out = (1.0 - normal.length_squared()).max(0.0).sqrt();
    normal.extend(out).dot(self.light).max(0.0)
  }
}

/// The red slit down the Steward's middle
struct Slit;

impl Slit {
  /// Where its rounded top is centered, and where it runs down to: the pillar's base, which cuts it off
  const TOP: Vec2 = Vec2::new(Pillar::CENTER_X, 9.0);
  const BOTTOM: Vec2 = Vec2::new(Pillar::CENTER_X, Pillar::BOTTOM + 1.0);

  /// Half of how wide it is
  const RADIUS: f32 = 1.25;

  /// How wide the dark frame around it is
  const BEZEL: f32 = 0.4;

  /// The red it casts on what's around it
  const CAST: Vec3 = Vec3::new(1.0, 0.1, 0.06);

  /// How far `at` is outside the slit, below 0 inside it
  fn distance(at: Vec2) -> f32 {
    let along = at.y.clamp(Self::TOP.y, Self::BOTTOM.y);
    (at - Vec2::new(Self::CENTER_X, along)).length() - Self::RADIUS
  }

  const CENTER_X: f32 = Pillar::CENTER_X;

  /// The light in it at `level`, `depth` into it from its edge (0) to its middle (1): a dim edge and a hot core
  fn glass(level: f32, depth: f32) -> Vec3 {
    let bright = level * if depth > 0.4 { 1.0 } else { 0.65 };
    Vec3::new(
      0.14 + 0.86 * bright,
      0.02 + 0.22 * bright.powi(4),
      0.02 + 0.16 * bright.powi(4),
    )
  }
}

/// A tube or wire running out of the Steward's side, wiring it into the city, from where it leaves the shell out and
/// off the image's edge. A tube bends in a smooth arc, and a wire is routed neatly, in straight runs across and down.
struct Cable {
  /// Points along it, from the shell out
  points: Vec<Vec2>,
  /// How far along it each point is
  lengths: Vec<f32>,
  /// Half of how thick it is
  radius: f32,
  kind: CableKind,
  /// The corners of the box it's within, with its outline
  min: Vec2,
  max: Vec2,
}

/// What a cable is made of
#[derive(Clone, Copy, PartialEq, Eq)]
enum CableKind {
  /// A silver tube, ribbed across
  Conduit,
  /// A rubber tube
  Hose,
  /// A wire in red insulation
  RedWire,
  /// A wire in dark insulation
  DarkWire,
}

/// Where a point is on a cable
struct OnCable {
  /// How far along it, from the shell
  along: f32,
  /// Which way it faces, across the cable: 0 down its middle, and a length of 1 at its edges
  normal: Vec2,
}

impl Cable {
  /// How wide the black line around a cable is
  const OUTLINE: f32 = 0.6;

  /// How many straight pieces a tube's arc is drawn with
  const STEPS: usize = 24;

  /// Half of how thick a wire is
  const WIRE_RADIUS: f32 = 0.45;

  /// How far apart a conduit's ribs are
  const RIB: f32 = 1.1;

  /// A tube along the arc from `curve[0]` to `curve[3]`, leaving toward `curve[1]` and arriving from `curve[2]`
  fn tube(curve: [Vec2; 4], radius: f32, kind: CableKind) -> Self {
    let points = (0..=Self::STEPS)
      .map(|step| {
        let t = step as f32 / Self::STEPS as f32;
        let u = 1.0 - t;
        curve[0] * u * u * u + curve[1] * 3.0 * u * u * t + curve[2] * 3.0 * u * t * t + curve[3] * t * t * t
      })
      .collect();
    Self::along(points, radius, kind)
  }

  /// A wire through `points`, straight between each
  fn wire(points: &[Vec2], kind: CableKind) -> Self {
    Self::along(points.to_vec(), Self::WIRE_RADIUS, kind)
  }

  fn along(points: Vec<Vec2>, radius: f32, kind: CableKind) -> Self {
    let mut lengths = vec![0.0];
    for pair in points.windows(2) {
      lengths.push(lengths.last().unwrap() + pair[0].distance(pair[1]));
    }
    let reach = Vec2::splat(radius + Self::OUTLINE);
    let min = points.iter().fold(Vec2::INFINITY, |min, point| min.min(*point)) - reach;
    let max = points.iter().fold(Vec2::NEG_INFINITY, |max, point| max.max(*point)) + reach;
    Self {
      points,
      lengths,
      radius,
      kind,
      min,
      max,
    }
  }

  /// How long the silver collar or plug is where it leaves the shell
  fn collar(&self) -> f32 {
    match self.kind {
      CableKind::Conduit | CableKind::Hose => 1.5,
      CableKind::RedWire | CableKind::DarkWire => 0.9,
    }
  }
  /// Where `at` is on it, if it's within `margin` of its edge
  fn near(&self, at: Vec2, margin: f32) -> Option<OnCable> {
    if at.cmplt(self.min).any() || at.cmpgt(self.max).any() {
      return None;
    }
    // the distance to it, how far along it, which side of it, and which way it runs there
    let mut nearest: Option<(f32, f32, f32, Vec2)> = None;
    for (index, pair) in self.points.windows(2).enumerate() {
      let (start, end) = (pair[0], pair[1]);
      let piece = end - start;
      let t = ((at - start).dot(piece) / piece.length_squared()).clamp(0.0, 1.0);
      let closest = start + piece * t;
      let distance = at.distance(closest);
      if nearest.is_none_or(|(best, ..)| distance < best) {
        let along = self.lengths[index] + piece.length() * t;
        let direction = piece.normalize();
        let offset = direction.perp_dot(at - closest);
        nearest = Some((distance, along, offset, direction));
      }
    }
    let (distance, along, offset, direction) = nearest?;
    if distance > self.radius + margin {
      return None;
    }
    let normal = direction.perp() * (offset / self.radius);
    Some(OnCable { along, normal })
  }

  /// Its color at `on`, shaded by `lit`, which gives how much light a surface facing a way gets. A tube is shaded
  /// round, in four tones with a bright line where the light catches it.
  fn color(&self, on: &OnCable, lit: impl Fn(Vec2) -> f32) -> Vec3 {
    let lit = lit(on.normal);
    if on.along < self.collar() {
      return metal(lit + 0.15);
    }
    match self.kind {
      CableKind::Conduit => {
        let rib = (on.along / Self::RIB) as u32 % 2 == 1;
        if rib { metal(lit * 0.45) } else { metal(lit) }
      }
      CableKind::Hose => match lit {
        lit if lit > 0.88 => METAL[2],
        lit => HOSE[tone(lit)],
      },
      CableKind::RedWire => WIRE_RED[tone(lit)],
      CableKind::DarkWire => HOSE[tone(lit)],
    }
  }
}

/// Which of three flat tones a surface that gets `lit` light is, from in shadow (0) to fully lit (2)
fn tone(lit: f32) -> usize {
  if lit > 0.62 {
    2
  } else if lit > 0.3 {
    1
  } else {
    0
  }
}

/// The tones of a dark rubber hose, from in shadow to fully lit: light enough to show against the DMD's black
const HOSE: [Vec3; 3] = [
  Vec3::new(0.24, 0.26, 0.32),
  Vec3::new(0.38, 0.41, 0.49),
  Vec3::new(0.58, 0.62, 0.7),
];

/// The tones of a wire's red insulation, from in shadow to fully lit: duller than the Steward's light
const WIRE_RED: [Vec3; 3] = [
  Vec3::new(0.3, 0.04, 0.05),
  Vec3::new(0.55, 0.08, 0.08),
  Vec3::new(0.8, 0.2, 0.18),
];

/// The dark line where two parts meet
const SEAM: Vec3 = Vec3::new(0.13, 0.14, 0.17);

/// The tones of white plastic, from in shadow to fully lit
const PLASTIC: [Vec3; 3] = [
  Vec3::new(0.42, 0.47, 0.56),
  Vec3::new(0.74, 0.78, 0.85),
  Vec3::new(0.98, 0.99, 1.0),
];

/// The tones of gunmetal plastic, from in shadow to fully lit
const GUNMETAL: [Vec3; 3] = [
  Vec3::new(0.1, 0.11, 0.15),
  Vec3::new(0.21, 0.23, 0.29),
  Vec3::new(0.36, 0.39, 0.47),
];

/// The tones of silver metal, from in shadow to its highlight
const METAL: [Vec3; 4] = [
  Vec3::new(0.2, 0.22, 0.28),
  Vec3::new(0.38, 0.42, 0.5),
  Vec3::new(0.6, 0.64, 0.71),
  Vec3::new(0.93, 0.95, 1.0),
];

/// Silver metal, in flat tones: darker than plastic, with a hard highlight
fn metal(lit: f32) -> Vec3 {
  METAL[if lit > 0.86 {
    3
  } else if lit > 0.55 {
    2
  } else if lit > 0.25 {
    1
  } else {
    0
  }]
}

#[cfg(test)]
mod tests {
  use std::sync::Arc;

  use frontbox_core::prelude::Resources;
  use frontbox_scene::{ImageGenerators, Scene};

  use super::*;

  /// The image with its slit idling at 0.3
  fn drawn(speech: f32, menace: f32) -> RgbaImage {
    let values = vec![speech, 0.3, menace];
    StewardGenerator.generate(&GeneratorFrame::new(
      0.0,
      0,
      0,
      StewardGenerator::SETTINGS,
      &values,
    ))
  }

  #[test]
  fn its_slit_reddens_as_it_speaks_and_casts_red_on_its_shell() {
    let (silent, speaking) = (drawn(0.0, 0.0), drawn(1.0, 0.0));
    // in the middle of the slit, and on the shell beside it
    for (x, y) in [(16, 18), (18, 18)] {
      let [red, green, ..] = speaking.get_pixel(x, y).0;
      assert!(red > silent.get_pixel(x, y)[0], "at ({x}, {y})");
      assert!(red > green, "at ({x}, {y})");
    }
    // and no farther than the shell: the top is as it was
    assert_eq!(silent.get_pixel(12, 4), speaking.get_pixel(12, 4));
  }

  #[test]
  fn its_clear_around_the_pillar() {
    let image = drawn(1.0, 0.0);
    assert_eq!(
      (image.width(), image.height()),
      (StewardGenerator::WIDTH, StewardGenerator::HEIGHT)
    );
    for (x, y) in [(0, 0), (31, 0), (6, 0), (4, 4), (26, 4), (5, 21), (28, 14)] {
      assert_eq!(image.get_pixel(x, y)[3], 0, "at ({x}, {y})");
    }
    assert_eq!(image.get_pixel(16, 14)[3], 255);
    // the black outline just outside the shell
    assert_eq!(image.get_pixel(7, 11).0, [0, 0, 0, 255]);
  }

  #[test]
  fn cables_run_out_of_its_sides() {
    let image = drawn(0.0, 0.0);
    // the conduit on the left and the hose on the right, partway out, and not outline
    for (x, y) in [(3, 26), (30, 25)] {
      let [red, green, blue, alpha] = image.get_pixel(x, y).0;
      assert_eq!(alpha, 255, "at ({x}, {y})");
      assert!(red.max(green).max(blue) > 50, "at ({x}, {y})");
    }
  }

  #[test]
  fn its_slit_runs_down_to_its_base() {
    let image = drawn(1.0, 0.0);
    let [red, green, ..] = image.get_pixel(16, 30).0;
    assert!(red > 150 && green < 80, "{red}, {green}");
  }

  #[test]
  fn menace_darkens_its_shell_but_not_its_slit() {
    let (servant, foe) = (drawn(0.0, 0.0), drawn(0.0, 1.0));
    assert!(servant.get_pixel(12, 18)[1] > foe.get_pixel(12, 18)[1] + 40);
    assert_eq!(servant.get_pixel(16, 18), foe.get_pixel(16, 18));
  }

  #[test]
  fn menace_tightens_the_red_around_the_slit() {
    let (servant, foe) = (drawn(1.0, 0.0), drawn(1.0, 1.0));
    let redness = |image: &RgbaImage| {
      let [red, green, ..] = image.get_pixel(18, 18).0;
      red as i32 - green as i32
    };
    assert!(redness(&servant) > redness(&foe));
  }

  #[test]
  fn the_test_scene_opens_with_it() {
    let mut resources = Resources::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src/assets"));
    resources.add::<ImageGenerators>(StewardGenerator::NAME, Arc::new(StewardGenerator));
    Scene::open(&resources, "dmd/steward_test.scene").unwrap();
  }
}
