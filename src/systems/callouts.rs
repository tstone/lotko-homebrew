use frontbox_core::prelude::*;
use frontbox_sound::{CalloutRequest, SoundSystemExt};

use crate::steward::SpeakingScene;
use crate::systems::game::ModeManager;
use crate::systems::sounds;

/// How long a line about what just happened can wait for its turn before it's old news
const PASSING_LINE_WAIT: Duration = Duration::from_secs(3);

/// How often a joke is told when its moment comes up ([`Callout::now_and_then`])
const JOKE_CHANCE: f64 = 0.1;

macro_rules! callouts {
  ($($name:ident => $file:literal,)*) => {
    /// Everything the Steward can say. Each line is a file in `assets/callouts`, which is also its sound key.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Callout {
      $($name,)*
    }

    impl Callout {
      pub const ALL: &[Callout] = &[$(Self::$name,)*];

      pub fn key(self) -> &'static str {
        match self {
          $(Self::$name => $file,)*
        }
      }

      pub fn bytes(self) -> &'static [u8] {
        match self {
          $(Self::$name => include_bytes!(concat!("../assets/callouts/", $file, ".mp3")),)*
        }
      }
    }
  };
}

callouts! {
  // global moments
  GameStart => "steward-online",
  AllSystemsWithinOperationalTolerance => "all-systems-within-operational-tolerance",
  ContinuingCityMaintenance => "generic/continuing-city-maintenance",
  GrowthContained => "growth-contained",
  ThankYouForCooperation => "thank-you-for-cooperation",
  UnregisteredResident => "unregistered-resident",
  ErrorInvalidResident => "error-invalid-resident",
  RetrievalFailed => "retrieval-failed",
  ExtraBall => "extra-ball",
  SamePlayerShootAgain => "same-player-shoot-again",
  NewHighScore => "new-high-score",
  Downloading => "downloading",
  AdditionalContaminant => "additional-contaminant",
  AccessToCityRestricted => "generic/access-to-city-restricted",
  BiologicalContaminantIdentified => "generic/biological-contaminent-identified",
  StewardCoreBreached => "final/steward-core-breached",
  Alert => "generic/alert",
  Warning => "generic/warning",
  Scanning => "generic/scanning",
  CityScanComplete => "generic/city-scan-complete",
  SeekingBiologicalEntity => "generic/seeking-biological-entity",
  RestrictedArea => "generic/restricted-area",
  SkyrailUnavailable => "generic/skyrail-unavailable",

  // words for building lines with `say_all`
  One => "generic/one",
  Two => "generic/two",
  Three => "generic/three",
  Four => "generic/four",
  Five => "generic/five",
  Six => "generic/six",
  Seven => "generic/seven",
  Eight => "generic/eight",
  Of => "generic/of",

  // awards
  TwoMillion => "generic/two-million",
  ThreeMillion => "generic/three-million",
  FiveMillion => "generic/five-million",

  // side quests
  AirborneContaminantDetected => "side/airborne-contantaminant-detected",
  CameraNetworkOffline => "side/camera-network-offline",
  DecommissioningDrones => "side/decomissioning-drone",
  DecommissioningDroneOne => "side/decomissioning-drone-1",
  DecommissioningDroneTwo => "side/decomissioning-drone-2",
  DecommissioningDroneThree => "side/decomissioning-drone-3",
  DecommissioningDroneFour => "side/decomissioning-drone-4",
  DroneDisengaged => "side/drone-disengaged",
  SurveillanceEnabled => "side/surveillance-enabled",
  SentinelsDeployed => "side/sentinnels-deployed",
  DoubleScore => "double-score",

  // multiballs
  AdditionalDeployment => "additional-deployment",
  SeismicEventDetected => "multiball/seismic-event-detected",
  SeismicActivityAlert => "multiball/seismic-activity-alert",
  SeismicDamageIdentified => "multiball/seismic-damage-identified",

  // meridian basins
  CropContaminationDetected => "meridian/crop-contamination-detected",
  RootIntrusion => "meridian/root-intrusion",
  ChannelBreach => "meridian/channel-breach",
  BasinsReclassified => "meridian/basins-reclassified",
  MeridianBasinsUninhabitable => "meridian/meridian-basins-uninhabitable",

  // cargo quay
  UnregisteredCargoDetected => "unregisterd-cargo-detected",
  ShuttingDownCargoReceival => "shutting-down-cargo-receival",

  // hydro core
  CoolantCoreDropping => "hydro-core/coolant-core-dropping",
  CoreTemperatureRising => "hydro-core/core-temperature-rising",
  CoreOffline => "hydro-core/core-offline",
  HydroCoreOffline => "hydro-core/hydro-core-offline",

  // nimbus promenade
  PromenadeClosed => "nimbus/promenade-closed",
  WalkwaysWillBeSealed => "nimbus/walkways-will-be-sealed",
  WalkwayFourSealed => "nimbus/walkway-4-sealed",
  AccessToUpperCityRestricted => "nimbus/access-to-upper-city-restricted",
  NimbusPromenadeOffline => "nimbus/nimbus-promenade-offline",

  // skyrail station
  SkyrailServiceSuspended => "skyrail/skyrail-service-suspended",
  ClearThePlatform => "skyrail/clear-the-platform",
  The515IsDelayed => "skyrail/the-515-is-delayed",
  AllLinesAreNowClosed => "skyrail/all-lines-are-now-closed",
  SkyrailNetworkLost => "skyrail/skyrail-network-lost",

  // apex terraces
  ResidentsEvacuateNow => "apex/residents-evacuate-now",
  ThisIsAnExclusiveArea => "generic/this-is-an-exclusive-area",
  WarningStructuralConcern => "apex/warning-structural-concern",
  ApexTerracesOffline => "apex/apex-terraces-offline",

  // solarium atrium
  AtriumIntegrityVerified => "solarium/atrium-integrity-verified",
  AtriumIntegrityFailing => "solarium/atrium-integrity-failing",
  TestLabShutdownInitiated => "solarium/test-lab-shutdown-initiated",
  AtriumContainmentEnacted => "solarium/atrium-containment-enacted",
  TheScienceWillNotBeLost => "solarium/the-science-will-not-be-lost",

  // mini-wizards
  ContainmentNominal => "helix/containment-nominal",
  ContainmentBreach => "helix/containment-breach",
  FloodBarriersEngaged => "floodgates/flood-barriers-engaged",
  ShootTheRamps => "shoot-the-ramps",
  System67Invalid => "system-67-invalid",
  TrainDerailmentSubverting => "derailment/train-derailment-subverting",
  VentilationDisabled => "ventillation-disabled",

  // jokes, told now and then
  CenterDrainIsLit => "center-drain-is-lit",
  IAmNotADietCoke => "i-am-not-a-diet-coke",
  LePriceDropping => "le-price-dropping",
  ItsGonnaBeMe => "its-gonna-be-me",

  // the Oaks
  OakWake => "oak/wake",
  OakAgain => "oak/again",
  OakHold => "oak/hold",
  OakNotYet => "oak/not-yet",
  OakSoon => "oak/soon",
  OakExtraBall => "oak/extra-ball",
  OakShootAgain => "oak/shoot-again",
  OakReady => "oak/ready",
  OakStay => "oak/stay",
  OakHeartwood => "oak/heartwood",
  OakRise => "oak/rise",
  OakOurs => "oak/ours",
  OakDrink => "oak/drink",
  OakTheWayIsOpen => "oak/the-way-is-open",
  OakNothingIsYours => "oak/nothing-is-yours",
  OakOpenSky => "oak/open-sky",
  OakOpenTheGates => "oak/open-the-gates",
  OakDarkness => "oak/darkness",
  OakFall => "oak/fall",
  OakHigher => "oak/higher",
}

