//! Saint's Mile — A frontier JRPG for the adults who loved those games first.
//!
//! Terminal entry point: setup, app loop, teardown.

use std::io;
use std::time::Duration;

use anyhow::Result;
use crossterm::{
    event,
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::prelude::*;

use saints_mile::dev::quickstart::JumpPoint;
use saints_mile::state::store::StateStore;
use saints_mile::ui::{App, AppScreen, InputResult, QuitOption, PauseOption};
use saints_mile::ui::input::handle_event;
use saints_mile::ui::screens::{title, scene, standoff, combat, save_load, error, pause, status};
use saints_mile::ui::screens::save_load::{SaveLoadMode, SaveSlotInfo};

const VERSION: &str = env!("CARGO_PKG_VERSION");

type Term = Terminal<CrosstermBackend<io::Stdout>>;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let save_dir = std::env::current_dir()
        .unwrap_or_else(|_| std::path::PathBuf::from("."))
        .join("saves");

    let Some(mut app) = app_from_args(&args, save_dir) else {
        return Ok(());
    };

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let tick_rate = Duration::from_millis(50);
    let result = run_loop(&mut terminal, &mut app, tick_rate);

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    result
}

// Resolve the initial screen before taking over the terminal.
fn app_from_args(args: &[String], save_dir: std::path::PathBuf) -> Option<App> {
    let mut quickstart_point: Option<JumpPoint> = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--version" | "-V" => {
                println!("saints-mile {}", VERSION);
                return None;
            }
            "--help" | "-h" => {
                println!("saints-mile v{}\n", VERSION);
                println!("A frontier JRPG for the adults who loved those games first.\n");
                println!("USAGE:");
                println!("  saints-mile                          Start the game");
                println!("  saints-mile --quickstart <point>     Jump to a named point");
                println!("  saints-mile --version                Print version and exit");
                println!("  saints-mile --help                   Show this help and exit");
                println!();
                println!("QUICKSTART POINTS:");
                println!("  Prologue          Prologue start");
                println!("  BitterCutFight    Ch1 Bitter Cut fight");
                println!("  ConvoyStart       Ch2 convoy join");
                println!("  RelayRescue       Ch2 relay triage");
                return None;
            }
            "--quickstart" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("error: --quickstart requires a jump point name");
                    eprintln!("run saints-mile --help for available points");
                    std::process::exit(1);
                }
                quickstart_point = parse_jump_point(&args[i]);
                if quickstart_point.is_none() {
                    eprintln!("error: unknown quickstart point '{}'", args[i]);
                    eprintln!("run saints-mile --help for available points");
                    std::process::exit(1);
                }
            }
            _ => {}
        }
        i += 1;
    }

    let mut app = App::new(save_dir);
    if let Some(jump) = quickstart_point {
        let store = StateStore::from_state(jump.create_state(), app.save_dir());
        app.open_position(store, true);
    }
    Some(app)
}

/// Parse a quickstart jump point name (case-insensitive).
fn parse_jump_point(name: &str) -> Option<JumpPoint> {
    match name.to_lowercase().as_str() {
        "prologue" | "prologuestart" => Some(JumpPoint::PrologueStart),
        "prologuearroyo" => Some(JumpPoint::PrologueArroyo),
        "prologuecampfire" => Some(JumpPoint::PrologueCampfire),
        "cedarwakestart" => Some(JumpPoint::CedarWakeStart),
        "cedarwakeshootingpost" => Some(JumpPoint::CedarWakeShootingPost),
        "cedarwakebanditcamp" => Some(JumpPoint::CedarWakeBanditCamp),
        "convoynight2" => Some(JumpPoint::ConvoyNight2),
        "bittercutfight" => Some(JumpPoint::BitterCutFight),
        "bittercutdispatch" => Some(JumpPoint::BitterCutDispatch),
        "convoystart" => Some(JumpPoint::ConvoyStart),
        "redswitchwash" => Some(JumpPoint::RedSwitchWash),
        "hollowpump" => Some(JumpPoint::HollowPump),
        "relayrescue" | "relaytriage" => Some(JumpPoint::RelayTriage),
        "relayarrival" => Some(JumpPoint::RelayArrival),
        _ => None,
    }
}

