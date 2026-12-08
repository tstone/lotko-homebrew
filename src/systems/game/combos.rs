use std::collections::HashSet;

use frontbox_core::prelude::*;
use frontbox_lighting::prelude::*;
use frontbox_pinball::{ScoopBallEntered, ScoopEjected, ScoreExt, TurnPhase};
use frontbox_scene::{Completes, PlayableScene, ScenePlayer};
use frontbox_sound::{SoundSystem, SoundSystemExt};

use crate::hardware::lower_scoop::Lower;
use crate::hardware::main_shot::{MainShot, MainShotHit};
use crate::systems::game::{BlockedShots, COMBO_COLOR, flash_scene, points};
use crate::systems::speaker_rings::RingCountdown;
use crate::systems::{Callout, SayExt, sounds};

/// How long after a shot the next one continues a route
const WINDOW: Duration = Duration::from_secs(4);

/// Routes a player makes before the next shots stop pulsing, as by then they know how combos work
const HINTED_ROUTES: usize = 2;

/// Traffic routes (DESIGN.md, Combos): 2 and 3 shot routes made in a row, each paying once a game. Making all 6 is
/// Gridlock.
///
/// Each shot must come within [`WINDOW`] of the last, except that time in the left scoop doesn't count. A lift ramp
/// shot with the ramp up goes to the wireform, which breaks the route. Runs alongside modes and multiballs.
///
/// A shot the Steward has blocked ([`BlockedShots`], in Nimbus Promenade) can't be hit, so it breaks the route too, and
/// isn't shown as a shot to make next.
///
/// While the window is open, the hex rings of the shots that would make a route not yet made pulse pink, until the
/// player has made [`HINTED_ROUTES`] routes, and the speaker rings drain pink for as long as there's such a shot. A route made flashes its shots pink, each flash dimmer than the last.
///
/// Belongs in the player template.
#[derive(Clone)]
pub struct ComboSystem {
  routes: Routes,
  window_timer: Option<u64>,
  /// The ball went into the scoop during a route, which carries on once it's ejected
  in_scoop: bool,
  /// The pulse on the shots that continue a route
  next_scene: Option<ScenePlayer>,
  /// The window draining on the speaker rings, while a shot would continue a route
  rings: RingCountdown,
}

impl ComboSystem {
  pub fn new() -> Self {
    Self {
      routes: Routes::new(),
      window_timer: None,
      in_scoop: false,
      next_scene: None,
      rings: RingCountdown::new(),
    }
  }

  fn on_shot(&mut self, hit: &MainShotHit, ctx: &SystemContext) {
    self.cancel_window(ctx);
    if hit.ramp_up || ctx.states.get::<BlockedShots>().0.contains(&hit.shot) {
      self.routes.break_route();
      self.show_next_shots(ctx);
      return;
    }

    let made = self.routes.shot(hit.shot);
    self.open_window(ctx);
    for route in made {
      self.pay(route, ctx);
    }
    self.show_next_shots(ctx);
    if self.routes.take_gridlock() {
      log::info!("Combos: gridlock");
      ctx.add_points(points::GRIDLOCK);
      ctx.play_sfx(sounds::IMPACT_CINEMATIC_HEAVY);
      ctx.say(Callout::OakStay);
      let shots: Vec<&LightQ> = MainShot::ALL.iter().map(|shot| shot.hex_center()).collect();
      ctx.play_scene(&flash_scene(&LightQ::any(shots), COMBO_COLOR));
    }
  }

  fn pay(&mut self, route: Route, ctx: &SystemContext) {
    log::info!("Combos: {route:?}");
    ctx.add_points(if route.shots().len() > 2 {
      points::COMBO_LONG
    } else {
      points::COMBO
    });
    let shots: Vec<&LightQ> = route
      .shots()
      .iter()
      .flat_map(|shot| [shot.hex_center(), shot.hex_ring()])
      .collect();
    ctx.play_scene(&route_scene(&LightQ::any(shots)));
  }

  /// Opens the window for the next shot, draining the speaker rings if a shot would continue a route
  fn open_window(&mut self, ctx: &SystemContext) {
    self.window_timer = Some(ctx.timers.start(WindowClosed, WINDOW.once()));
    if self.next_shots(ctx).is_empty() {
      self.rings.stop(ctx);
    } else {
      self.rings.start(WINDOW, COMBO_COLOR, ctx);
    }
  }

