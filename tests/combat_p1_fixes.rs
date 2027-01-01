//! Regression tests for P1 combat UI wiring (`[0fc45a8f]`) and multi-phase
//! encounter progression (`[6cd9b985]`).

use tempfile::TempDir;

use saints_mile::combat::engine::{CombatSide, EncounterResult, ObjectiveStatus};
use saints_mile::combat::party_defs;
use saints_mile::combat::types::StandoffPosture;
use saints_mile::content::{ropehouse_blood, saints_mile_convoy};
use saints_mile::types::{AgePhase, CharacterId, DuoTechId, FlagValue, SkillId};
use saints_mile::ui::{App, AppScreen};

fn setup_app_with_party(age_phase: AgePhase, members: &[&str]) -> (TempDir, App) {
    let dir = TempDir::new().unwrap();
    let mut app = App::new(dir.path().to_owned());
    app.store.state_mut().age_phase = age_phase;
    app.store.state_mut().party.members.clear();
    for &id in members {
        app.store.state_mut().party.add_member(CharacterId::new(id));
    }
    (dir, app)
}

fn select_action(app: &mut App, label: &str) -> usize {
    let idx = app
        .combat_actions
        .iter()
        .position(|a| a.label == label)
        .unwrap_or_else(|| {
            let labels: Vec<_> = app.combat_actions.iter().map(|a| a.label.as_str()).collect();
            panic!("action '{}' not found in {:?}", label, labels);
        });
    app.combat_ui.action_cursor = idx;
    idx
}

// ─── [0fc45a8f] Turn 1 non-party-first does not soft-lock ─────────

#[test]
fn combat_turn1_non_party_first_does_not_soft_lock() {
    // Older Galen has speed 8; after Bait standoff (-2 initiative) his effective
    // speed is 6, so faster enemies (speed 9) act first on turn 1.
    let (_dir, mut app) = setup_app_with_party(AgePhase::Older, &["galen"]);
    app.enter_encounter("glass_arroyo");
    assert!(matches!(app.screen, AppScreen::Standoff));

    // Pick Bait posture so enemies outspeed Galen on round 1.
    let bait_idx = app
        .standoff_ui
        .as_ref()
        .unwrap()
        .postures
        .iter()
        .position(|&p| p == StandoffPosture::Bait)
        .unwrap();
    app.standoff_ui.as_mut().unwrap().posture_cursor = bait_idx;
    app.resolve_standoff();
    assert!(matches!(app.screen, AppScreen::StandoffResult));

    app.begin_combat();
    assert!(
        matches!(app.screen, AppScreen::Combat),
        "should enter Combat screen"
    );

    // Non-party turn(s) must have auto-executed and left the queue on a party turn
    // with populated combat actions (no soft-lock).
    let state = app.encounter_state.as_ref().unwrap();
    let entry = state.current_turn_entry().expect("turn entry must exist");
    assert_eq!(entry.side, CombatSide::Party, "must advance past enemy turn 1 to party");
    assert!(
        !app.combat_actions.is_empty(),
        "combat_actions must be populated on turn 1"
    );
    assert!(
        !app.combat_ui.log.is_empty(),
        "enemy opening turn should be logged"
    );

    // Player can immediately take an action without soft-locking.
    select_action(&mut app, "Defend");
    app.execute_combat_action();
    assert!(matches!(app.screen, AppScreen::Combat | AppScreen::CombatOutcome));
}

#[test]
fn enter_encounter_wires_registries_and_live_age_phase() {
    let (_dir, mut app) = setup_app_with_party(AgePhase::Youth, &["galen", "eli"]);
    app.enter_encounter("glass_arroyo");

    let state = app.encounter_state.as_ref().unwrap();
    assert_eq!(state.age_phase, AgePhase::Youth);
    assert!(
        state.skill_registry.get(&SkillId::new("quick_draw")).is_some(),
        "SkillRegistry must be populated"
    );
    assert!(
        state.duo_tech_registry.get(&DuoTechId::new("loaded_deck")).is_some(),
        "DuoTechRegistry must be populated"
    );
}

// ─── [0fc45a8f] Reload and Flee actions wired in UI ───────────────