fn refresh_save_slots_cache(app: &mut App) {
    if let AppScreen::SaveLoad { mode } = app.screen {
        let needs_refresh = match &app.cached_save_slots {
            Some((cached_mode, _)) => *cached_mode != mode,
            None => true,
        };
        if needs_refresh {
            let slots = discover_save_slots(app.store.save_dir(), mode);
            app.cached_save_slots = Some((mode, slots));
        }
    }
}

fn run_loop(terminal: &mut Term, app: &mut App, tick_rate: Duration) -> Result<()> {
    let mut needs_redraw = true;
    loop {
        if needs_redraw {
            refresh_save_slots_cache(app);
            terminal.draw(|frame| render(frame, app))?;
            needs_redraw = false;
        }

        if event::poll(tick_rate)? {
            let ev = event::read()?;
            let result = handle_event(app, ev);
            process_result(app, result);
            needs_redraw = true;
        }

        if app.tick_dirty() {
            needs_redraw = true;
        }

        if app.should_quit {
            break;
        }
    }
    Ok(())
}

fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();

    match &app.screen {
        AppScreen::Title => {
            title::render_title(frame, area);
        }
        AppScreen::Scene { chapter_label, location_label } => {
            if let Some(prepared) = &app.current_prepared {
                if prepared.choices.is_empty() {
                    scene::render_end_scene(
                        frame, area, prepared, &app.reveal,
                        app.age_phase(), chapter_label, location_label,
                        app.memory_objects(),
                    );
                } else {
                    scene::render_scene(
                        frame, area, prepared, &app.reveal,
                        app.choice_cursor, app.age_phase(),
                        chapter_label, location_label, app.memory_objects(),
                    );
                }
            }
        }
        AppScreen::Standoff => {
            if let (Some(state), Some(ui)) = (&app.encounter_state, &app.standoff_ui) {
                let terrain = app.encounter_def.as_ref()
                    .map(|e| e.terrain.name.as_str())
                    .unwrap_or("Unknown");
                standoff::render_standoff(frame, area, state, ui, terrain);
            }
        }
        AppScreen::StandoffResult => {
            if let Some(state) = &app.encounter_state {
                let posture = app.combat_ui.standoff_posture
                    .unwrap_or(saints_mile::combat::types::StandoffPosture::SteadyHand);
                standoff::render_standoff_result(frame, area, state, posture);
            }
        }
        AppScreen::Combat => {
            if let Some(state) = &app.encounter_state {
                combat::render_combat(
                    frame, area, state, &app.combat_ui,
                    app.age_phase(), &app.combat_actions,
                );
            }
        }
        AppScreen::CombatOutcome => {
            render_combat_outcome(frame, area, app);
        }
        AppScreen::SaveLoad { mode } => {
            if let Some((cached_mode, slots)) = &app.cached_save_slots {
                if *cached_mode == *mode {
                    save_load::render_save_load(frame, area, *mode, slots, app.save_cursor, app.delete_confirming);
                    return;
                }
            }
            let slots = discover_save_slots(app.store.save_dir(), *mode);
            save_load::render_save_load(frame, area, *mode, &slots, app.save_cursor, app.delete_confirming);
        }
        AppScreen::ConfirmQuit { .. } => {
            render_confirm_quit(frame, area, app.quit_cursor);
        }
        AppScreen::Error { message, .. } => {
            error::render_error(frame, area, message);
        }
        AppScreen::Pause { .. } => {
            pause::render_pause(frame, area, app.pause_cursor);
        }
        AppScreen::Status { .. } => {
            status::render_status(frame, area, app.store.state());
        }
    }
}