  /// The shots that would continue a route not made yet, less any the Steward has blocked
  fn next_shots(&self, ctx: &SystemContext) -> Vec<MainShot> {
    let blocked = ctx.states.get::<BlockedShots>().0;
    self
      .routes
      .next_shots()
      .into_iter()
      .filter(|shot| !blocked.contains(shot))
      .collect()
  }

  /// Pulses the shots that continue the route while the window is open, or nothing
  fn show_next_shots(&mut self, ctx: &SystemContext) {
    if let Some(mut scene) = self.next_scene.take() {
      scene.stop(ctx);
    }
    let shots = self.next_shots(ctx);
    if shots.is_empty() || !self.routes.hinting() || (self.window_timer.is_none() && !self.in_scoop)
    {
      return;
    }
    let rings: Vec<&LightQ> = shots.iter().map(|shot| shot.hex_ring()).collect();
    self.next_scene = Some(ScenePlayer::started(
      next_shots_scene(&LightQ::any(rings)),
      ctx,
    ));
  }

  fn cancel_window(&mut self, ctx: &SystemContext) {
    if let Some(timer) = self.window_timer.take() {
      ctx.timers.cancel(timer);
    }
    self.rings.stop(ctx);
  }
}

impl System for ComboSystem {
  fn on_spawn(&mut self, ctx: &SystemContext) {
    // so the first route made isn't heard late, while its sound loads
    ctx
      .systems
      .with::<SoundSystem, _>(|sound| sound.preload_scene(route_scene(&LightQ::Every).scene()));
  }

  fn is_active(&self, ctx: &SystemContext) -> bool {
    ctx.states.is(TurnPhase::Active)
  }

  fn on_deactivate(&mut self, ctx: &SystemContext) {
    self.cancel_window(ctx);
    self.in_scoop = false;
    self.routes.break_route();
    self.show_next_shots(ctx);
    ctx.deactivate_light_declarations();
  }

  fn on_event(&mut self, event: &dyn Event, ctx: &SystemContext) {
    if let Some(hit) = event.downcast_ref::<MainShotHit>() {
      self.on_shot(hit, ctx);
    } else if event.is::<StateChanged<BlockedShots>>() {
      // a block coming down or lifting changes the shots that go on
      self.show_next_shots(ctx);
    } else if event.is::<WindowClosed>() {
      self.window_timer = None;
      self.rings.stop(ctx);
      self.routes.break_route();
      self.show_next_shots(ctx);
    } else if event.is::<ScoopBallEntered<Lower>>() && self.window_timer.is_some() {
      // the window waits while the ball is held
      self.cancel_window(ctx);
      self.in_scoop = true;
    } else if event.is::<ScoopEjected<Lower>>() && self.in_scoop {
      self.in_scoop = false;
      self.open_window(ctx);
    }
  }
}

/// A flash on `leds` with the sound of a route being made
fn route_scene(leds: &LightQ) -> PlayableScene<Completes> {
  completing_scene!("combos/route.scene", leds.clone()).variable("color", COMBO_COLOR)
}

/// A quick pulse on `leds`, over a mode's attention
fn next_shots_scene(leds: &LightQ) -> PlayableScene {
  scene!("combos/next_shots.scene", leds.clone()).variable("color", COMBO_COLOR)
}

#[derive(serde::Serialize, Event)]
struct WindowClosed;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Route {
  Interchange,
  ReturnTrip,
  ExpressLine,
  Roundabout,
  RingRoad,
  Cloverleaf,
}

impl Route {
  const ALL: [Route; 6] = [
    Self::Interchange,
    Self::ReturnTrip,
    Self::ExpressLine,
    Self::Roundabout,
    Self::RingRoad,
    Self::Cloverleaf,
  ];

  fn shots(self) -> &'static [MainShot] {
    use MainShot::*;
    match self {
      Self::Interchange => &[DomeRamp, LiftRamp],
      Self::ReturnTrip => &[LiftRamp, DomeRamp],
      Self::ExpressLine => &[LiftRamp, ArcRamp],
      Self::Roundabout => &[RightOrbit, RightOrbit],
      Self::RingRoad => &[RightOrbit, LiftRamp],
      Self::Cloverleaf => &[DomeRamp, LiftRamp, DomeRamp],
    }
  }

  /// Whether `shots` is this route, or contains it as shots in a row
  fn is_within(self, shots: &[MainShot]) -> bool {
    shots
      .windows(self.shots().len())
      .any(|window| window == self.shots())
  }
}

/// The route being driven, and the ones made this game
#[derive(Debug, Clone)]
struct Routes {
  /// The shots made in a row, the latest last, as far back as the longest route
  driven: Vec<MainShot>,
  made: HashSet<Route>,
  gridlock: bool,
}

