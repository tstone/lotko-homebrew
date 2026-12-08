use frontbox_core::prelude::{Vec2, Vec3};
use frontbox_gfx::prelude::{Rgba, RgbaImage};
use frontbox_gfx::scene::{GeneratorFrame, GeneratorSetting, ImageGenerator};

/// The Steward, as the scene image generator `steward`
///
/// It's the city's design language made into an object: a polished pillar with rounded ends, seen straight on, with a
/// silver ring around a vent in its top and one red slit from below the ring down to its base. The image is
/// [`Self::WIDTH`] by [`Self::HEIGHT`] pixels, sized for a DMD 32 pixels tall. The pillar has a black outline, so it
/// stands out from whatever a scene puts behind it, and the image is clear beyond that.
///
/// The red is what a scene moves. `speech` is how hard it's speaking, from 0 (silent) to 1: a scene has it follow the
/// loudness of the Steward's line with an external envelope, and the slit brightens and spills red over the shell
/// with every syllable. `idle` is how bright the slit is when it's silent.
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
        if let Some(color) = pillar.color(at) {
          sum += color;
          covered += 1.0;
        } else if Pillar::outside(at) < Pillar::OUTLINE {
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

  fn new(level: f32, menace: f32) -> Self {
    // from up and to the left, moving to below as it turns
    let light = Vec3::new(-0.5, -0.5, 0.7).lerp(Vec3::new(-0.2, 0.6, 0.7), menace);
    Self {
      level,
      menace,
      light: light.normalize(),
    }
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
    let shell = self.shell(normal);
    Some(self.cast_on(shell, distance))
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
    let tone = if lit > 0.62 {
      2
    } else if lit > 0.3 {
      1
    } else {
      0
    };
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
  const RADIUS: f32 = 0.9;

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
    for (x, y) in [(0, 0), (31, 0), (5, 16), (26, 16), (6, 0)] {
      assert_eq!(image.get_pixel(x, y)[3], 0, "at ({x}, {y})");
    }
    assert_eq!(image.get_pixel(16, 14)[3], 255);
    // the black outline just outside the shell
    assert_eq!(image.get_pixel(7, 16).0, [0, 0, 0, 255]);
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
