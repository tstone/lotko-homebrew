//! Turns Midjourney images into the plates the DMD's place intros play (see design/art/environments.md).
//!
//!   cargo run --example plate -- compare cargo-quay start
//!   cargo run --example plate -- make cargo-quay start 2
//!   cargo run --example plate -- animate skyrail-station start 2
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
//! - `animate` reduces the clip numbered `index` of the newest Midjourney video job (an image animated, downloaded as
//!   MP4) to a moving plate, src/assets/dmd/intro/{place}_{shot}.gif: its first CLIP_SECONDS at CLIP_FPS, from `start`
//!   seconds in if given. The place's intro scene is set to play its frames over the scene's length and hold the plate
//!   still. It writes the scene playing it as the panel would show it to art-src/{place}/{shot}/preview.gif. It needs
//!   ffmpeg.
//!
//! Each of \`make\` and \`animate\` points the scene at the plate it writes and removes the other kind, so a place has a
//! still plate or a moving one, and the game finds either.
//!
//! - `menu` sets the place's mode select page to show its plate as the intro starts on it (`make` and `animate` do this
//!   themselves), and writes the page and the intro taking over from it to art-src/{place}/start/menu.png. With no
//!   place given, it does every place.
//!
//! - `frames` draws any scene, by its name in the content folder, at a few moments as the panel would show it, to
//!   art-src/frames.png, for a plate played by a scene that isn't an intro (an attract screen, a takeover).
//!
//! Each prints the path of the image it wrote last.
//!
//! Set `PLATE_ZOOM` (e.g. 1.6) to keep only the middle of the image across, which makes the plate taller for a scene
//! that travels over it, as the Neon Blue attract screen pans up its horizon.
//!
//! Set `PLATE_COLORS` to reduce a plate to that many colors, which snaps edges blended partway through a pixel to one
//! side. It flattens the color into areas, as VGA art had, but doesn't make soft shapes sharp, so it's off by default.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use frontbox_core::prelude::Resources;
use frontbox_gfx::animation::{Curve, Cycle};
use frontbox_gfx::scene::{FillNode, Key, Keyframes, NestedScene, Prop, Transform, Variables};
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

/// The luminance the plate's median is brought to: DARK, as the intro is, or `PLATE_MIDDLE` if it's set, lower for a
/// place at night that should stay darker than the intro
fn middle_target() -> f32 {
  std::env::var("PLATE_MIDDLE")
    .ok()
    .and_then(|value| value.parse().ok())
    .unwrap_or(DARK)
}
const TARGET_BRIGHT: f32 = 0.1;

/// The brightest channel, in the image as generated, from which a pixel's own hue is kept whole. Darker pixels' hues
/// are mostly noise, and they take the image's shadow color instead, more the darker they are.
const HUE_TRUSTED: f32 = 24.0;

/// The lowest channel value the panel shows lit, a little over the 28 where its first level starts
const FIRST_LEVEL: f32 = 30.0;

/// How much a reduced image's saturation is multiplied by, as reducing averages colors toward grey
const SATURATION: f32 = 1.2;

/// How many times larger a preview is drawn than the panel
const PREVIEW_SCALE: u32 = 5;

/// How much of a clip a moving plate takes, and how many frames a second: a GIF counts in hundredths of a second, so
/// 20 a second (5 hundredths each) keeps the timing exact
const CLIP_SECONDS: f32 = 4.0;
const CLIP_FPS: u32 = 20;

/// How far a pixel's channel has to move from one frame to the next before it changes. Midjourney redraws every frame,
/// so still areas wobble a little, which the panel would show as sparkle.
const STEADY: i32 = 10;

/// The places with an intro, as their art-src folders are named
const PLACES: [&str; 11] = [
  "meridian-basins",
  "cargo-quay",
  "hydro-core",
  "nimbus-promenade",
  "skyrail-station",
  "apex-terraces",
  "solarium-atrium",
  "helix-vaults",
  "caldera-generator",
  "halcyon-vents",
  "groundswell",
];

const IMAGE_EXTENSIONS: [&str; 4] = ["png", "jpg", "jpeg", "webp"];
const CLIP_EXTENSIONS: [&str; 1] = ["mp4"];