impl Routes {
  fn new() -> Self {
    Self {
      driven: Vec::new(),
      made: HashSet::new(),
      gridlock: false,
    }
  }

  /// A shot continuing the route. Returns the routes it made for the first time, along with any 2 shot routes inside a
  /// 3 shot one that it made.
  fn shot(&mut self, shot: MainShot) -> Vec<Route> {
    self.driven.push(shot);
    if self.driven.len() > 3 {
      self.driven.remove(0);
    }

    let completed: Vec<Route> = Route::ALL
      .into_iter()
      .filter(|route| self.driven.ends_with(route.shots()))
      .collect();
    let made: Vec<Route> = Route::ALL
      .into_iter()
      .filter(|route| {
        !self.made.contains(route)
          && completed
            .iter()
            .any(|completed| route.is_within(completed.shots()))
      })
      .collect();
    self.made.extend(made.iter().copied());
    made
  }

  /// The shots that would make a route not yet made, after the shots made in a row
  fn next_shots(&self) -> Vec<MainShot> {
    let mut next = Vec::new();
    for route in Route::ALL {
      if self.made.contains(&route) {
        continue;
      }
      let shots = route.shots();
      for driven in 1..shots.len() {
        if self.driven.ends_with(&shots[..driven]) && !next.contains(&shots[driven]) {
          next.push(shots[driven]);
        }
      }
    }
    next
  }

  /// Whether the next shots are still shown, for a player new to combos
  fn hinting(&self) -> bool {
    self.made.len() < HINTED_ROUTES
  }

  fn break_route(&mut self) {
    self.driven.clear();
  }

  /// Whether every route has been made, the first time it's asked once they are
  fn take_gridlock(&mut self) -> bool {
    let gridlock = !self.gridlock && self.made.len() == Route::ALL.len();
    self.gridlock |= gridlock;
    gridlock
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use MainShot::*;

  #[test]
  fn a_route_flashes_with_its_sound() {
    let scene = route_scene(&LightQ::Every);
    assert_eq!(
      scene.scene().sound_names().collect::<Vec<_>>(),
      ["sounds/arp-hit1.mp3"]
    );
  }

  #[test]
  fn two_shots_in_a_row_make_a_route_once() {
    let mut routes = Routes::new();
    assert!(routes.shot(DomeRamp).is_empty());
    assert_eq!(routes.shot(LiftRamp), vec![Route::Interchange]);
    routes.break_route();
    routes.shot(DomeRamp);
    assert!(routes.shot(LiftRamp).is_empty());
  }

  #[test]
  fn a_three_shot_route_pays_the_two_shot_routes_inside_it() {
    let mut routes = Routes::new();
    routes.shot(DomeRamp);
    assert_eq!(routes.shot(LiftRamp), vec![Route::Interchange]);
    let made = routes.shot(DomeRamp);
    assert!(made.contains(&Route::Cloverleaf));
    assert!(made.contains(&Route::ReturnTrip));
  }

  #[test]
  fn the_next_shots_are_those_of_routes_not_made() {
    let mut routes = Routes::new();
    assert!(routes.next_shots().is_empty());
    routes.shot(DomeRamp);
    assert_eq!(routes.next_shots(), vec![LiftRamp]);
    routes.shot(LiftRamp);
    // Interchange is made, and Cloverleaf, Express Line and Return Trip go on from the lift ramp
    assert_eq!(routes.next_shots(), vec![DomeRamp, ArcRamp]);
  }

  #[test]
  fn the_next_shots_stop_showing_after_two_routes() {
    let mut routes = Routes::new();
    routes.shot(DomeRamp);
    routes.shot(LiftRamp);
    assert!(routes.hinting());
    routes.shot(DomeRamp);
    assert!(!routes.hinting());
  }

  #[test]
  fn the_next_shots_scene_loads() {
    next_shots_scene(&LightQ::Every);
  }

  #[test]
  fn a_broken_route_starts_over() {
    let mut routes = Routes::new();
    routes.shot(DomeRamp);
    routes.break_route();
    assert!(routes.shot(LiftRamp).is_empty());
  }

  #[test]
  fn making_every_route_is_gridlock_once() {
    let mut routes = Routes::new();
    for route in Route::ALL {
      routes.break_route();
      for shot in route.shots() {
        routes.shot(*shot);
      }
    }
    assert!(routes.take_gridlock());
    assert!(!routes.take_gridlock());
  }
}
