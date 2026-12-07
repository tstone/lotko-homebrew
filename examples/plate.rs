//! Turns Midjourney images into the plates the DMD's place intros play (see design/art/environments.md).
//!
//!   cargo run --example plate -- compare cargo-quay start
//!   cargo run --example plate -- make cargo-quay start 2
//!
//! The images are in art-src/{place}/{shot}/, put there by scripts/midjourney-import.sh. Both commands use the newest
//! grid there (the images sharing a Midjourney job id).
//!
//! - `compare` reduces each image of the grid and writes them side by side as the panel would show them, to
//!   art-src/{place}/{shot}/compare.png, with each one's measurements printed against the intro background's.
//! - `make` reduces the image numbered `index` in the grid (0 to 3, as in its file name) to the plate
//!   src/assets/dmd/intro/{place}_{shot}.png, and writes frames of the place's intro scene playing it, as the panel
//!   would show them, to art-src/{place}/{shot}/preview.png. The scene's tilt is set to the plate's height, so it
//!   travels from the plate's top to its bottom whatever shape the image was.
//!
//! Each prints the path of the image it wrote last.
//!
//! Set `PLATE_COLORS` to reduce a plate to that many colors, which snaps edges blended partway through a pixel to one
//! side. It flattens the color into areas, as VGA art had, but doesn't make soft shapes sharp, so it's off by default.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use frontbox_core::prelude::Resources;
use frontbox_gfx::scene::{NestedScene, Prop, Transform, Variables};
use frontbox_scene::{Scene, SceneLayer};
use image::imageops::{self, FilterType};
use image::{Rgba, RgbaImage};

const LOTKO: &str = env!("CARGO_MANIFEST_DIR");

/// The panel's size, and the plate's width
const WIDTH: u32 = 128;
const HEIGHT: u32 = 32;

/// Luminance under which a pixel counts as dark, and over which as bright
const DARK: f32 = 70.0;
const BRIGHT: f32 = 170.0;

/// The intro background's measurements, which a plate aims for: half dark, a tenth bright
const TARGET_DARK: f32 = 0.5;
const TARGET_BRIGHT: f32 = 0.1;

/// How much a reduced image's saturation is multiplied by, as reducing averages colors toward grey
const SATURATION: f32 = 1.2;

/// How many times larger a preview is drawn than the panel
const PREVIEW_SCALE: u32 = 5;

fn main() {
  let args: Vec<String> = std::env::args().skip(1).collect();
  let result = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
    ["compare", place, shot] => compare(place, shot),
    ["make", place, shot, index] => index
      .parse()
      .map_err(|_| format!("{index} isn't an image number"))
      .and_then(|index| make(place, shot, index)),
    _ => Err("usage: plate compare <place> <shot> | plate make <place> <shot> <index>".into()),
  };
  if let Err(error) = result {
    eprintln!("{error}");
    std::process::exit(1);
  }
}

/// Every image in the newest grid reduced and shown as the panel would, one above the next
fn compare(place: &str, shot: &str) -> Result<(), String> {
  let grid = newest_grid(place, shot)?;
  let mut previews = Vec::new();
  print_heading()?;
  for (index, path) in &grid {
    let reduced = reduce(path)?;
    println!("{index:>5}  {reduced}");
    previews.push(panel(&reduced.plate));
  }
  let sheet = stacked(&previews);
  let out = source_folder(place, shot).join("compare.png");
  save(&sheet, &out)?;
  println!("The images are numbered as in their file names, top to bottom.");
  println!("{}", out.display());
  Ok(())
}