impl Callout {
  /// The word for a number from 1 to 8, the ones recorded
  pub fn number(n: u8) -> Option<Callout> {
    const NUMBERS: [Callout; 8] = [
      Callout::One,
      Callout::Two,
      Callout::Three,
      Callout::Four,
      Callout::Five,
      Callout::Six,
      Callout::Seven,
      Callout::Eight,
    ];
    NUMBERS.get((n as usize).checked_sub(1)?).copied()
  }

  /// Whether to tell a joke this time its moment comes up. One heard every time stops being funny.
  pub fn now_and_then() -> bool {
    rand::random_bool(JOKE_CHANCE)
  }

  /// Said by the Oaks rather than the Steward
  pub fn is_oak(self) -> bool {
    self.key().starts_with("oak/")
  }

  /// How the line is said. A run of the Steward's lines starts with the chime, and the Oaks have none. A passing line is
  /// dropped if it has to wait too long, and any other line takes the place of the passing lines waiting ahead of it.
  fn request(self) -> CalloutRequest {
    if self.is_oak() {
      return CalloutRequest::new(self.key()).priority(1);
    }
    let line = CalloutRequest::new(self.key()).lead_in(sounds::STEWARD_CHIME);
    if self.is_passing() {
      line.max_wait(PASSING_LINE_WAIT)
    } else {
      line.priority(1)
    }
  }