#[test]
fn combat_ui_wires_reload_and_flee_actions() {
    let (_dir, mut app) = setup_app_with_party(AgePhase::Adult, &["galen"]);
    app.enter_encounter("glass_arroyo");
    app.resolve_standoff();
    app.begin_combat();

    // At full ammo, Reload is present but locked with [Full ammo].
    let reload_idx = select_action(&mut app, "Reload");
    assert!(!app.combat_actions[reload_idx].available);
    assert_eq!(
        app.combat_actions[reload_idx].lock_reason.as_deref(),
        Some("[Full ammo]")
    );

    // Reduce ammo to 2, rebuild actions via taking a shot, then Reload.
    {
        let galen = app
            .encounter_state
            .as_mut()
            .unwrap()
            .party
            .iter_mut()
            .flatten()
            .find(|m| m.id == "galen")
            .unwrap();
        galen.ammo = 2;
        galen.hp = 200; // keep alive while testing reload
    }
    select_action(&mut app, "Defend");
    app.execute_combat_action();

    let reload_idx = select_action(&mut app, "Reload");
    assert!(app.combat_actions[reload_idx].available, "Reload should be available below max ammo");
    app.execute_combat_action();

    let ammo_after = app
        .encounter_state
        .as_ref()
        .unwrap()
        .party
        .iter()
        .flatten()
        .find(|m| m.id == "galen")
        .unwrap()
        .ammo;
    assert_eq!(ammo_after, 5, "Reload should recover 3 rounds (2 -> 5)");

    // Flee is present and exits an escapable encounter with EncounterResult::Fled.
    let flee_idx = select_action(&mut app, "Flee");
    assert!(app.combat_actions[flee_idx].available, "Flee should be available on escapable encounter");
    app.execute_combat_action();
    assert!(matches!(app.screen, AppScreen::CombatOutcome));
    assert_eq!(
        app.encounter_state.as_ref().unwrap().outcome.as_ref().unwrap().result,
        EncounterResult::Fled
    );
}

#[test]
fn combat_ui_locks_flee_on_unescapable_encounter() {
    let (_dir, mut app) = setup_app_with_party(AgePhase::Adult, &["galen"]);
    app.enter_encounter("glass_arroyo");
    app.encounter_state.as_mut().unwrap().escapable = false;
    app.resolve_standoff();
    app.begin_combat();

    let flee_idx = select_action(&mut app, "Flee");
    assert!(!app.combat_actions[flee_idx].available);
    assert_eq!(
        app.combat_actions[flee_idx].lock_reason.as_deref(),
        Some("[Cannot flee]")
    );
}

// ─── [0fc45a8f] All 7 duo techs unlocked and executable ───────────

#[test]
fn all_seven_duo_techs_unlock_when_partners_active_and_lock_when_absent() {
    let cases: &[(&str, &str, &str, &str)] = &[
        ("galen", "eli", "loaded_deck", "Loaded Deck"),
        ("galen", "ada", "stay_with_me", "Stay With Me"),
        ("eli", "ada", "second_opinion", "Second Opinion"),
        ("rosa", "galen", "rope_and_shot", "Rope And Shot"),
        ("rosa", "lucien", "fencepost_thunder", "Fencepost Thunder"),
        ("miriam", "eli", "false_confession", "False Confession"),
        ("miriam", "rosa", "sheltered_fire", "Sheltered Fire"),
    ];

    let registry = party_defs::default_duo_tech_registry();
    assert_eq!(cases.len(), 7);

    for &(actor, partner, duo_id, ui_label) in cases {
        assert!(
            registry.get(&DuoTechId::new(duo_id)).is_some(),
            "duo tech '{}' must be registered",
            duo_id
        );

        // Both partners present -> duo tech unlocked and executable.
        let (_dir, mut app) = setup_app_with_party(AgePhase::Adult, &[actor, partner]);
        app.enter_encounter("glass_arroyo");
        // Make actor fastest so actor gets turn 1.
        {
            let state = app.encounter_state.as_mut().unwrap();
            for m in state.party.iter_mut().flatten() {
                m.speed = if m.id == actor { 30 } else { 20 };
            }
        }
        app.resolve_standoff();
        app.begin_combat();

        let item = app
            .combat_actions
            .iter()
            .find(|a| a.label == ui_label)
            .unwrap_or_else(|| panic!("duo tech '{}' missing for {}", ui_label, actor));
        assert!(
            item.available,
            "duo tech '{}' should be unlocked when {} and {} are both active (lock: {:?})",
            ui_label, actor, partner, item.lock_reason
        );

        // Partner absent -> duo tech locked.
        let (_dir2, mut solo_app) = setup_app_with_party(AgePhase::Adult, &[actor]);
        solo_app.enter_encounter("glass_arroyo");
        {
            let state = solo_app.encounter_state.as_mut().unwrap();
            for m in state.party.iter_mut().flatten() {
                m.speed = 30;
            }
        }
        solo_app.resolve_standoff();
        solo_app.begin_combat();

        let solo_item = solo_app
            .combat_actions
            .iter()
            .find(|a| a.label == ui_label)
            .unwrap_or_else(|| panic!("duo tech '{}' missing for solo {}", ui_label, actor));
        assert!(
            !solo_item.available,
            "duo tech '{}' must be locked when partner {} is absent",
            ui_label, partner
        );
        assert_eq!(solo_item.lock_reason.as_deref(), Some("[Partner absent]"));
    }
}