/// The grid's image `index` made into the plate, and frames of the place's intro playing it
fn make(place: &str, shot: &str, index: u32) -> Result<(), String> {
  let grid = newest_grid(place, shot)?;
  let (_, path) = grid
    .iter()
    .find(|(number, _)| *number == index)
    .ok_or_else(|| format!("The newest grid has no image {index}."))?;
  print_heading()?;
  let reduced = reduce(path)?;
  println!("{index:>5}  {reduced}");
  let plate = reduced.plate;

  let file_stem = place.replace('-', "_");
  let plate_name = format!("dmd/intro/{file_stem}_{shot}.png");
  save(&plate, &assets().join(&plate_name))?;
  println!("Wrote {plate_name} from {}", path.file_name().unwrap().to_string_lossy());

  let preview = source_folder(place, shot).join("preview.png");
  let scene_name = format!("dmd/intro/{file_stem}.scene");
  if shot == "start" && assets().join(&scene_name).is_file() {
    fit_tilt(&assets().join(&scene_name), plate.height())?;
    let resources = Resources::new(assets());
    let scene = Scene::open(&resources, &scene_name).map_err(|error| format!("{scene_name}: {error}"))?;
    // the fade in done, the camera on its way, at rest, and at the end before the fade out
    let frames: Vec<RgbaImage> = [0.5, 1.5, 3.0, 3.6]
      .into_iter()
      .map(|time| panel(&on_black(&scene.draw(WIDTH, HEIGHT, time, 0, &Variables::new(), None))))
      .collect();
    save(&stacked(&frames), &preview)?;
    println!("Frames of {scene_name} at 0.5s, 1.5s, 3.0s and 3.6s, top to bottom.");
  } else {
    save(&panel(&plate), &preview)?;
    println!("No intro scene plays it, so this is the whole plate.");
  }
  println!("{}", preview.display());
  Ok(())
}

/// Sets the scene's tilt to travel from the plate's top to its bottom: the first and last keys of the `Plate` layer's
/// `Translate`, keeping the way they go, so a scene changed to tilt up still does
fn fit_tilt(path: &Path, plate_height: u32) -> Result<(), String> {
  let failed = |error: &dyn std::fmt::Display| format!("{}: {error}", path.display());
  let source = std::fs::read_to_string(path).map_err(|error| failed(&error))?;
  let mut scene = Scene::load(&source).map_err(|error| failed(&error))?;
  let layer = scene
    .layers
    .iter_mut()
    .filter_map(SceneLayer::as_display_mut)
    .find(|layer| layer.layer.name.as_deref() == Some("Plate"))
    .ok_or_else(|| failed(&"no layer named Plate"))?;
  // the plate is centered on the panel: moving it half its spare height either way shows its top or its bottom
  let reach = plate_height.saturating_sub(HEIGHT) as f32 / 2.0 / HEIGHT as f32;
  let keyframes = match layer.layer.fill.transform.first_mut() {
    Some(Transform::Translate(Prop::Keyframes(keyframes))) => keyframes,
    // a scene that holds the plate still keeps where it holds it, kept on the plate
    Some(Transform::Translate(Prop::Fixed(position))) => {
      position.y = position.y.clamp(-reach, reach);
      let saved = scene.save().map_err(|error| failed(&error))?;
      std::fs::write(path, saved + "\n").map_err(|error| failed(&error))?;
      println!("The scene holds the plate still.");
      return Ok(());
    }
    _ => return Err(failed(&"the Plate layer's first transform isn't a Translate")),
  };
  let last = keyframes.keys.len() - 1;
  for index in [0, last] {
    let value = &mut keyframes.keys[index].value;
    let way = if value.y == 0.0 && index == last { -1.0 } else { value.y.signum() };
    value.y = way * reach;
  }
  let saved = scene.save().map_err(|error| failed(&error))?;
  std::fs::write(path, saved + "\n").map_err(|error| failed(&error))?;
  println!("The scene tilts over the plate's {} spare rows.", plate_height.saturating_sub(HEIGHT));
  Ok(())
}

/// The images of the newest grid in the folder, by the number in their names
fn newest_grid(place: &str, shot: &str) -> Result<Vec<(u32, PathBuf)>, String> {
  let folder = source_folder(place, shot);
  let entries =
    std::fs::read_dir(&folder).map_err(|_| format!("No images in {}: import some first.", folder.display()))?;
  let mut images: Vec<(String, u32, SystemTime, PathBuf)> = entries
    .filter_map(Result::ok)
    .filter_map(|entry| {
      let path = entry.path();
      let (job, index) = midjourney_name(&path)?;
      let modified = entry.metadata().and_then(|meta| meta.modified()).ok()?;
      Some((job, index, modified, path))
    })
    .collect();
  let newest = images
    .iter()
    .max_by_key(|(_, _, modified, _)| *modified)
    .map(|(job, ..)| job.clone())
    .ok_or_else(|| format!("No Midjourney images in {}.", folder.display()))?;
  images.retain(|(job, ..)| *job == newest);
  images.sort_by_key(|(_, index, ..)| *index);
  Ok(images.into_iter().map(|(_, index, _, path)| (index, path)).collect())
}