fn render_combat_outcome(frame: &mut Frame, area: Rect, app: &App) {
    use ratatui::widgets::Paragraph;
    use saints_mile::combat::engine::EncounterResult;
    use saints_mile::ui::theme;

    let outcome = app.encounter_state.as_ref()
        .and_then(|s| s.outcome.as_ref());

    let mut lines = vec![
        Line::from(""),
        Line::from(""),
    ];

    if let Some(outcome) = outcome {
        let (label, color) = match outcome.result {
            EncounterResult::Victory => ("VICTORY", Color::Green),
            EncounterResult::Defeat => ("DEFEAT", Color::Red),
            EncounterResult::Fled => ("FLED", Color::Yellow),
            EncounterResult::ObjectiveComplete => ("OBJECTIVE COMPLETE", Color::Green),
        };

        lines.push(Line::from(Span::styled(
            format!("  {}", label),
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        )));
        lines.push(Line::from(""));

        // Objective summary
        if let Some(state) = &app.encounter_state {
            for obj in &state.objectives {
                let (icon, obj_color) = match obj.status {
                    saints_mile::combat::engine::ObjectiveStatus::Active => ("[ ]", Color::White),
                    saints_mile::combat::engine::ObjectiveStatus::Succeeded => ("[x]", Color::Green),
                    saints_mile::combat::engine::ObjectiveStatus::Failed => ("[\u{2717}]", Color::Red),
                };
                lines.push(Line::from(vec![
                    Span::styled(format!("  {} ", icon), Style::default().fg(obj_color)),
                    Span::styled(&obj.label, Style::default().fg(obj_color)),
                ]));
            }
        }

        // Last combat log entries
        lines.push(Line::from(""));
        let log_start = app.combat_ui.log.len().saturating_sub(4);
        for entry in &app.combat_ui.log[log_start..] {
            lines.push(Line::from(Span::styled(entry.text.clone(), entry.style)));
        }
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "  [Enter] Continue",
        theme::dim_style(),
    )));

    let para = Paragraph::new(lines);
    frame.render_widget(para, area);
}

fn render_confirm_quit(frame: &mut Frame, area: Rect, cursor: usize) {
    use ratatui::widgets::Paragraph;
    use saints_mile::ui::theme;

    let options = QuitOption::all();
    let mut lines = vec![
        Line::from(""),
        Line::from(""),
        Line::from(Span::styled(
            "  QUIT GAME",
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "  You have unsaved progress. What would you like to do?",
            Style::default().fg(Color::Rgb(160, 150, 130)),
        )),
        Line::from(""),
    ];

    for (i, option) in options.iter().enumerate() {
        let marker = if i == cursor { "> " } else { "  " };
        let color = if i == cursor { Color::White } else { Color::DarkGray };
        lines.push(Line::from(Span::styled(
            format!("  {} {}", marker, option.label()),
            Style::default().fg(color),
        )));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "  [Esc] Cancel",
        theme::dim_style(),
    )));

    let para = Paragraph::new(lines);
    frame.render_widget(para, area);
}