// ─── [0fc45a8f] Defeat preserves all failure flags ────────────────

#[test]
fn combat_defeat_preserves_objective_failure_flags() {
    let (_dir, mut app) = setup_app_with_party(AgePhase::Adult, &["galen"]);
    app.enter_encounter("ropehouse_fight");
    app.resolve_standoff();
    app.begin_combat();

    // Put Galen at 1 HP and make an enemy guaranteed to hit and down him on its turn.
    {
        let state = app.encounter_state.as_mut().unwrap();
        let galen = state.party.iter_mut().flatten().find(|m| m.id == "galen").unwrap();
        galen.hp = 1;
        for enemy in &mut state.enemies {
            enemy.accuracy = 95;
            enemy.damage = 25;
        }
    }

    select_action(&mut app, "Defend");
    app.execute_combat_action();

    assert!(
        matches!(app.screen, AppScreen::CombatOutcome),
        "party wipe should reach CombatOutcome"
    );
    let state = app.encounter_state.as_ref().unwrap();
    assert_eq!(state.outcome.as_ref().unwrap().result, EncounterResult::Defeat);
    for obj in &state.objectives {
        assert_eq!(
            obj.status,
            ObjectiveStatus::Failed,
            "objective '{}' should be marked Failed on defeat",
            obj.id
        );
    }

    // Failure flags must already be applied to store and survive exit_combat().
    assert_eq!(
        app.store.state().flags.get("ropehouse_lost"),
        Some(&FlagValue::Bool(true)),
        "ropehouse_lost failure flag must be set on defeat"
    );
    assert_eq!(
        app.store.state().flags.get("witness_extracted"),
        Some(&FlagValue::Bool(true)),
        "witness_extracted failure flag must be set on defeat"
    );

    app.exit_combat();
    assert_eq!(
        app.store.state().flags.get("ropehouse_lost"),
        Some(&FlagValue::Bool(true))
    );
    assert_eq!(
        app.store.state().flags.get("witness_extracted"),
        Some(&FlagValue::Bool(true))
    );
}

// ─── [6cd9b985] Multi-phase encounters run all waves & effects ────