fn main() {
  let args: Vec<String> = std::env::args().skip(1).collect();
  let result = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
    ["compare", place, shot] => compare(place, shot),
    ["make", place, shot, index] => index
      .parse()
      .map_err(|_| format!("{index} isn't an image number"))
      .and_then(|index| make(place, shot, index)),
    ["animate", place, shot, index] => parsed(index).and_then(|index| animate(place, shot, index, 0.0)),
    ["animate", place, shot, index, start] => {
      parsed(index).and_then(|index| animate(place, shot, index, start.parse().map_err(|_| format!("{start} isn't seconds"))?))
    }
    ["menu"] => PLACES.iter().try_for_each(|place| menu(place)),
    ["menu", place] => menu(place),
    ["frames", scene] => frames(scene),
    _ => Err("usage: plate compare <place> <shot> | make <place> <shot> <index> | animate <place> <shot> <index> [start] | menu [place] | frames <scene>".into()),
  };
  if let Err(error) = result {
    eprintln!("{error}");
    std::process::exit(1);
  }
}

fn parsed(index: &str) -> Result<u32, String> {
  index
    .parse()
    .map_err(|_| format!("{index} isn't an image number"))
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
  // a still plate replaces a moving one
  let _ = std::fs::remove_file(assets().join(format!("dmd/intro/{file_stem}_{shot}.gif")));
  println!(
    "Wrote {plate_name} from {}",
    path.file_name().unwrap().to_string_lossy()
  );

  let preview = source_folder(place, shot).join("preview.png");
  let scene_name = format!("dmd/intro/{file_stem}.scene");
  if shot == "start" && assets().join(&scene_name).is_file() {
    fit_scene(
      &assets().join(&scene_name),
      &plate_name,
      plate.height(),
      None,
    )?;
    fit_menu(&file_stem)?;
    let resources = resources();
    let scene =
      Scene::open(&resources, &scene_name).map_err(|error| format!("{scene_name}: {error}"))?;
    // the fade in done, the camera on its way, at rest, and at the end before the fade out
    let frames: Vec<RgbaImage> = [0.5, 1.5, 3.0, 3.6]
      .into_iter()
      .map(|time| {
        panel(&on_black(&scene.draw(
          WIDTH,
          HEIGHT,
          time,
          0,
          &Variables::new(),
          None,
        )))
      })
      .collect();
    save(&stacked(&frames), &preview)?;
    println!("Frames of {scene_name} at 0.5s, 1.5s, 3.0s and 3.6s, top to bottom.");
  } else if shot == "completion" && assets().join(format!("dmd/completion/{file_stem}.scene")).is_file() {
    let scene_name = format!("dmd/completion/{file_stem}.scene");
    let resources = resources();
    let scene =
      Scene::open(&resources, &scene_name).map_err(|error| format!("{scene_name}: {error}"))?;
    // the impact, the start plate fading, the overrun plate, and the camera on its way up
    let times = [0.2, 1.0, 1.7, 2.6, 4.2];
    let frames: Vec<RgbaImage> = times
      .into_iter()
      .map(|time| {
        panel(&on_black(&scene.draw(WIDTH, HEIGHT, time, 0, &Variables::new(), None)))
      })
      .collect();
    save(&stacked(&frames), &preview)?;
    println!("Frames of {scene_name} at 0.2s, 1.0s, 1.7s, 2.6s and 4.2s, top to bottom.");
  } else {
    save(&panel(&plate), &preview)?;
    println!("No intro scene plays it, so this is the whole plate.");
  }
  println!("{}", preview.display());
  Ok(())
}

