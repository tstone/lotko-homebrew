use frontbox_console::WebTracer;
use frontbox_core::prelude::*;
use frontbox_display::{DisplayDefinition, DisplaySystem, WarningSystem};
use frontbox_dmd::{PanelType, Pin2Dmd};
use frontbox_lighting::prelude::*;
use frontbox_pinball::*;
use frontbox_sound::{MusicSystem, SoundSystem};
use std::io::Write;

mod configs;
#[macro_use]
mod led_scenes;
mod systems;
use systems::*;
mod hardware;
mod helix;
mod leaderboards;
pub mod menu;
mod meridian;
mod metrics;
mod roots;
mod steward;

use hardware::*;

use crate::hardware::cabinet::*;
use crate::menu::MENU;
use crate::systems::dmd::*;
use crate::systems::game::*;
use crate::systems::non_game::*;
use crate::systems::speaker_rings::SpeakerRingsSystem;

/// The game type where everyone plays together, as the menu names it
const CO_OP_GAME_TYPE: &str = "Co-op";

/// What lotko's scenes draw with, beyond its content folder: frontbox's bundle, and the roots, the Steward, the vats and the
/// basins
pub fn add_resources(resources: &mut Resources) {
  frontbox_display::add_bundle(resources);
  resources.add::<frontbox_scene::ShapeGenerators>(
    roots::RootGenerator::NAME,
    std::sync::Arc::new(roots::RootGenerator),
  );
  resources.add::<frontbox_scene::ShapeGenerators>(
    roots::RootLeavesGenerator::NAME,
    std::sync::Arc::new(roots::RootLeavesGenerator),
  );
  resources.add::<frontbox_scene::ImageGenerators>(
    steward::StewardGenerator::NAME,
    std::sync::Arc::new(steward::StewardGenerator),
  );
  resources.add::<frontbox_scene::ImageGenerators>(
    helix::VatGenerator::NAME,
    std::sync::Arc::new(helix::VatGenerator),
  );
  resources.add::<frontbox_scene::ImageGenerators>(
    meridian::BasinGenerator::NAME,
    std::sync::Arc::new(meridian::BasinGenerator),
  );
}