/// The job id and image number from a Midjourney download's name: u{user}_{prompt}_{job id}_{number}.{extension}
fn midjourney_name(path: &Path) -> Option<(String, u32)> {
  let stem = path.file_stem()?.to_str()?;
  let (rest, index) = stem.rsplit_once('_')?;
  let index = index.parse().ok()?;
  let job = rest.get(rest.len().checked_sub(36)?..)?;
  (job.matches('-').count() == 4).then(|| (job.to_string(), index))
}

/// An image made into a plate, with what it was like before
struct Reduced {
  plate: RgbaImage,
  /// The image's own balance, at the plate's size: how close the prompt came
  generated: Measures,
  /// How much its luminance was stretched to reach the intro's balance. Much over 1 means it was flat, as fog makes
  /// it, and the stretch can only spread what little difference there was.
  stretch: f32,
}

impl std::fmt::Display for Reduced {
  fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
    let plate = Measures::of(&self.plate);
    write!(f, "{}  {:>6.1}×  {:>9.1} {}", self.generated.balance(), self.stretch, plate.neighbors, percent(plate.off))
  }
}

/// The columns `Reduced` and the intro are printed in, with the intro's line to compare against
fn print_heading() -> Result<(), String> {
  let intro = intro_measures()?;
  println!("       as generated            the plate");
  println!("       dark middle bright  stretch  neighbors  off");
  println!("intro  {}  {:>6}   {:>9.1} {}", intro.balance(), "-", intro.neighbors, percent(intro.off));
  Ok(())
}

/// The image scaled to the plate's width, then brought to the intro's balance of dark and bright, by the steps in
/// environments.md
fn reduce(path: &Path) -> Result<Reduced, String> {
  let source = image::open(path).map_err(|error| format!("{}: {error}", path.display()))?.to_rgba8();
  let height = (source.height() as f32 * WIDTH as f32 / source.width() as f32).round() as u32;
  let mut plate = imageops::resize(&source, WIDTH, height, FilterType::Lanczos3);
  let generated = Measures::of(&plate);
  let stretch = balance(&mut plate);
  let colors: usize = std::env::var("PLATE_COLORS").ok().and_then(|colors| colors.parse().ok()).unwrap_or(0);
  if colors > 0 {
    quantize(&mut plate, colors);
  }
  Ok(Reduced { plate, generated, stretch })
}

/// Reduces the image to `count` colors, each pixel to its nearest, by k-means. An edge that fell partway through a
/// pixel was blended to a color between its two sides, and a small palette snaps it to one of them.
fn quantize(image: &mut RgbaImage, count: usize) {
  let pixels: Vec<[f32; 3]> = image.pixels().map(|pixel| [0, 1, 2].map(|channel| pixel.0[channel] as f32)).collect();
  // started from pixels spread evenly through the image's range of luminance
  let mut by_luminance = pixels.clone();
  by_luminance.sort_by(|a, b| (a[0] * 0.2126 + a[1] * 0.7152 + a[2] * 0.0722).total_cmp(&(b[0] * 0.2126 + b[1] * 0.7152 + b[2] * 0.0722)));
  let mut palette: Vec<[f32; 3]> =
    (0..count).map(|index| by_luminance[(index * 2 + 1) * by_luminance.len() / (count * 2)]).collect();
  let nearest = |palette: &[[f32; 3]], pixel: &[f32; 3]| {
    (0..palette.len())
      .min_by(|&a, &b| distance(&palette[a], pixel).total_cmp(&distance(&palette[b], pixel)))
      .unwrap()
  };
  for _ in 0..12 {
    let mut sums = vec![([0.0f32; 3], 0usize); count];
    for pixel in &pixels {
      let (sum, n) = &mut sums[nearest(&palette, pixel)];
      for channel in 0..3 {
        sum[channel] += pixel[channel];
      }
      *n += 1;
    }
    for (color, (sum, n)) in palette.iter_mut().zip(sums) {
      if n > 0 {
        *color = sum.map(|channel| channel / n as f32);
      }
    }
  }
  for (pixel, original) in image.pixels_mut().zip(&pixels) {
    let color = palette[nearest(&palette, original)];
    pixel.0 = [color[0].round() as u8, color[1].round() as u8, color[2].round() as u8, pixel.0[3]];
  }
}