/// The clip `index` of the newest video job made into a moving plate, and the place's intro playing it
fn animate(place: &str, shot: &str, index: u32, start: f32) -> Result<(), String> {
  let clips = newest_job(place, shot, &CLIP_EXTENSIONS)?;
  let (_, path) = clips
    .iter()
    .find(|(number, _)| *number == index)
    .ok_or_else(|| format!("The newest video job has no clip {index}."))?;
  let mut frames = clip_frames(path, &source_folder(place, shot).join("frames"), start)?;

  // one balance for every frame, from them all together
  let all = stacked_tight(&frames);
  let balance = Balance::of(&all);
  println!("{} frames, stretched {:.1}×.", frames.len(), balance.gain);
  for frame in &mut frames {
    balance.apply(frame);
    to_panel_levels(frame);
  }
  shared_palette(&mut frames);
  let mut held: Option<RgbaImage> = None;
  for frame in &mut frames {
    if let Some(held) = &held {
      steady(frame, held);
    }
    held = Some(frame.clone());
  }

  let file_stem = place.replace('-', "_");
  let plate_name = format!("dmd/intro/{file_stem}_{shot}.gif");
  write_gif(&frames, &assets().join(&plate_name))?;
  // a moving plate replaces a still one
  let _ = std::fs::remove_file(assets().join(format!("dmd/intro/{file_stem}_{shot}.png")));
  println!(
    "Wrote {plate_name} from {}",
    path.file_name().unwrap().to_string_lossy()
  );

  let scene_name = format!("dmd/intro/{file_stem}.scene");
  if !assets().join(&scene_name).is_file() {
    println!("No intro scene plays it.");
    return Ok(());
  }
  fit_scene(
    &assets().join(&scene_name),
    &plate_name,
    frames[0].height(),
    Some(frames.len()),
  )?;
  fit_menu(&file_stem)?;
  let resources = resources();
  let scene =
    Scene::open(&resources, &scene_name).map_err(|error| format!("{scene_name}: {error}"))?;
  let length = scene
    .timing
    .as_ref()
    .map_or(CLIP_SECONDS, |timing| timing.duration);
  let shown: Vec<RgbaImage> = (0..(length * CLIP_FPS as f32) as u32)
    .map(|frame| frame as f32 / CLIP_FPS as f32)
    .map(|time| {
      panel(&on_black(&scene.draw(
        WIDTH,
        HEIGHT,
        time,
        0,
        &Variables::new(),
        None,
      )))
    })
    .collect();
  let preview = source_folder(place, shot).join("preview.gif");
  write_gif(&shown, &preview)?;
  println!("{scene_name} playing it, as the panel shows it.");
  println!("{}", preview.display());
  Ok(())
}

/// The scene at a few moments, one above the next, as the panel shows it
fn frames(scene_name: &str) -> Result<(), String> {
  let resources = resources();
  let scene = Scene::open(&resources, scene_name).map_err(|error| format!("{scene_name}: {error}"))?;
  let length = scene.timing.as_ref().map_or(CLIP_SECONDS, |timing| timing.duration);
  let times: Vec<f32> = [0.1, 0.25, 0.4, 0.6, 0.9].into_iter().map(|part| part * length).collect();
  let shown: Vec<RgbaImage> = times
    .iter()
    .map(|time| panel(&on_black(&scene.draw(WIDTH, HEIGHT, *time, 0, &Variables::new(), None))))
    .collect();
  let out = Path::new(LOTKO).join("art-src/frames.png");
  save(&stacked(&shown), &out)?;
  let times: Vec<String> = times.iter().map(|time| format!("{time:.1}s")).collect();
  println!("{scene_name} at {}, top to bottom.", times.join(", "));
  println!("{}", out.display());
  Ok(())
}

/// Sets the place's mode select page to its intro's first frame, and writes the page, then the intro taking over from it
fn menu(place: &str) -> Result<(), String> {
  let file_stem = place.replace('-', "_");
  fit_menu(&file_stem)?;
  let resources = resources();
  let open = |name: &str| Scene::open(&resources, name).map_err(|error| format!("{name}: {error}"));
  let page = open(&format!("dmd/mode_select/{file_stem}.scene"))?;
  let intro = open(&format!("dmd/intro/{file_stem}.scene"))?;
  let draw = |scene: &Scene, time: f32| panel(&on_black(&scene.draw(WIDTH, HEIGHT, time, 0, &Variables::new(), None)));
  let frames = vec![draw(&page, 0.0), draw(&intro, 0.0), draw(&intro, 0.3), draw(&intro, 0.6), draw(&intro, 1.5)];
  let out = source_folder(place, "start").join("menu.png");
  save(&stacked(&frames), &out)?;
  println!("{}", out.display());
  Ok(())
}