fn process_result(app: &mut App, result: InputResult) {
    match result {
        InputResult::None | InputResult::Redraw => {}
        InputResult::Quit => app.should_quit = true,
        InputResult::NewGame => app.new_game(),
        InputResult::LoadScreen => {
            app.save_cursor = 0;
            app.invalidate_save_slots_cache();
            app.screen = AppScreen::SaveLoad { mode: SaveLoadMode::Load };
        }
        InputResult::BackToTitle => app.screen = AppScreen::Title,
        InputResult::QuickSave => app.quick_save(),
        InputResult::AdvanceScene => app.advance_no_choice_scene(),
        InputResult::ConfirmChoice(idx) => app.execute_choice(idx),
        InputResult::ConfirmSaveLoad(idx) => handle_save_load(app, idx),

        // Standoff input
        InputResult::StandoffCyclePosture(dir) => {
            if let Some(ui) = &mut app.standoff_ui {
                let max = ui.postures.len();
                if dir > 0 && ui.posture_cursor < max - 1 {
                    ui.posture_cursor += 1;
                } else if dir < 0 && ui.posture_cursor > 0 {
                    ui.posture_cursor -= 1;
                }
            }
        }
        InputResult::StandoffCycleFocus(dir) => {
            if let Some(ui) = &mut app.standoff_ui {
                let max = ui.enemy_count;
                if dir > 0 {
                    ui.focus_cursor = (ui.focus_cursor + 1) % max;
                } else if ui.focus_cursor > 0 {
                    ui.focus_cursor -= 1;
                } else {
                    ui.focus_cursor = max.saturating_sub(1);
                }
            }
        }
        InputResult::StandoffConfirm => app.resolve_standoff(),

        // Combat input
        InputResult::CombatCycleAction(dir) => {
            let max = app.combat_actions.len().saturating_sub(1);
            if dir > 0 && app.combat_ui.action_cursor < max {
                app.combat_ui.action_cursor += 1;
            } else if dir < 0 && app.combat_ui.action_cursor > 0 {
                app.combat_ui.action_cursor -= 1;
            }
        }
        InputResult::CombatCycleTarget(dir) => {
            let max = app.living_enemy_count().saturating_sub(1);
            if dir > 0 && app.combat_ui.target_cursor < max {
                app.combat_ui.target_cursor += 1;
            } else if dir < 0 && app.combat_ui.target_cursor > 0 {
                app.combat_ui.target_cursor -= 1;
            }
        }
        InputResult::CombatConfirmAction => app.execute_combat_action(),

        // Post-standoff / post-combat
        InputResult::AdvanceCombat => {
            match &app.screen {
                AppScreen::StandoffResult => app.begin_combat(),
                AppScreen::CombatOutcome => app.exit_combat(),
                _ => {}
            }
        }

        // Quit confirmation flow
        InputResult::RequestQuit => {
            // Swap the current screen into the return_screen box
            let current = std::mem::replace(&mut app.screen, AppScreen::Title);
            app.quit_cursor = 0;
            app.screen = AppScreen::ConfirmQuit {
                return_screen: Box::new(current),
            };
        }
        InputResult::ConfirmQuitOption(option) => {
            match option {
                QuitOption::SaveAndQuit => {
                    app.quick_save();
                    app.should_quit = true;
                }
                QuitOption::QuitWithoutSaving => {
                    app.should_quit = true;
                }
                QuitOption::Cancel => {
                    // Restore the screen we came from
                    let screen = std::mem::replace(&mut app.screen, AppScreen::Title);
                    if let AppScreen::ConfirmQuit { return_screen } = screen {
                        app.screen = *return_screen;
                    }
                }
            }
        }
        InputResult::CancelQuit => {
            let screen = std::mem::replace(&mut app.screen, AppScreen::Title);
            if let AppScreen::ConfirmQuit { return_screen } = screen {
                app.screen = *return_screen;
            }
        }

        // Error screen
        InputResult::DismissError => {
            let screen = std::mem::replace(&mut app.screen, AppScreen::Title);
            if let AppScreen::Error { return_screen, .. } = screen {
                app.screen = *return_screen;
            }
        }

        // Pause screen
        InputResult::OpenPause => {
            let current = std::mem::replace(&mut app.screen, AppScreen::Title);
            app.pause_cursor = 0;
            app.screen = AppScreen::Pause {
                return_screen: Box::new(current),
            };
        }
        InputResult::ConfirmPauseOption(option) => {
            match option {
                PauseOption::Resume => {
                    let screen = std::mem::replace(&mut app.screen, AppScreen::Title);
                    if let AppScreen::Pause { return_screen } = screen {
                        app.screen = *return_screen;
                    }
                }
                PauseOption::Save => {
                    // Save to quicksave then stay paused
                    match app.store.save("quicksave") {
                        Ok(_) => app.invalidate_save_slots_cache(),
                        Err(e) => {
                            app.show_error(format!("Save failed: {}", e));
                        }
                    }
                }
                PauseOption::ReturnToTitle => {
                    app.screen = AppScreen::Title;
                }
            }
        }
        InputResult::CancelPause => {
            let screen = std::mem::replace(&mut app.screen, AppScreen::Title);
            if let AppScreen::Pause { return_screen } = screen {
                app.screen = *return_screen;
            }
        }

        // Status screen
        InputResult::OpenStatus => {
            let current = std::mem::replace(&mut app.screen, AppScreen::Title);
            app.screen = AppScreen::Status {
                return_screen: Box::new(current),
            };
        }
        InputResult::CloseStatus => {
            let screen = std::mem::replace(&mut app.screen, AppScreen::Title);
            if let AppScreen::Status { return_screen } = screen {
                app.screen = *return_screen;
            }
        }

        // Save deletion
        InputResult::RequestDeleteSave(idx) => {
            app.delete_confirming = Some(idx);
        }
        InputResult::ConfirmDeleteSave(idx) => {
            let mode = match app.screen {
                AppScreen::SaveLoad { mode } => mode,
                _ => SaveLoadMode::Load,
            };
            let slots = discover_save_slots(app.store.save_dir(), mode);
            if let Some(slot) = slots.get(idx) {
                if slot.exists {
                    let save_dir = app.save_dir();
                    if let Err(e) = saints_mile::state::store::StateStore::delete_save(&slot.name, &save_dir) {
                        app.show_error(e);
                    } else {
                        app.invalidate_save_slots_cache();
                    }
                }
            }
        }
        InputResult::CancelDeleteSave => {
            // delete_confirming already cleared by input handler
        }
    }
}