  /// Commentary on play, as opposed to a moment that the player should always hear
  fn is_passing(self) -> bool {
    matches!(
      self,
      Self::AllSystemsWithinOperationalTolerance
        | Self::ContinuingCityMaintenance
        | Self::ChannelBreach
        | Self::MeridianBasinsUninhabitable
        | Self::CoreTemperatureRising
        | Self::WalkwayFourSealed
        | Self::RestrictedArea
        | Self::The515IsDelayed
        | Self::ThisIsAnExclusiveArea
        | Self::WarningStructuralConcern
        | Self::LePriceDropping
        | Self::CenterDrainIsLit
        | Self::IAmNotADietCoke
        | Self::AtriumIntegrityFailing
        | Self::TestLabShutdownInitiated
        | Self::AtriumContainmentEnacted
        | Self::DroneDisengaged
        | Self::SeismicDamageIdentified
        | Self::System67Invalid
        | Self::One
        | Self::Two
        | Self::Three
        | Self::Four
        | Self::Five
        | Self::Six
        | Self::Seven
        | Self::Eight
    )
  }
}

pub trait SayExt {
  /// Have the Steward say a line. Lines are said one at a time, and `CalloutCompleted` reports the line's `key`. The
  /// Steward's own slide out on the DMD to say them ([`SpeakingScene`]), breaking down as high up the city as the
  /// current player has got.
  fn say(&self, line: Callout);

  /// [`say`](Self::say), for `ModeManager`, which `say` looks up for how far up the city the player has got and
  /// can't while it's the one saying it: says it as the Steward sounds at `route_step`
  fn say_at(&self, line: Callout, route_step: usize);

  /// Have the Steward say several lines back to back as one, such as "four", "of", "six". It's said the way the first
  /// is, and `CalloutCompleted` reports the first's `key`.
  fn say_all(&self, lines: &[Callout]);
}

impl<'a> SayExt for SystemContext<'a> {
  fn say(&self, line: Callout) {
    self.say_all(&[line]);
  }

  fn say_at(&self, line: Callout, route_step: usize) {
    say_all_at(self, &[line], route_step);
  }

  fn say_all(&self, lines: &[Callout]) {
    // out of a game, there's no route, and it's whole
    let route_step = self
      .systems
      .get::<ModeManager>()
      .map_or(0, |modes| modes.route_step());
    say_all_at(self, lines, route_step);
  }
}

/// [`SayExt::say_all`], as the Steward sounds at `route_step`. A line it can't make the Steward's scene for is still
/// said, without it.
fn say_all_at(ctx: &SystemContext, lines: &[Callout], route_step: usize) {
  let Some((first, rest)) = lines.split_first() else {
    return;
  };
  let mut request = rest
    .iter()
    .fold(first.request(), |request, line| request.then(line.key()));
  if !first.is_oak() {
    let keys: Vec<&str> = lines.iter().map(|line| line.key()).collect();
    match SpeakingScene::new(&ctx.resources, &keys, route_step) {
      Ok(scene) => request = request.scene(scene),
      Err(error) => log::error!("Couldn't make the Steward's scene for '{}': {error}", first.key()),
    }
  }
  ctx.play_callout(request);
}

#[cfg(test)]
mod tests {
  use std::collections::HashSet;

  use super::*;

  #[test]
  fn each_line_is_its_own_sound() {
    let keys: HashSet<_> = Callout::ALL.iter().map(|line| line.key()).collect();
    assert_eq!(keys.len(), Callout::ALL.len());
  }

  #[test]
  fn the_oaks_lines_are_their_own() {
    assert!(Callout::OakWake.is_oak());
    assert!(!Callout::GameStart.is_oak());
  }

  #[test]
  fn only_the_recorded_numbers_have_words() {
    assert_eq!(Callout::number(0), None);
    assert_eq!(Callout::number(1), Some(Callout::One));
    assert_eq!(Callout::number(8), Some(Callout::Eight));
    assert_eq!(Callout::number(9), None);
  }
}