/// Sets the mode select page's Plate layer to the intro's plate as the intro starts: the same image, at its first frame,
/// where the intro's camera starts, at full strength. Choosing the place then hands the page to the intro unchanged.
fn fit_menu(file_stem: &str) -> Result<(), String> {
  let read = |path: &Path| -> Result<Scene, String> {
    let source = std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    Scene::load(&source).map_err(|error| format!("{}: {error}", path.display()))
  };
  let intro_path = assets().join(format!("dmd/intro/{file_stem}.scene"));
  let page_path = assets().join(format!("dmd/mode_select/{file_stem}.scene"));
  // a plate for something that isn't chosen from the menu, such as a multiball, has no page
  if !page_path.is_file() {
    return Ok(());
  }
  let mut intro = read(&intro_path)?;
  let mut page = read(&page_path)?;
  let mut fill = plate_of(&mut intro)
    .ok_or_else(|| format!("{}: no layer named Plate", intro_path.display()))?
    .clone();
  for transform in &mut fill.transform {
    if let Transform::Translate(Prop::Keyframes(keyframes)) = transform {
      *transform = Transform::Translate(Prop::Fixed(keyframes.keys[0].value));
    }
  }
  if let FillNode::Image { frame: Some(frame), .. } = &mut fill.base {
    *frame = Prop::Fixed(0.0);
  }
  // the intro's fades are its own
  fill.adjust.clear();
  *plate_of(&mut page).ok_or_else(|| format!("{}: no layer named Plate", page_path.display()))? = fill;
  let saved = page.save().map_err(|error| format!("{}: {error}", page_path.display()))?;
  std::fs::write(&page_path, saved + "
").map_err(|error| format!("{}: {error}", page_path.display()))
}

/// The fill of the scene's layer named Plate
fn plate_of(scene: &mut Scene) -> Option<&mut frontbox_gfx::scene::Fill> {
  scene
    .layers
    .iter_mut()
    .filter_map(SceneLayer::as_display_mut)
    .find(|layer| layer.layer.name.as_deref() == Some("Plate"))
    .map(|layer| &mut layer.layer.fill)
}

/// The clip's frames from `start`, CLIP_SECONDS of them at CLIP_FPS, each scaled to the plate's width. ffmpeg writes them
/// to `folder` first, emptied each time.
fn clip_frames(clip: &Path, folder: &Path, start: f32) -> Result<Vec<RgbaImage>, String> {
  let _ = std::fs::remove_dir_all(folder);
  std::fs::create_dir_all(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
  let status = std::process::Command::new("ffmpeg")
    .args([
      "-v",
      "error",
      "-y",
      "-ss",
      &start.to_string(),
      "-t",
      &CLIP_SECONDS.to_string(),
      "-i",
    ])
    .arg(clip)
    .args(["-vf", &format!("fps={CLIP_FPS}")])
    .arg(folder.join("%04d.png"))
    .status()
    .map_err(|error| format!("ffmpeg: {error} (is it installed?)"))?;
  if !status.success() {
    return Err(format!("ffmpeg couldn't read {}", clip.display()));
  }
  let mut paths: Vec<PathBuf> = std::fs::read_dir(folder)
    .map_err(|error| format!("{}: {error}", folder.display()))?
    .filter_map(|entry| entry.ok().map(|entry| entry.path()))
    .collect();
  paths.sort();
  if paths.is_empty() {
    return Err(format!("{} has nothing from {start}s on.", clip.display()));
  }
  paths
    .iter()
    .map(|path| {
      let source = image::open(path)
        .map_err(|error| format!("{}: {error}", path.display()))?
        .to_rgba8();
      let height = (source.height() as f32 * WIDTH as f32 / source.width() as f32).round() as u32;
      Ok(imageops::resize(
        &source,
        WIDTH,
        height,
        FilterType::Lanczos3,
      ))
    })
    .collect()
}

/// Moves each channel to the middle of the values the panel shows at its level. The panel can't tell them apart, and
/// a frame keeps few enough colors for a GIF to hold exactly.
fn to_panel_levels(image: &mut RgbaImage) {
  let mut middle = [0u8; 256];
  for value in 0..=255u8 {
    let same: Vec<u8> = (0..=255u8)
      .filter(|&other| level(other) == level(value))
      .collect();
    middle[value as usize] = same[same.len() / 2];
  }
  for pixel in image.pixels_mut() {
    for channel in 0..3 {
      pixel.0[channel] = middle[pixel.0[channel] as usize];
    }
  }
}

/// Keeps the held frame's pixel wherever the new one hasn't moved more than STEADY in any channel, or
/// `PLATE_STEADY` if it's set: lower keeps small movement (bubbles), higher holds more of the frame still
fn steady(frame: &mut RgbaImage, held: &RgbaImage) {
  let steady: i32 = std::env::var("PLATE_STEADY")
    .ok()
    .and_then(|value| value.parse().ok())
    .unwrap_or(STEADY);
  for (pixel, before) in frame.pixels_mut().zip(held.pixels()) {
    if (0..3).all(|channel| (pixel.0[channel] as i32 - before.0[channel] as i32).abs() <= steady) {
      *pixel = *before;
    }
  }
}

/// Reduces every frame to one palette of 256 colors, at the panel's levels, made from a sample of them all. A GIF
/// holds 256 colors a frame, and one made for each frame would change from frame to frame, which flickers.
fn shared_palette(frames: &mut [RgbaImage]) {
  let rgb = |pixel: &Rgba<u8>| [0, 1, 2].map(|channel| pixel.0[channel] as f32);
  let sample: Vec<[f32; 3]> = frames
    .iter()
    .flat_map(|frame| frame.pixels().step_by(7).map(rgb))
    .collect();
  let mut palette = RgbaImage::from_fn(256, 1, |_, _| Rgba([0, 0, 0, 255]));
  for (pixel, color) in palette.pixels_mut().zip(self::palette(&sample, 256)) {
    pixel.0 = [
      color[0].round() as u8,
      color[1].round() as u8,
      color[2].round() as u8,
      255,
    ];
  }
  to_panel_levels(&mut palette);
  let colors: Vec<[f32; 3]> = palette.pixels().map(rgb).collect();
  let mut found = std::collections::HashMap::new();
  for pixel in frames.iter_mut().flat_map(|frame| frame.pixels_mut()) {
    let index = *found
      .entry([pixel.0[0], pixel.0[1], pixel.0[2]])
      .or_insert_with(|| nearest(&colors, &rgb(pixel)));
    let color = palette.get_pixel(index as u32, 0).0;
    pixel.0 = [color[0], color[1], color[2], pixel.0[3]];
  }
}

/// Frames as a GIF that plays once, each 1/CLIP_FPS of a second
fn write_gif(frames: &[RgbaImage], path: &Path) -> Result<(), String> {
  use image::codecs::gif::GifEncoder;
  use image::{Delay, Frame};
  if let Some(folder) = path.parent() {
    std::fs::create_dir_all(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
  }
  let failed = |error: &dyn std::fmt::Display| format!("{}: {error}", path.display());
  let file = std::fs::File::create(path).map_err(|error| failed(&error))?;
  let mut encoder = GifEncoder::new_with_speed(std::io::BufWriter::new(file), 10);
  let delay = Delay::from_numer_denom_ms(1000, CLIP_FPS);
  encoder
    .encode_frames(
      frames
        .iter()
        .map(|frame| Frame::from_parts(frame.clone(), 0, 0, delay)),
    )
    .map_err(|error| failed(&error))
}

/// Images one above the next with no gap, to be measured together
fn stacked_tight(images: &[RgbaImage]) -> RgbaImage {
  let width = images.iter().map(RgbaImage::width).max().unwrap_or(1);
  let height = images.iter().map(RgbaImage::height).sum::<u32>().max(1);
  let mut sheet = RgbaImage::new(width, height);
  let mut y = 0;
  for image in images {
    imageops::overlay(&mut sheet, image, 0, y as i64);
    y += image.height();
  }
  sheet
}

/// Points the scene's `Plate` layer at the plate. A moving plate (`frames` of them) plays its frames over the scene's
/// length and holds still. A still one tilts from its top to its bottom: the first and last keys of the layer's
/// `Translate`, keeping the way they go, so a scene changed to tilt up still does.
fn fit_scene(
  path: &Path,
  plate_name: &str,
  plate_height: u32,
  frames: Option<usize>,
) -> Result<(), String> {
  let failed = |error: &dyn std::fmt::Display| format!("{}: {error}", path.display());
  let source = std::fs::read_to_string(path).map_err(|error| failed(&error))?;
  let mut scene = Scene::load(&source).map_err(|error| failed(&error))?;
  let length = scene
    .timing
    .as_ref()
    .map_or(CLIP_SECONDS, |timing| timing.duration);
  let layer = scene
    .layers
    .iter_mut()
    .filter_map(SceneLayer::as_display_mut)
    .find(|layer| layer.layer.name.as_deref() == Some("Plate"))
    .ok_or_else(|| failed(&"no layer named Plate"))?;
  let FillNode::Image { name, frame, .. } = &mut layer.layer.fill.base else {
    return Err(failed(&"the Plate layer's fill isn't an image"));
  };
  *name = plate_name.to_string();
  *frame = frames.map(|count| {
    let keys = vec![
      Key::new(0.0, 0.0, Curve::Linear),
      Key::new(length, count as f32, Curve::Linear),
    ];
    Prop::Keyframes(Keyframes::new(keys, Cycle::Once))
  });
  if frames.is_some()
    && matches!(
      layer.layer.fill.transform.first(),
      Some(Transform::Translate(Prop::Keyframes(_)))
    )
  {
    layer.layer.fill.transform[0] = Transform::Translate(Prop::Fixed(Default::default()));
  }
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
    _ => {
      return Err(failed(
        &"the Plate layer's first transform isn't a Translate",
      ));
    }
  };
  let last = keyframes.keys.len() - 1;
  for index in [0, last] {
    let value = &mut keyframes.keys[index].value;
    let way = if value.y == 0.0 && index == last {
      -1.0
    } else {
      value.y.signum()
    };
    value.y = way * reach;
  }
  let saved = scene.save().map_err(|error| failed(&error))?;
  std::fs::write(path, saved + "\n").map_err(|error| failed(&error))?;
  println!(
    "The scene tilts over the plate's {} spare rows.",
    plate_height.saturating_sub(HEIGHT)
  );
  Ok(())
}

/// The images of the newest grid in the folder, by the number in their names
fn newest_grid(place: &str, shot: &str) -> Result<Vec<(u32, PathBuf)>, String> {
  newest_job(place, shot, &IMAGE_EXTENSIONS)
}

/// The files of the newest Midjourney job in the folder with one of the extensions, by the number in their names
fn newest_job(place: &str, shot: &str, extensions: &[&str]) -> Result<Vec<(u32, PathBuf)>, String> {
  let folder = source_folder(place, shot);
  let entries = std::fs::read_dir(&folder)
    .map_err(|_| format!("No images in {}: import some first.", folder.display()))?;
  let mut images: Vec<(String, u32, SystemTime, PathBuf)> = entries
    .filter_map(Result::ok)
    .filter_map(|entry| {
      let path = entry.path();
      let extension = path.extension()?.to_str()?.to_ascii_lowercase();
      if !extensions.contains(&extension.as_str()) {
        return None;
      }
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
  Ok(
    images
      .into_iter()
      .map(|(_, index, _, path)| (index, path))
      .collect(),
  )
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
    write!(
      f,
      "{}  {:>6.1}×  {:>9.1} {}",
      self.generated.balance(),
      self.stretch,
      plate.neighbors,
      percent(plate.off)
    )
  }
}

/// The columns `Reduced` and the intro are printed in, with the intro's line to compare against
fn print_heading() -> Result<(), String> {
  let intro = intro_measures()?;
  println!("       as generated            the plate");
  println!("       dark middle bright  stretch  neighbors  off");
  println!(
    "intro  {}  {:>6}   {:>9.1} {}",
    intro.balance(),
    "-",
    intro.neighbors,
    percent(intro.off)
  );
  Ok(())
}

/// The image scaled to the plate's width, then brought to the intro's balance of dark and bright, by the steps in
/// environments.md
fn reduce(path: &Path) -> Result<Reduced, String> {
  let source = image::open(path)
    .map_err(|error| format!("{}: {error}", path.display()))?
    .to_rgba8();
  // zoomed in, the middle of the image across, so the plate is taller and a camera has more to travel over
  let zoom: f32 = std::env::var("PLATE_ZOOM")
    .ok()
    .and_then(|value| value.parse().ok())
    .unwrap_or(1.0f32)
    .max(1.0);
  let kept = (source.width() as f32 / zoom).round() as u32;
  let source = imageops::crop_imm(&source, (source.width() - kept) / 2, 0, kept, source.height()).to_image();
  let height = (source.height() as f32 * WIDTH as f32 / source.width() as f32).round() as u32;
  let mut plate = imageops::resize(&source, WIDTH, height, FilterType::Lanczos3);
  let generated = Measures::of(&plate);
  let stretch = balance(&mut plate);
  let colors: usize = std::env::var("PLATE_COLORS")
    .ok()
    .and_then(|colors| colors.parse().ok())
    .unwrap_or(0);
  if colors > 0 {
    quantize(&mut plate, colors);
  }
  Ok(Reduced {
    plate,
    generated,
    stretch,
  })
}

/// Reduces the image to `count` colors, each pixel to its nearest, by k-means. An edge that fell partway through a
/// pixel was blended to a color between its two sides, and a small palette snaps it to one of them.
fn quantize(image: &mut RgbaImage, count: usize) {
  let pixels: Vec<[f32; 3]> = image
    .pixels()
    .map(|pixel| [0, 1, 2].map(|channel| pixel.0[channel] as f32))
    .collect();
  let palette = palette(&pixels, count);
  for (pixel, original) in image.pixels_mut().zip(&pixels) {
    let color = palette[nearest(&palette, original)];
    pixel.0 = [
      color[0].round() as u8,
      color[1].round() as u8,
      color[2].round() as u8,
      pixel.0[3],
    ];
  }
}

/// `count` colors that stand in for the pixels with the least error, by k-means
fn palette(pixels: &[[f32; 3]], count: usize) -> Vec<[f32; 3]> {
  // started from pixels spread evenly through the image's range of luminance
  let mut by_luminance = pixels.to_vec();
  by_luminance.sort_by(|a, b| {
    (a[0] * 0.2126 + a[1] * 0.7152 + a[2] * 0.0722)
      .total_cmp(&(b[0] * 0.2126 + b[1] * 0.7152 + b[2] * 0.0722))
  });
  let mut palette: Vec<[f32; 3]> = (0..count)
    .map(|index| by_luminance[(index * 2 + 1) * by_luminance.len() / (count * 2)])
    .collect();
  for _ in 0..12 {
    let mut sums = vec![([0.0f32; 3], 0usize); count];
    for pixel in pixels {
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
  palette
}

/// The palette color closest to the pixel
fn nearest(palette: &[[f32; 3]], pixel: &[f32; 3]) -> usize {
  (0..palette.len())
    .min_by(|&a, &b| distance(&palette[a], pixel).total_cmp(&distance(&palette[b], pixel)))
    .unwrap()
}

fn distance(a: &[f32; 3], b: &[f32; 3]) -> f32 {
  (0..3)
    .map(|channel| (a[channel] - b[channel]).powi(2))
    .sum()
}

/// Stretches the image's luminance so that half of it is dark and a tenth bright, as the intro is, keeping each
/// pixel's hue. Then lifts the darkest values to where the panel shows them, toward the image's shadow color, and
/// pushes saturation back up. Returns how much the luminance was stretched.
fn balance(plate: &mut RgbaImage) -> f32 {
  let balance = Balance::of(plate);
  balance.apply(plate);
  balance.gain
}

/// How an image is brought to the intro's balance, worked out from one image and applied to it, or from a clip's frames
/// together and applied to each, so the clip's light doesn't pump from frame to frame
struct Balance {
  shadow: [f32; 3],
  /// The image's median luminance, which becomes `target`
  middle: f32,
  target: f32,
  /// How much luminance is stretched around it
  gain: f32,
}

impl Balance {
  fn of(image: &RgbaImage) -> Self {
    let shadow = shadow_color(image);
    let mut sorted: Vec<f32> = image.pixels().map(luminance).collect();
    sorted.sort_by(f32::total_cmp);
    let at = |share: f32| sorted[((sorted.len() - 1) as f32 * share) as usize];
    let (middle, top) = (at(TARGET_DARK), at(1.0 - TARGET_BRIGHT));
    let target = middle_target();
    // the line through (middle, target) and (top, BRIGHT), not so steep that it posterizes a flat image, and never
    // shallower than the image's own: an image with more contrast than the intro's keeps it
    let gain = ((BRIGHT - target) / (top - middle).max(1.0)).clamp(1.0, 3.0);
    Self {
      shadow,
      middle,
      target,
      gain,
    }
  }

  fn apply(&self, plate: &mut RgbaImage) {
    let Self {
      shadow,
      middle,
      target: middle_to,
      gain,
    } = *self;
    for pixel in plate.pixels_mut() {
      let [r, g, b, a] = pixel.0.map(f32::from);
      let lum = luminance(pixel).max(1.0);
      // below a knee the line eases toward 0 rather than reaching it, so the darkest pixels keep their hue to be lifted
      const KNEE: f32 = 25.0;
      let line = middle_to + (lum - middle) * gain;
      let target = if line < KNEE {
        KNEE * ((line - KNEE) / KNEE).exp()
      } else {
        line
      };
      let scale = target / lum;
      let own = [r * scale, g * scale, b * scale];
      // a near-black pixel's hue is noise, and a dark image is lifted a long way (0, 3, 0 would become a pure green):
      // the darker it was to start with, the more it takes the shadow color at the same luminance
      let shadow_lum = (shadow[0] * 0.2126 + shadow[1] * 0.7152 + shadow[2] * 0.0722).max(0.01);
      let shadowed = shadow.map(|channel| channel * target / shadow_lum);
      let trusted = (r.max(g).max(b) / HUE_TRUSTED).min(1.0);
      let mut rgb =
        [0, 1, 2].map(|channel| shadowed[channel] + (own[channel] - shadowed[channel]) * trusted);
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
        // at the panel's first level, a channel a little under the brightest would go off while it shows, turning a
        // near-grey (26, 34, 34) into a teal: one close to the brightest shows with it
        let brightest = rgb.iter().cloned().fold(0.0, f32::max);
        rgb = rgb.map(|channel| {
          if channel >= brightest * 0.6 {
            channel.max(FIRST_LEVEL)
          } else {
            channel
          }
        });
      }
      pixel.0 = [rgb[0], rgb[1], rgb[2], a].map(|channel| channel.round().clamp(0.0, 255.0) as u8);
    }
  }
}

/// The hue of the image's shadows, with its brightest channel at 1: the average of its dark pixels that are bright
/// enough for their hue to be more than noise. Grey if it has none.
fn shadow_color(image: &RgbaImage) -> [f32; 3] {
  let (mut sum, mut count) = ([0.0f32; 3], 0);
  for pixel in image
    .pixels()
    .filter(|pixel| (20.0..DARK).contains(&luminance(pixel)))
  {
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
    let share = |test: &dyn Fn(f32) -> bool| {
      image
        .pixels()
        .filter(|pixel| test(luminance(pixel)))
        .count() as f32
        / count
    };
    let mut differences = 0.0;
    for y in 0..image.height() {
      for x in 1..image.width() {
        differences +=
          (luminance(image.get_pixel(x, y)) - luminance(image.get_pixel(x - 1, y))).abs();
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
    format!(
      "{} {}  {}",
      percent(self.dark),
      percent(self.middle),
      percent(self.bright)
    )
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
  let mut view = RgbaImage::from_pixel(
    image.width() * scale,
    image.height() * scale,
    Rgba([10, 10, 10, 255]),
  );
  let radius = (scale as f32 - 1.0) / 2.0;
  for (x, y, pixel) in image.enumerate_pixels() {
    let shown = [0, 1, 2]
      .map(|channel| ((level(pixel.0[channel]) as f32 / 63.0).powf(1.0 / 2.2) * 255.0) as u8);
    for dy in 0..scale {
      for dx in 0..scale {
        let from_center = ((dx as f32 + 0.5 - scale as f32 / 2.0).powi(2)
          + (dy as f32 + 0.5 - scale as f32 / 2.0).powi(2))
        .sqrt();
        if from_center <= radius {
          view.put_pixel(
            x * scale + dx,
            y * scale + dy,
            Rgba([shown[0], shown[1], shown[2], 255]),
          );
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
  let height = images
    .iter()
    .map(|image| image.height() + GAP)
    .sum::<u32>()
    .max(1);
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
  image
    .save(path)
    .map_err(|error| format!("{}: {error}", path.display()))
}

/// The game's content, with frontbox's fonts, which the places' names are drawn in
fn resources() -> Resources {
  let mut resources = Resources::new(assets());
  frontbox_display::add_bundle(&mut resources);
  resources
}

fn assets() -> PathBuf {
  Path::new(LOTKO).join("src/assets")
}

fn source_folder(place: &str, shot: &str) -> PathBuf {
  Path::new(LOTKO).join("art-src").join(place).join(shot)
}