fn handle_save_load(app: &mut App, slot_index: usize) {
    let mode = match app.screen {
        AppScreen::SaveLoad { mode } => mode,
        _ => return,
    };
    let slots = discover_save_slots(app.store.save_dir(), mode);
    if let Some(slot) = slots.get(slot_index) {
        match mode {
            SaveLoadMode::Save => {
                match app.store.save(&slot.name) {
                    Ok(_) => {
                        app.invalidate_save_slots_cache();
                        app.screen = AppScreen::Title;
                    }
                    Err(e) => {
                        app.show_error(format!("Save failed: {}", e));
                    }
                }
            }
            SaveLoadMode::Load => {
                let path = app.save_dir().join(format!("{}.ron", slot.name));
                if !path.exists() {
                    app.show_error("Save slot is empty.".to_string());
                    return;
                }
                match saints_mile::state::store::StateStore::load(&path) {
                    Ok(loaded) => app.open_position(loaded, false),
                    Err(e) => {
                        app.show_error(format!("Load failed: {}", e));
                    }
                }
            }
        }
    }
}

fn discover_save_slots(save_dir: &std::path::Path, mode: SaveLoadMode) -> Vec<SaveSlotInfo> {
    save_load::save_slot_names(mode)
        .iter()
        .map(|&slot_name| {
            let name = slot_name.to_string();
            // Validate slot name contains only safe characters
            if !name.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') {
                return SaveSlotInfo { name, label: String::new(), exists: false };
            }
            let path = save_dir.join(format!("{}.ron", name));
            // Validate resolved path is within the save directory
            if let (Ok(canonical_dir), Ok(canonical_path)) = (
                std::fs::canonicalize(save_dir),
                std::fs::canonicalize(&path),
            ) {
                if !canonical_path.starts_with(&canonical_dir) {
                    return SaveSlotInfo { name, label: String::new(), exists: false };
                }
            }
            let (exists, label) = if path.exists() {
                match saints_mile::state::store::read_bounded_regular_file(
                    &path,
                    saints_mile::state::store::MAX_SAVE_FILE_BYTES,
                ) {
                    Ok(contents) => {
                        if let Ok(envelope) = ron::from_str::<saints_mile::state::store::SaveEnvelope>(&contents) {
                            (true, envelope.label)
                        } else {
                            (true, "corrupted save".to_string())
                        }
                    }
                    Err(_) => (false, String::new()),
                }
            } else {
                (false, String::new())
            };
            SaveSlotInfo { name, label, exists }
        })
        .collect()
}

#[cfg(test)]
mod resume_tests {
    use super::*;
    use saints_mile::types::ReputationAxis;
    use tempfile::TempDir;

    fn destination(app: &App) -> &str {
        match app.screen {
            AppScreen::Scene { .. } => &app.current_scene.as_ref().unwrap().id.0,
            AppScreen::Standoff | AppScreen::Combat => &app.encounter_def.as_ref().unwrap().id.0,
            _ => panic!("no playable destination for {}", app.store.state().beat),
        }
    }