#[test]
fn relay_encounter_runs_all_three_phases_eight_enemies_and_sets_bale_dead() {
    let enc = saints_mile_convoy::saints_mile_relay_encounter();
    let total_authored: usize = enc.phases.iter().map(|p| p.enemies.len()).sum();
    assert_eq!(total_authored, 8);

    let (_dir, mut app) = setup_app_with_party(AgePhase::YoungMan, &["galen"]);
    app.enter_encounter("saints_mile_relay");
    // Buff Galen for deterministic 3-wave clear through the real UI combat loop.
    {
        let state = app.encounter_state.as_mut().unwrap();
        let galen = state.party.iter_mut().flatten().find(|m| m.id == "galen").unwrap();
        galen.hp = 500;
        galen.max_hp = 500;
        galen.nerve = 200;
        galen.max_nerve = 200;
        galen.ammo = 50;
        galen.max_ammo = 50;
        galen.damage = 40;
        galen.accuracy = 95;
    }
    app.resolve_standoff();
    app.begin_combat();

    let mut phases_seen = vec![0usize];
    let mut enemies_defeated_per_phase = [0usize; 3];
    let mut counted_phase = 0usize;

    for _ in 0..80 {
        if matches!(app.screen, AppScreen::CombatOutcome) {
            break;
        }
        let phase_now = app.encounter_state.as_ref().unwrap().combat_phase_index;
        if phase_now != counted_phase {
            counted_phase = phase_now;
            phases_seen.push(phase_now);
        }
        enemies_defeated_per_phase[phase_now] = app
            .encounter_state
            .as_ref()
            .unwrap()
            .enemies
            .len();

        select_action(&mut app, "Quick Draw");
        app.execute_combat_action();
    }

    assert!(
        matches!(app.screen, AppScreen::CombatOutcome),
        "relay encounter should resolve to CombatOutcome"
    );
    let state = app.encounter_state.as_ref().unwrap();
    assert_eq!(state.combat_phase_index, 2, "must reach final phase index 2");
    assert_eq!(phases_seen, vec![0, 1, 2], "must progress sequentially through all 3 phases");
    assert_eq!(enemies_defeated_per_phase, [3, 3, 2], "must fight 3 + 3 + 2 = 8 enemies");
    assert!(state.npc_allies.is_empty(), "Bale must no longer be an active ally after phase 1");
    assert_eq!(
        state.outcome.as_ref().unwrap().result,
        EncounterResult::Victory
    );
    assert_eq!(
        app.store.state().flags.get("bale_dead"),
        Some(&FlagValue::Bool(true)),
        "phase 2 transition effect must set bale_dead = true"
    );
    assert_eq!(
        app.store.state().flags.get("relay_survived"),
        Some(&FlagValue::Bool(true)),
        "primary objective success must set relay_survived = true"
    );
}

#[test]
fn ropehouse_encounter_runs_both_phases_five_enemies_to_victory() {
    let enc = ropehouse_blood::ropehouse_encounter();
    let total_authored: usize = enc.phases.iter().map(|p| p.enemies.len()).sum();
    assert_eq!(total_authored, 5);

    let (_dir, mut app) = setup_app_with_party(AgePhase::Adult, &["galen", "eli", "ada", "rosa"]);
    app.enter_encounter("ropehouse_fight");
    {
        let state = app.encounter_state.as_mut().unwrap();
        for m in state.party.iter_mut().flatten() {
            m.hp = 300;
            m.max_hp = 300;
            m.ammo = 40;
            m.max_ammo = 40;
            m.damage = 35;
            m.accuracy = 95;
        }
    }
    app.resolve_standoff();
    app.begin_combat();

    let mut phases_seen = vec![0usize];
    let mut wave_sizes = [0usize; 2];

    for _ in 0..80 {
        if matches!(app.screen, AppScreen::CombatOutcome) {
            break;
        }
        let phase_now = app.encounter_state.as_ref().unwrap().combat_phase_index;
        if *phases_seen.last().unwrap() != phase_now {
            phases_seen.push(phase_now);
        }
        wave_sizes[phase_now] = app.encounter_state.as_ref().unwrap().enemies.len();

        // Pick first available offensive skill or Defend.
        let idx = app
            .combat_actions
            .iter()
            .position(|a| a.available && a.label != "Take Cover" && a.label != "Defend" && a.label != "Reload" && a.label != "Flee")
            .unwrap_or_else(|| select_action(&mut app, "Defend"));
        app.combat_ui.action_cursor = idx;
        app.execute_combat_action();
    }

    assert!(matches!(app.screen, AppScreen::CombatOutcome));
    let state = app.encounter_state.as_ref().unwrap();
    assert_eq!(state.combat_phase_index, 1, "must reach phase index 1 (yard)");
    assert_eq!(phases_seen, vec![0, 1], "must progress through inside -> yard");
    assert_eq!(wave_sizes, [2, 3], "must fight 2 + 3 = 5 enemies");
    assert_eq!(
        state.outcome.as_ref().unwrap().result,
        EncounterResult::Victory
    );
    assert_eq!(
        app.store.state().flags.get("ropehouse_held"),
        Some(&FlagValue::Bool(true))
    );
    assert_eq!(
        app.store.state().flags.get("witness_secured"),
        Some(&FlagValue::Bool(true))
    );
}
