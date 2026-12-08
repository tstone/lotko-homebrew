use frontbox_core::prelude::*;
use frontbox_gfx::scene::Value;
use frontbox_pinball::GamePhase;
use frontbox_scene::prelude::*;
use frontbox_sound::{NowPlaying, Track};

/// How long after a track starts its credit shows: past its intro, once it's clearly playing
const CREDIT_AFTER: Duration = Duration::from_secs(6);
/// How long after a track starts its credit shows again, for a track that's still playing
const CREDIT_AGAIN_AFTER: Duration = Duration::from_secs(120);

/// Shows who a track is by, over the quest strip, a while after it starts during a game: `scene`, sent the track's
/// `title` (its file name without one), `artist` (empty when its track file doesn't say), and `credit`, the two on
/// one line. It shows again two minutes in, if the track is still playing. A track that starts outside a game, such as in the jukebox or attract, isn't credited, and one that
/// changes before its credit is due isn't either.
pub struct TrackCreditSystem {
  scene: PlayableScene<Completes>,
  credit: Option<ScenePlayer<Completes>>,
  /// The track playing as of the last change, by name
  playing: Option<String>,
  /// Runs out when the playing track's credit is due
  due_timer: Option<u64>,
  /// Whether the playing track's credit has shown once already
  shown: bool,
}

impl TrackCreditSystem {
  pub fn new(scene: PlayableScene<Completes>) -> Self {
    Self {
      scene,
      credit: None,
      playing: None,
      due_timer: None,
      shown: false,
    }
  }

  fn track_changed(&mut self, playing: Option<String>, ctx: &SystemContext) {
    if playing == self.playing {
      return;
    }
    self.stop(ctx);
    self.shown = false;
    if playing.is_some() {
      self.due_timer = Some(ctx.timers.start(CreditDue, CREDIT_AFTER.once()));
    }
    self.playing = playing;
  }

  fn show(&mut self, ctx: &SystemContext) {
    let Some(name) = &self.playing else {
      return;
    };
    if let Some(mut credit) = self.credit.take() {
      credit.stop(ctx);
    }
    if !self.shown {
      self.shown = true;
      let again = CREDIT_AGAIN_AFTER - CREDIT_AFTER;
      self.due_timer = Some(ctx.timers.start(CreditDue, again.once()));
    }
    let scene = credit_variables(name, &Track::of(name, &ctx.resources))
      .into_iter()
      .fold(self.scene.clone(), |scene, (variable, value)| {
        scene.variable(variable, value)
      });
    self.credit = Some(ScenePlayer::started(scene, ctx));
  }

  fn stop(&mut self, ctx: &SystemContext) {
    ctx.timers.cancel(self.due_timer.take());
    if let Some(mut credit) = self.credit.take() {
      credit.stop(ctx);
    }
  }
}

impl System for TrackCreditSystem {
  fn description() -> Option<&'static str> {
    Some("Shows who a track is by, a few seconds after it starts during a game, and again two minutes in")
  }

  fn is_active(&self, ctx: &SystemContext) -> bool {
    !ctx.states.is(GamePhase::None)
  }

  fn on_spawn(&mut self, ctx: &SystemContext) {
    // what's already playing when the game starts isn't credited
    self.playing = playing(&ctx.states.get::<NowPlaying>());
  }

  fn on_reactivate(&mut self, ctx: &SystemContext) {
    self.playing = playing(&ctx.states.get::<NowPlaying>());
  }

  fn on_deactivate(&mut self, ctx: &SystemContext) {
    self.stop(ctx);
  }

  fn on_event(&mut self, event: &dyn Event, ctx: &SystemContext) {
    if let Some(changed) = event.downcast_ref::<StateChanged<NowPlaying>>() {
      self.track_changed(playing(&changed.to), ctx);
    } else if event.is::<CreditDue>() {
      self.due_timer = None;
      self.show(ctx);
    }
  }
}

/// The name of the track playing, paused or not
fn playing(now_playing: &NowPlaying) -> Option<String> {
  now_playing.0.as_ref().map(|track| track.name.clone())
}

/// What the scene is sent for the track `name`
fn credit_variables(name: &str, track: &Track) -> [(&'static str, Value); 3] {
  let title = track.title.clone().unwrap_or_else(|| {
    std::path::Path::new(name)
      .file_stem()
      .map(|stem| stem.to_string_lossy().into_owned())
      .unwrap_or_else(|| name.to_string())
  });
  let artist = track.artist.clone().unwrap_or_default();
  let credit = match artist.is_empty() {
    true => title.clone(),
    false => format!("{artist} - {title}"),
  };
  [
    ("title", Value::from(title.as_str())),
    ("artist", Value::from(artist.as_str())),
    ("credit", Value::from(credit.as_str())),
  ]
}

/// Sent to itself when the playing track's credit is due
#[derive(serde::Serialize, Event)]
struct CreditDue;

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn a_credit_names_the_artist_and_title_or_the_file_alone() {
    let track = Track {
      title: Some("Wonder".into()),
      artist: Some("INZO".into()),
      ..Track::default()
    };
    let [_, _, (_, credit)] = credit_variables("music/wonder.mp3", &track);
    assert_eq!(credit, Value::from("INZO - Wonder"));
    let [(_, title), _, (_, credit)] = credit_variables("music/district.mp3", &Track::default());
    assert_eq!(title, Value::from("district"));
    assert_eq!(credit, Value::from("district"));
  }
}
