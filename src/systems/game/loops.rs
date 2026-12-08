use frontbox_core::prelude::*;
use frontbox_pinball::tags::Playfield;
use frontbox_pinball::{ScoopBallEntered, ScoopEjected, ScoopEntry, ScoreExt, ShotHit, TurnPhase};
use frontbox_sound::SoundSystemExt;

use crate::hardware::arc_ramp::{self, ArcRamp};
use crate::hardware::lower_scoop::{self, Lower};
use crate::hardware::{captive_ball, center_orbit, left_orbit, right_inlane};
use crate::leaderboards;
use crate::systems::game::points;
use crate::systems::{Callout, SayExt, sounds};

/// How soon a switch closing again is the same pass of the ball, not another
const SWITCH_DEDUPE: Duration = Duration::from_millis(250);

/// The captive ball's switches, which rattle, so no loop is broken by them
fn captive_ball_switches() -> [&'static str; 2] {
  [
    captive_ball::TARGET_SWITCH.name,
    captive_ball::REST_SWITCH.name,
  ]
}

/// Loops (DESIGN.md, Loops): routes the ball can be sent around again and again. Each time around one pays more, 2M,
/// then 3M, then 5M each after, and the streak on a loop breaks when the ball leaves it: it touches a playfield switch
/// that isn't on the loop, or takes too long to the next step. Each loop keeps its own streak.
///
/// The loops are in [`Loop`]. Each is a list of steps, with a time limit from one to the next. A loop is made when its
/// last step is reached. A loop whose last step is also its first carries straight on into the next time around.
///
/// Belongs in the player template.
#[derive(Clone)]
pub struct LoopSystem {
  trackers: Vec<Tracker>,
  /// Switches that closed in the last [`SWITCH_DEDUPE`]
  recent_switches: Vec<&'static str>,
}

impl LoopSystem {
  pub fn new() -> Self {
    Self {
      trackers: Loop::ALL.iter().map(|which| Tracker::new(*which)).collect(),
      recent_switches: Vec::new(),
    }
  }

  fn on_mark(&mut self, mark: Mark, ball_activity: bool, ctx: &SystemContext) {
    for tracker in &mut self.trackers {
      if let Some(streak) = tracker.on_mark(mark, ball_activity, ctx) {
        award(tracker.which, streak, ctx);
      }
    }
  }

  fn on_switch_closed(&mut self, switch: &Switch, ctx: &SystemContext) {
    // the arc ramp is followed by its shot, which knows a ball rolling back down the ramp from one going over
    if switch.name == arc_ramp::RAMP_OPTO.name || self.recent_switches.contains(&switch.name) {
      return;
    }
    self.recent_switches.push(switch.name);
    ctx
      .timers
      .start(SwitchSettled(switch.name), SWITCH_DEDUPE.once());
    self.on_mark(
      Mark::Switch(switch.name),
      switch.has_tag::<Playfield>(),
      ctx,
    );
  }

  fn reset(&mut self, ctx: &SystemContext) {
    for tracker in &mut self.trackers {
      tracker.break_streak(ctx);
    }
    self.recent_switches.clear();
  }
}

impl System for LoopSystem {
  fn is_active(&self, ctx: &SystemContext) -> bool {
    ctx.states.is(TurnPhase::Active)
  }

  fn on_deactivate(&mut self, ctx: &SystemContext) {
    self.reset(ctx);
  }

  fn on_event(&mut self, event: &dyn Event, ctx: &SystemContext) {
    if let Some(closed) = event.downcast_ref::<SwitchClosed>() {
      self.on_switch_closed(&closed.switch, ctx);
    } else if let Some(SwitchSettled(name)) = event.downcast_ref::<SwitchSettled>() {
      self.recent_switches.retain(|recent| recent != name);
    } else if event.is::<ShotHit<ArcRamp>>() {
      self.on_mark(Mark::ArcRamp, true, ctx);
    } else if event.is::<ScoopEjected<Lower>>() {
      self.on_mark(Mark::ScoopEjected, false, ctx);
    } else if let Some(enter) = event.downcast_ref::<ScoopBallEntered<Lower>>()
      && enter.entry == ScoopEntry::Direct
    {
      self.on_mark(Mark::ScoopDirectEntry, true, ctx);
    } else if let Some(StepTimedOut(which)) = event.downcast_ref::<StepTimedOut>()
      && let Some(tracker) = self
        .trackers
        .iter_mut()
        .find(|tracker| tracker.which == *which)
    {
      tracker.timer = None;
      tracker.break_streak(ctx);
    }
  }
}