fn distance(a: &[f32; 3], b: &[f32; 3]) -> f32 {
  (0..3).map(|channel| (a[channel] - b[channel]).powi(2)).sum()
}

/// Stretches the image's luminance so that half of it is dark and a tenth bright, as the intro is, keeping each
/// pixel's hue. Then lifts the darkest values to where the panel shows them, toward the image's shadow color, and
/// pushes saturation back up. Returns how much the luminance was stretched.
fn balance(plate: &mut RgbaImage) -> f32 {
  let shadow = shadow_color(plate);
  let mut sorted: Vec<f32> = plate.pixels().map(luminance).collect();
  sorted.sort_by(f32::total_cmp);
  let at = |share: f32| sorted[((sorted.len() - 1) as f32 * share) as usize];
  let (middle, top) = (at(TARGET_DARK), at(1.0 - TARGET_BRIGHT));
  // the line through (middle, DARK) and (top, BRIGHT), not so steep that it posterizes a flat image
  let gain = ((BRIGHT - DARK) / (top - middle).max(1.0)).min(3.0);
  for pixel in plate.pixels_mut() {
    let [r, g, b, a] = pixel.0.map(f32::from);
    let lum = luminance(pixel).max(1.0);
    // below a knee the line eases toward 0 rather than reaching it, so the darkest pixels keep their hue to be lifted
    const KNEE: f32 = 25.0;
    let line = DARK + (lum - middle) * gain;
    let target = if line < KNEE { KNEE * ((line - KNEE) / KNEE).exp() } else { line };
    let scale = target / lum;
    let mut rgb = [r * scale, g * scale, b * scale];
    let grey = rgb[0] * 0.2126 + rgb[1] * 0.7152 + rgb[2] * 0.0722;
    rgb = rgb.map(|channel| grey + (channel - grey) * SATURATION);
    // the panel shows a channel under 28 as off: 0..60 of the brightest channel is moved into 34..60, so it shows. A
    // near-black pixel's hue is noise, which lifting would make a color of its own (0, 1, 0 becomes a pure green), so
    // the darker a pixel is, the more it takes the shadow color instead.
    let brightest = rgb.iter().cloned().fold(0.0, f32::max);
    if brightest < 60.0 {
      let lifted = 34.0 + brightest * 26.0 / 60.0;
      let own = rgb.map(|channel| channel * lifted / brightest.max(1.0));
      let floor = shadow.map(|channel| channel * lifted);
      let t = brightest / 60.0;
      rgb = [0, 1, 2].map(|channel| floor[channel] + (own[channel] - floor[channel]) * t);
    }
    pixel.0 = [rgb[0], rgb[1], rgb[2], a].map(|channel| channel.round().clamp(0.0, 255.0) as u8);
  }
  gain
}

/// The hue of the image's shadows, with its brightest channel at 1: the average of its dark pixels that are bright
/// enough for their hue to be more than noise. Grey if it has none.
fn shadow_color(image: &RgbaImage) -> [f32; 3] {
  let (mut sum, mut count) = ([0.0f32; 3], 0);
  for pixel in image.pixels().filter(|pixel| (20.0..DARK).contains(&luminance(pixel))) {
    for channel in 0..3 {
      sum[channel] += pixel.0[channel] as f32;
    }
    count += 1;
  }
  let brightest = sum.iter().cloned().fold(0.0, f32::max);
  if count == 0 || brightest == 0.0 {
    return [1.0; 3];
  }
  sum.map(|channel| channel / brightest)
}

fn luminance(pixel: &Rgba<u8>) -> f32 {
  let [r, g, b, _] = pixel.0.map(f32::from);
  r * 0.2126 + g * 0.7152 + b * 0.0722
}

/// What a plate's reading on the panel comes down to
struct Measures {
  dark: f32,
  middle: f32,
  bright: f32,
  /// How much neighboring pixels' luminance differs on average: texture, against smooth fog
  neighbors: f32,
  /// The share of pixels the panel shows as off
  off: f32,
}