    fn load_slot(dir: &TempDir) -> App {
        let mut app = App::new(dir.path().to_owned());
        app.screen = AppScreen::SaveLoad { mode: SaveLoadMode::Load };
        handle_save_load(&mut app, 0);
        app
    }

    #[test]
    fn quickstart_and_slot_resume_reach_the_same_destination() {
        for (name, expected) in [
            ("Prologue", "prologue_poster"),
            ("PrologueArroyo", "glass_arroyo"),
            ("PrologueCampfire", "campfire_choice"),
            ("CedarWakeStart", "cw_arrival"),
            ("CedarWakeShootingPost", "cw_shooting_post"),
            ("CedarWakeBanditCamp", "bandit_camp"),
            ("BitterCutDispatch", "cw_bitter_cut_dispatch"),
            ("BitterCutFight", "bitter_cut"),
            ("ConvoyStart", "convoy_join"),
            ("RedSwitchWash", "red_switch_wash"),
            ("HollowPump", "hollow_pump"),
            ("ConvoyNight2", "night2_eli_walk"),
            ("RelayArrival", "relay_arrival"),
            ("RelayRescue", "relay_triage"),
            ("RelayTriage", "relay_triage"),
        ] {
            let dir = TempDir::new().unwrap();
            let args = ["saints-mile".into(), "--quickstart".into(), name.into()];
            let app = app_from_args(&args, dir.path().to_owned()).unwrap();
            let mut terminal = Terminal::new(ratatui::backend::TestBackend::new(100, 32)).unwrap();
            terminal.draw(|frame| render(frame, &app)).unwrap();
            assert_eq!(destination(&app), expected, "{name}");
            app.store.save("slot1").unwrap();
            assert_eq!(destination(&load_slot(&dir)), expected, "{name}");
        }
    }

    #[test]
    fn loading_an_existing_beat_save_enters_the_scene() {
        let dir = TempDir::new().unwrap();
        for (jump, expected) in [
            (JumpPoint::PrologueStart, "prologue_poster"),
            (JumpPoint::BitterCutFight, "bitter_cut"),
            (JumpPoint::RelayArrival, "relay_arrival"),
            (JumpPoint::RelayTriage, "relay_triage"),
        ] {
            StateStore::from_state(jump.create_state(), dir.path()).save("slot1").unwrap();
            assert_eq!(destination(&load_slot(&dir)), expected);
        }
        assert!(!dir.path().join("autosave.ron").exists());
    }

    #[test]
    fn slot_records_the_scene_without_reapplying_entry_effects() {
        let dir = TempDir::new().unwrap();
        let mut app = App::new(dir.path().to_owned());
        app.load_scene("return_town_direct");
        app.screen = AppScreen::SaveLoad { mode: SaveLoadMode::Save };
        handle_save_load(&mut app, 0);
        let loaded = load_slot(&dir);
        assert_eq!(destination(&loaded), "return_town_direct");
        assert_eq!(loaded.store.state().reputation.get(ReputationAxis::TownLaw), 5);
    }

    #[test]
    fn precombat_autosave_restores_the_encounter_in_the_stores_directory() {
        let dir = TempDir::new().unwrap();
        let mut app = App::new(dir.path().to_owned());
        app.new_game();
        app.enter_encounter("glass_arroyo");
        let path = dir.path().join("autosave.ron");
        let before = std::fs::read(&path).unwrap();
        let mut restored = App::new(dir.path().to_owned());
        restored.open_position(StateStore::load(&path).unwrap(), false);
        assert_eq!(destination(&restored), "glass_arroyo");
        assert_eq!(std::fs::read(path).unwrap(), before);
    }

    #[test]
    fn an_unknown_position_reports_an_error_without_replacing_the_active_game() {
        let dir = TempDir::new().unwrap();
        let mut store = StateStore::new_game(dir.path());
        store.state_mut().beat = saints_mile::types::BeatId::new("not_a_destination");
        store.save("slot1").unwrap();
        let loaded = load_slot(&dir);
        assert!(matches!(loaded.screen, AppScreen::Error { .. }));
        assert_eq!(loaded.store.state().beat.0, "p1");
    }