/// The loops the ball can be sent around
#[derive(serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Loop {
  /// The reflex shot: straight off the lower scoop's eject and up the arc ramp, which feeds the subway back to the
  /// scoop
  Reflex,
  /// Up the arc ramp, down its wireform to the right inlane, and up the ramp again off the right flipper
  ArcRamp,
  /// From the upper flipper around the loop back to it, which only the left orbit's upper switch sees. A left orbit
  /// shot crosses that switch too, so it's a loop when the ball crosses it again with nothing between.
  Upper,
  /// Up the center orbit, around and down the left orbit, and up the center orbit again
  Center,
}

impl Loop {
  const ALL: [Loop; 4] = [Self::Reflex, Self::ArcRamp, Self::Upper, Self::Center];

  /// What the ball does to go around, in order
  fn steps(self) -> Vec<Mark> {
    match self {
      Self::Reflex => vec![Mark::ScoopEjected, Mark::ArcRamp],
      Self::ArcRamp => vec![
        Mark::ArcRamp,
        Mark::Switch(right_inlane::SWITCH.name),
        Mark::ArcRamp,
      ],
      Self::Upper => vec![
        Mark::Switch(left_orbit::UPPER_SWITCH.name),
        Mark::Switch(left_orbit::UPPER_SWITCH.name),
      ],
      Self::Center => vec![
        Mark::Switch(center_orbit::SWITCH.name),
        Mark::Switch(left_orbit::SWITCH.name),
        Mark::Switch(center_orbit::SWITCH.name),
      ],
    }
  }

  /// The longest from one step to the next. Each is a guess to tune on the machine.
  fn within(self) -> Duration {
    match self {
      Self::Reflex => Duration::from_secs(2),
      Self::ArcRamp => Duration::from_secs(2),
      Self::Upper => Duration::from_secs(3),
      Self::Center => Duration::from_millis(2500),
    }
  }

  /// Switches the ball can touch going around without leaving the loop, besides the captive ball's
  fn allowed(self) -> Vec<&'static str> {
    match self {
      // into the subway and the scoop, and back out
      Self::Reflex => vec![arc_ramp::SUBWAY_OPTO.name, lower_scoop::OPTO.name],
      Self::Center => vec![center_orbit::SPINNER_OPTO.name],
      Self::ArcRamp | Self::Upper => vec![],
    }
  }
}

/// Pays the `streak`th time around `which`, and puts it on the board
fn award(which: Loop, streak: usize, ctx: &SystemContext) {
  let award = points::LOOP_AWARDS[(streak - 1).min(points::LOOP_AWARDS.len() - 1)];
  log::info!("Loops: {which:?} loop {streak} for {award}");
  leaderboards::submit(&leaderboards::LOOP_CHAMPION, streak as u32, ctx);
  ctx.add_points(award);
  ctx.play_sfx(sounds::ARP_HIT1);
  ctx.say(match streak {
    1 => Callout::TwoMillion,
    2 => Callout::ThreeMillion,
    _ => Callout::FiveMillion,
  });
}

/// One loop's way around, and its streak
#[derive(Clone)]
struct Tracker {
  which: Loop,
  /// Steps reached toward the next time around
  progress: usize,
  /// Times around without leaving the loop
  streak: usize,
  /// Running from one step until the next is due
  timer: Option<u64>,
}

impl Tracker {
  fn new(which: Loop) -> Self {
    Self {
      which,
      progress: 0,
      streak: 0,
      timer: None,
    }
  }

  /// Takes in what the ball did, which is `ball_activity` when it means the ball is somewhere. Returns the streak when
  /// it made the loop.
  fn on_mark(&mut self, mark: Mark, ball_activity: bool, ctx: &SystemContext) -> Option<usize> {
    let steps = self.which.steps();
    if steps[self.progress] == mark {
      return self.advance(ctx);
    }
    let allowed = match mark {
      Mark::Switch(name) => {
        captive_ball_switches().contains(&name) || self.which.allowed().contains(&name)
      }
      _ => false,
    };
    if allowed || !ball_activity {
      return None;
    }
    // somewhere off the loop, or starting it over
    self.break_streak(ctx);
    if steps[0] == mark {
      self.progress = 0;
      return self.advance(ctx);
    }
    None
  }

  fn advance(&mut self, ctx: &SystemContext) -> Option<usize> {
    let steps = self.which.steps();
    self.progress += 1;
    let mut made = None;
    if self.progress == steps.len() {
      self.streak += 1;
      made = Some(self.streak);
      // the last step starts the next time around when it's also the first
      self.progress = if steps.first() == steps.last() { 1 } else { 0 };
    }
    ctx.timers.cancel(self.timer.take());
    if self.progress > 0 {
      self.timer = Some(
        ctx
          .timers
          .start(StepTimedOut(self.which), self.which.within().once()),
      );
    }
    made
  }