impl Measures {
  fn of(image: &RgbaImage) -> Self {
    let count = image.pixels().len() as f32;
    let share = |test: &dyn Fn(f32) -> bool| image.pixels().filter(|pixel| test(luminance(pixel))).count() as f32 / count;
    let mut differences = 0.0;
    for y in 0..image.height() {
      for x in 1..image.width() {
        differences += (luminance(image.get_pixel(x, y)) - luminance(image.get_pixel(x - 1, y))).abs();
      }
    }
    let off = image
      .pixels()
      .filter(|pixel| pixel.0[..3].iter().all(|&channel| level(channel) == 0))
      .count() as f32;
    Self {
      dark: share(&|lum| lum < DARK),
      bright: share(&|lum| lum > BRIGHT),
      middle: share(&|lum| (DARK..=BRIGHT).contains(&lum)),
      neighbors: differences / (image.height() * (image.width() - 1)) as f32,
      off: off / count,
    }
  }

  /// Its dark, middle and bright shares, in columns
  fn balance(&self) -> String {
    format!("{} {}  {}", percent(self.dark), percent(self.middle), percent(self.bright))
  }
}

fn percent(share: f32) -> String {
  format!("{:>4.0}%", share * 100.0)
}

fn intro_measures() -> Result<Measures, String> {
  let path = assets().join("dmd/bg/forest-light.png");
  let intro = image::open(&path).map_err(|error| format!("{}: {error}", path.display()))?;
  Ok(Measures::of(&intro.to_rgba8()))
}

/// The panel's level for a channel: 6 bits through a gamma of 2.2, as the PIN2DMD driver sends it
fn level(channel: u8) -> u8 {
  ((channel as f32 / 255.0).powf(2.2) * 63.0).round() as u8
}

/// The image as the panel shows it, enlarged: each pixel a round dot at its level, back on the monitor's curve
fn panel(image: &RgbaImage) -> RgbaImage {
  let scale = PREVIEW_SCALE;
  let mut view = RgbaImage::from_pixel(image.width() * scale, image.height() * scale, Rgba([10, 10, 10, 255]));
  let radius = (scale as f32 - 1.0) / 2.0;
  for (x, y, pixel) in image.enumerate_pixels() {
    let shown = [0, 1, 2].map(|channel| ((level(pixel.0[channel]) as f32 / 63.0).powf(1.0 / 2.2) * 255.0) as u8);
    for dy in 0..scale {
      for dx in 0..scale {
        let from_center = ((dx as f32 + 0.5 - scale as f32 / 2.0).powi(2) + (dy as f32 + 0.5 - scale as f32 / 2.0).powi(2)).sqrt();
        if from_center <= radius {
          view.put_pixel(x * scale + dx, y * scale + dy, Rgba([shown[0], shown[1], shown[2], 255]));
        }
      }
    }
  }
  view
}

/// The frame over black, as the panel shows what's clear
fn on_black(frame: &RgbaImage) -> RgbaImage {
  let mut black = RgbaImage::from_pixel(frame.width(), frame.height(), Rgba([0, 0, 0, 255]));
  imageops::overlay(&mut black, frame, 0, 0);
  black
}

/// Images one above the next, with a gap between them
fn stacked(images: &[RgbaImage]) -> RgbaImage {
  const GAP: u32 = 12;
  let width = images.iter().map(RgbaImage::width).max().unwrap_or(1);
  let height = images.iter().map(|image| image.height() + GAP).sum::<u32>().max(1);
  let mut sheet = RgbaImage::from_pixel(width, height, Rgba([40, 40, 40, 255]));
  let mut y = 0;
  for image in images {
    imageops::overlay(&mut sheet, image, 0, y as i64);
    y += image.height() + GAP;
  }
  sheet
}

fn save(image: &RgbaImage, path: &Path) -> Result<(), String> {
  if let Some(folder) = path.parent() {
    std::fs::create_dir_all(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
  }
  image.save(path).map_err(|error| format!("{}: {error}", path.display()))
}

fn assets() -> PathBuf {
  Path::new(LOTKO).join("src/assets")
}

fn source_folder(place: &str, shot: &str) -> PathBuf {
  Path::new(LOTKO).join("art-src").join(place).join(shot)
}