#[tokio::main]
async fn main() {
  let virtual_mode = std::env::var("VIRTUAL").is_ok();

  env_logger::Builder::from_default_env()
    .format(|buf, record| {
      writeln!(
        buf,
        "[{} {}] {}\r",
        buf.timestamp_millis(),
        record.level(),
        record.args()
      )
    })
    .init();

  App::new(BootConfig {
    platform: if virtual_mode {
      Platform::Virtual
    } else {
      Platform::Neuron {
        io_net_port_path: "/dev/serial/by-id/usb-FAST_Pinball_Neuron_Controller_E663A0079B4DB637-if00",
        exp_port_path: "/dev/serial/by-id/usb-FAST_Pinball_Neuron_Controller_E663A0079B4DB637-if02",
        watchdog_interval: Duration::from_millis(1500),
      }
    },
    io_network: io_network(),
    exp_network: exp_network(),
    system_interval: Duration::from_millis(67),
    // fixed on the machine so release and debug builds share settings, wherever each was built
    config_path: Some(if virtual_mode {
      concat!(env!("CARGO_MANIFEST_DIR"), "/operator_config.toml").into()
    } else {
      "/userdata/home/armsom/operator_config.toml".into()
    }),
    metrics_path: Some(if virtual_mode {
      concat!(env!("CARGO_MANIFEST_DIR"), "/metrics.redb").into()
    } else {
      "/userdata/home/armsom/metrics.redb".into()
    }),
    // checked into git, so read from the checkout that was built, on the machine too
    content_path: Some(concat!(env!("CARGO_MANIFEST_DIR"), "/src/assets").into()),
    ..Default::default()
  })
  .configure(|app| {
    add_resources(app.resources());

    let ball_save_scene = scene!("ball_save.scene");

    app.plane(app_plane!(planes::PLAYFIELD));
    app.plane(app_plane!(planes::ARC_RAMP));
    app.plane(app_plane!(planes::BACKBOX_PANEL));
    app.plane(app_plane!(planes::BACKBOARD));
    app.plane(app_plane!(planes::CABINET_FRONT));
    app.plane(app_plane!(planes::CABINET_LEFT));
    app.plane(app_plane!(planes::CABINET_RIGHT));

    let console = WebTracer::new();

    // core
    app.system(SceneSystem::new());
    app.system(LayeredLightManager::new());
    app.system(SoundSystem::new("Sound Blaster"));
    app.system(MusicSystem::new());
    // who a track is by, over the quest strip, a few seconds into it during a game
    if let Some(scene) = completing_dmd_scene(
      app.resources(),
      "dmd/now_playing.scene",
      NOW_PLAYING_DMD_LAYER,
    ) {
      app.system(TrackCreditSystem::new(scene));
    }
    app.system(credits());
    app.system(
      CoinDoorSystem::new(coin_door::OPEN_SWITCH.name).menu_buttons(MenuButtonSwitches {
        back: coin_door::MENU_GREEN_SWITCH.name,
        select: coin_door::MENU_BLACK_SWITCH.name,
        inc: coin_door::MENU_RED_R_SWITCH.name,
        dec: coin_door::MENU_RED_L_SWITCH.name,
      }),
    );
    app.system(SoundLoaderSystem::new());
    app.system(Multi::new(
      "switch combos",
      vec![
        quit_game_combo(vec![
          &cabinet::LEFT_FLIPPER_SWITCH1,
          &start_button::SWITCH,
        ]),
        cabinet::double_flip_combo(),
      ],
    ));

    // dmd
    app.system(DisplaySystem::new().display(
      DisplayDefinition::new(DMD, Pin2Dmd::new(DMD_WIDTH, DMD_HEIGHT, PanelType::Rgb)).mirror(
        // 320 x 80mm, centered between the speaker rings
        console.display_view().on(
          &planes::BACKBOX_PANEL,
          Vec2::new(7.325, 2.425),
          Vec2::new(12.6, 3.15),
        ),
      ),
    ));
    // for writing scenes, so not in a build that's played
    let editor_preview = cfg!(debug_assertions).then(|| console.editor_preview());
    app.tracer(console);
    app.system(OperatorMenuSystem::new(&MENU));
    app.system(DmdOperatorMenuScreenSystem::new());
    app.system(SwitchTestSystem::new());
    app.system(SwitchTestScreenSystem::new());
    app.system(MetricsReportSystem::new());
    app.system(DmdMetricsReportScreenSystem::new());
    app.system(
      AttractSystem::new(vec![
        AttractScreen::Scene("attract/neon_blue.scene"),
        AttractScreen::PressStart,
        AttractScreen::Scene("attract/spore.scene"),
        AttractScreen::LastScore(0),
        AttractScreen::LastScore(1),
        AttractScreen::LastScore(2),
        AttractScreen::LastScore(3),
        AttractScreen::Leaderboards,
        AttractScreen::Scene("attract/fast_frontbox_logos.scene"),
      ])
      .press_start_scene("attract/press_start.scene")
      .last_score_scene("attract/last_score.scene")
      .leaderboard_scene("attract/leaderboard.scene")
      .flippers(&LEFT_FLIPPER_SWITCH1, &RIGHT_FLIPPER_SWITCH1)
      .z(BASE_DMD_LAYER),
    );
    app.system(PointsScreenSystem::new().z(BASE_DMD_LAYER));
    app.system(DmdFlavorPanel::new());
    app.system(StatusPagesSystem::new(
      &LEFT_FLIPPER_SWITCH1,
      &RIGHT_FLIPPER_SWITCH1,
    ));
    app.system(WarningSystem::new());
    app.system(InitialsEntryScreenSystem::new().z(INITIALS_ENTRY_DMD_LAYER));
    app.system(ProgramMenuScreenSystem::new().z(INITIALS_ENTRY_DMD_LAYER));
    app.system(JukeboxScreenSystem::new().z(INITIALS_ENTRY_DMD_LAYER));

    // before the scoops, which report a ball left in them at boot to it
    app.system(
      StandardBallManager::builder(
        [
          trough::SWITCH1.name,
          trough::SWITCH2.name,
          trough::SWITCH3.name,
          trough::SWITCH4.name,
          trough::SWITCH5.name,
          // trough::SWITCH6.name, -- off by one ala opto
        ],
        trough::COIL.name,
      )
      .plunge_lane(plunge_lane::SWITCH.name)
      .re_enter_timeout(Duration::from_millis(1200))
      .ball_present_scene(scene!("plunge_lane.scene"))
      .autoplunger(plunge_lane::COIL.name)
      .launch_button(action_button::SWITCH.q())
      .launch_ready_scene(scene!("launch_ready.scene"))
      .build(),
    );

    // hardware ops
    app.system(drop_bank::system());
    app.system(drop_bank::PaddleSystem);
    app.system(lower_scoop::system());
    app.system(lower_scoop::LowerScoopFeedback);
    app.system(dome_ramp::system());
    app.system(lift_ramp::LiftRampSystem::new());
    app.system(lift_ramp::system());
    app.system(rear_scoop::system());
    app.system(left_orbit::system());
    app.system(center_orbit::system());
    app.system(center_orbit::CenterSpinnerSystem);
    app.system(right_orbit::system());
    app.system(arc_ramp::system());
    app.system(arc_ramp::subway_system());
    app.system(vspinner::VerticalSpinner::new());
    app.system(captive_ball::system());
    app.system(main_shot::MainShotSystem::new());
    app.system(left_outlane::LeftOutlaneSystem::new());
    app.system(right_outlane::RightOutlaneSystem::new());
    app.system(right_pass_lane::RightPassLaneSystem::new());
    app.system(slingshots::SlingshotSystem::new());

    // game
    app.system(PlayfieldDrivers::new(DriverQ::tag::<
      frontbox_pinball::tags::Playfield,
    >()));
    app.routine::<TurnEnding>(routine![EndOfBallSystem, BonusSystem, TurnEndScoreSystem]);
    app.routine::<BallDraining>(routine![BallSaveSystem, OutlaneSaveSystem]);
    app.routine::<GameEnding>(routine![EndOfBallSystem, FinalScoreBoardsSystem, LeaderboardsSystem]);
    // the coin door's interlock cuts the high voltage while it's open
    app.routine::<frontbox_core::provided::VoltageDropping>(routine![CoinDoorSystem]);

    // ball search
    app.system(
      BallSearchSystem::new(SwitchQ::tag::<frontbox_pinball::tags::Playfield>())
        .hold_switches(SwitchQ::names([
          cabinet::LEFT_FLIPPER_SWITCH1.name,
          cabinet::RIGHT_FLIPPER_SWITCH1.name,
        ]))
        .coils(DriverQ::names([
          pop_cluster::left::COIL.name,
          pop_cluster::upper_right::COIL.name,
          pop_cluster::lower_right::COIL.name,
          slingshots::LEFT_COIL.name,
          slingshots::RIGHT_COIL.name,
        ])),
    );
    app.routine::<BallSearching>(routine![
      ScoopSystem<lower_scoop::Lower>,
      ScoopSystem<rear_scoop::Rear>,
      lift_ramp::LiftRampSystem,
      DropBankSystem<drop_bank::Bank>,
    ]);

    app.system(
      leaderboards::system(if virtual_mode {
        concat!(env!("CARGO_MANIFEST_DIR"), "/leaderboards.toml")
      } else {
        "/userdata/home/armsom/leaderboards.toml"
      })
      .initials_entry(
        LEFT_FLIPPER_SWITCH1.q(),
        RIGHT_FLIPPER_SWITCH1.q(),
        SwitchQ::any(vec![&start_button::SWITCH.q(), &action_button::SWITCH.q()]),
      ),
    );
    app.system(EndOfBallSystem::new());
    app.system(FinalScoreBoardsSystem::new());
    app.system(BallTimeSystem::new());
    app.system(GameGreeting::new());
    app.system(TiltPresenter::new());
    app.system(
      GameSelectSystem::new(STANDARD_GAME_TYPE)
        .menu_program(JukeboxSystem::menu_program())
        .menu_opens_when_held(&action_button::SWITCH, Duration::from_millis(1250))
        .menu_opens_when_held(&LEFT_FLIPPER_SWITCH1, Duration::from_millis(2500))
        .menu_switches(
          LEFT_FLIPPER_SWITCH1.q(),
          RIGHT_FLIPPER_SWITCH1.q(),
          start_button::SWITCH.q().or(action_button::SWITCH.q()),
        ),
    );
    app.system(
      JukeboxSystem::new()
        .browse_switches(LEFT_FLIPPER_SWITCH1.q(), RIGHT_FLIPPER_SWITCH1.q())
        .play_switch(start_button::SWITCH.q().or(action_button::SWITCH.q()))
        // as the menu opens, and more
        .ends_when_held(&action_button::SWITCH, Duration::from_millis(1250))
        .ends_when_held(&start_button::SWITCH, Duration::from_millis(1250))
        .ends_when_held(&LEFT_FLIPPER_SWITCH1, Duration::from_millis(2500))
        .ends_when_held(
          vec![&LEFT_FLIPPER_SWITCH1, &RIGHT_FLIPPER_SWITCH1],
          Duration::from_secs(1),
        ),
    );
    if let Some(editor_preview) = editor_preview {
      app.system(editor_preview);
    }
    app.system(
      CompetitiveGame::new(
        4,
        systems![
          BasicPoints::new(),
          // operation
          // a ball in an outlane is saved there, with the next served while it's still rolling to the trough
          BallSaveSystem::new()
            .early_drain_switches(left_outlane::SWITCH.q().or(right_outlane::SWITCH.q()))
            .scene(ball_save_scene),
          ExtraBallSystem::new(),
          PlayfieldIllumination::new(),
          SkillshotManager::new(),
          // modes
          ModeManager::new(),
          SpeakerRingsSystem,
          SporesSystem::new(),
          CenterSpinnerScoring::new(),
          RampCountSystem::new(),
          BonusSystem::new(),
          TurnEndScoreSystem::new(),
          ScoopQualifier::new(),
          ModeSelectSystem::new(),
          // side quests
          HeartwoodCharge::new(),
          SurveillanceSystem::new(),
          SentinelsSystem::new(),
          DropSweepSystem,
          SpreadRootsSystem::new(),
          ComboSystem::new(),
          LoopSystem::new(),
          OutlaneSaveSystem::new(),
          // dmd
          DmdQuestStatusSystem::new(),
          DmdStatusPagesSystem::new(),
        ],
        SwitchQ::tag::<frontbox_pinball::tags::Playfield>(),
      )
      .tilt_bob(&cabinet::TILT_BOB_SWITCH)
      .extra_ball_points(&crate::configs::EXTRA_BALL_POINTS)
      // a team shares a score and the forest's progress
      .game_types([
        GameType::new(STANDARD_GAME_TYPE).description("Highest score wins"),
        GameType::new("2v2")
          .teams(2)
          .description("Players 1 and 3 against 2 and 4"),
        GameType::new("1v3")
          .first_player_alone()
          .description("Player 1 against everyone else"),
        GameType::new(CO_OP_GAME_TYPE)
          .teams(1)
          .description("Everyone on one team"),
      ]),
    );
  })
  .run()
  .await;
}