  fn break_streak(&mut self, ctx: &SystemContext) {
    ctx.timers.cancel(self.timer.take());
    if self.streak > 0 {
      log::info!("Loops: {:?} broken after {}", self.which, self.streak);
    }
    self.progress = 0;
    self.streak = 0;
  }
}

/// Something the ball did that a loop can be made of
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mark {
  Switch(&'static str),
  /// A shot up the arc ramp
  ArcRamp,
  /// The lower scoop kicked its ball out
  ScoopEjected,
  /// A ball came into the lower scoop through its front
  ScoopDirectEntry,
}

/// A loop's next step didn't come in time
#[derive(serde::Serialize, Event)]
struct StepTimedOut(Loop);

/// A switch has been closed long enough that closing again is another pass of the ball
#[derive(serde::Serialize, Event)]
struct SwitchSettled(&'static str);

#[cfg(test)]
mod tests {
  use super::*;
  use crate::hardware::drop_bank;

  fn switch(definition: &SwitchDefinition) -> Mark {
    Mark::Switch(definition.name)
  }

  /// Feeds `marks` to `tracker`, and returns the streaks it made. The captive ball's rest switch and the eject are the
  /// only marks that aren't ball activity.
  fn run(tracker: &mut Tracker, marks: &[Mark], context: &TestContext) -> Vec<usize> {
    marks
      .iter()
      .filter_map(|mark| {
        let ball_activity =
          !matches!(mark, Mark::ScoopEjected) && *mark != switch(&captive_ball::REST_SWITCH);
        tracker.on_mark(*mark, ball_activity, &context.sys_ctx())
      })
      .collect()
  }

  #[test]
  fn the_arc_ramp_loop_counts_each_time_back_up_the_ramp() {
    let context = TestContext::default();
    let mut tracker = Tracker::new(Loop::ArcRamp);
    let inlane = switch(&right_inlane::SWITCH);
    let around = [Mark::ArcRamp, inlane, Mark::ArcRamp, inlane, Mark::ArcRamp];
    assert_eq!(run(&mut tracker, &around, &context), [1, 2]);

    // off the loop, and starting over
    let drop = switch(&drop_bank::TARGET1);
    assert_eq!(
      run(
        &mut tracker,
        &[drop, Mark::ArcRamp, inlane, Mark::ArcRamp],
        &context
      ),
      [1]
    );
  }

  #[test]
  fn the_upper_loop_is_the_upper_switch_twice_with_nothing_between() {
    let context = TestContext::default();
    let mut tracker = Tracker::new(Loop::Upper);
    let upper = switch(&left_orbit::UPPER_SWITCH);
    // a left orbit shot to the upper flipper, then around the loop twice
    let marks = [switch(&left_orbit::SWITCH), upper, upper, upper];
    assert_eq!(run(&mut tracker, &marks, &context), [1, 2]);
  }

  #[test]
  fn the_center_loop_lets_the_spinner_and_the_captive_ball_by() {
    let context = TestContext::default();
    let mut tracker = Tracker::new(Loop::Center);
    let (center, left) = (switch(&center_orbit::SWITCH), switch(&left_orbit::SWITCH));
    let marks = [
      center,
      switch(&center_orbit::SPINNER_OPTO),
      left,
      switch(&captive_ball::TARGET_SWITCH),
      switch(&captive_ball::REST_SWITCH),
      center,
      left,
      center,
    ];
    assert_eq!(run(&mut tracker, &marks, &context), [1, 2]);
  }

  #[test]
  fn the_reflex_shot_counts_off_each_eject_through_the_subway() {
    let context = TestContext::default();
    let mut tracker = Tracker::new(Loop::Reflex);
    let back_to_the_scoop = [switch(&arc_ramp::SUBWAY_OPTO), switch(&lower_scoop::OPTO)];
    let mut marks = vec![Mark::ScoopEjected, Mark::ArcRamp];
    marks.extend(back_to_the_scoop);
    marks.extend([Mark::ScoopEjected, Mark::ArcRamp]);
    assert_eq!(run(&mut tracker, &marks, &context), [1, 2]);

    // into the scoop through its front breaks it
    let marks = [Mark::ScoopDirectEntry, Mark::ScoopEjected, Mark::ArcRamp];
    assert_eq!(run(&mut tracker, &marks, &context), [1]);
  }

  #[test]
  fn each_loop_keeps_its_own_streak() {
    let context = TestContext::default();
    let mut arc = Tracker::new(Loop::ArcRamp);
    let mut upper = Tracker::new(Loop::Upper);
    let inlane = switch(&right_inlane::SWITCH);
    let up = switch(&left_orbit::UPPER_SWITCH);
    let marks = [Mark::ArcRamp, inlane, Mark::ArcRamp, up, up];
    assert_eq!(run(&mut arc, &marks, &context), [1]);
    assert_eq!(run(&mut upper, &marks, &context), [1]);
  }
}