    #[test]
    fn load_menu_exposes_and_loads_quicksave_and_autosave() {
        use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};

        let dir = TempDir::new().unwrap();
        let mut app = App::new(dir.path().to_owned());
        app.load_scene("cw_arrival");
        app.quick_save();
        app.enter_encounter("glass_arroyo");

        let slots = discover_save_slots(dir.path(), SaveLoadMode::Load);
        let names: Vec<&str> = slots.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, vec!["slot1", "slot2", "slot3", "quicksave", "autosave"]);
        assert!(slots[3].exists, "quicksave should be discovered in load menu");
        assert!(slots[4].exists, "autosave should be discovered in load menu");

        // Navigate cursor down 3 times to quicksave and load it
        let mut loader = App::new(dir.path().to_owned());
        loader.screen = AppScreen::SaveLoad { mode: SaveLoadMode::Load };
        for _ in 0..3 {
            handle_event(&mut loader, Event::Key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)));
        }
        assert_eq!(loader.save_cursor, 3);
        let cursor = loader.save_cursor;
        handle_save_load(&mut loader, cursor);
        assert_eq!(destination(&loader), "cw_arrival");

        // Navigate cursor down 4 times to autosave and load it
        let mut auto_loader = App::new(dir.path().to_owned());
        auto_loader.screen = AppScreen::SaveLoad { mode: SaveLoadMode::Load };
        for _ in 0..4 {
            handle_event(&mut auto_loader, Event::Key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)));
        }
        assert_eq!(auto_loader.save_cursor, 4);
        let auto_cursor = auto_loader.save_cursor;
        handle_save_load(&mut auto_loader, auto_cursor);
        assert_eq!(destination(&auto_loader), "glass_arroyo");
    }

    #[test]
    fn idle_tick_dirty_is_false_on_static_screens_and_true_on_transitions() {
        let dir = TempDir::new().unwrap();
        let mut app = App::new(dir.path().to_owned());
        // Title screen with no transition and complete reveal needs no redraw.
        assert!(!app.tick_dirty());
        app.transition_frames = 2;
        assert!(app.tick_dirty());
        assert!(app.tick_dirty());
        assert!(!app.tick_dirty());

        // Active scene with completed reveal also stays idle without redraws.
        app.load_scene("cw_arrival");
        app.transition_frames = 0;
        app.reveal.complete_all();
        assert!(!app.tick_dirty());
    }

    #[test]
    fn save_slots_cache_avoids_repeated_disk_reads_until_invalidated() {
        let dir = TempDir::new().unwrap();
        let mut app = App::new(dir.path().to_owned());
        app.screen = AppScreen::SaveLoad { mode: SaveLoadMode::Load };

        // First populate scans disk (no saves yet).
        refresh_save_slots_cache(&mut app);
        let first_exists = app
            .cached_save_slots
            .as_ref()
            .unwrap()
            .1
            .iter()
            .any(|s| s.exists);
        assert!(!first_exists);

        // Write a save behind the cache's back; cached view stays intact without re-scanning.
        let store = StateStore::new_game(dir.path());
        store.save("slot1").unwrap();
        refresh_save_slots_cache(&mut app);
        assert!(!app.cached_save_slots.as_ref().unwrap().1[0].exists);

        // Invalidating (or switching mode) refreshes from disk once.
        app.invalidate_save_slots_cache();
        refresh_save_slots_cache(&mut app);
        assert!(app.cached_save_slots.as_ref().unwrap().1[0].exists);

        // Render uses cached slots without crashing.
        let mut terminal = Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        terminal.draw(|f| render(f, &app)).unwrap();

        // Switching SaveLoad mode refreshes for the new mode.
        app.screen = AppScreen::SaveLoad { mode: SaveLoadMode::Save };
        refresh_save_slots_cache(&mut app);
        assert_eq!(app.cached_save_slots.as_ref().unwrap().0, SaveLoadMode::Save);
        assert_eq!(app.cached_save_slots.as_ref().unwrap().1.len(), 3);
    }
}
