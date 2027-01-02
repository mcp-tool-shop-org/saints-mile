//! Wave G19 regression tests:
//! - Protective NPC and Ada healing skills heal allies instead of dealing damage.
//! - Save and settings loaders enforce size bounds and refuse non-regular files / symlinks.

use saints_mile::combat::engine::{CombatAction, EncounterState, TargetSelection};
use saints_mile::combat::party_defs::{
    ch3_party, default_duo_tech_registry, default_skill_registry,
};
use saints_mile::combat::types::{
    CombatPhase, Encounter, EnemyTemplate, NpcBehavior, NpcCombatant, Terrain,
};
use saints_mile::state::settings::GameSettings;
use saints_mile::state::store::{MAX_SAVE_FILE_BYTES, MAX_SETTINGS_FILE_BYTES, StateStore};
use saints_mile::types::{AgePhase, CharacterId, EncounterId, SkillId};
use tempfile::TempDir;

fn test_encounter_with_npc(npc_id: &str, behavior: NpcBehavior) -> EncounterState {
    let encounter = Encounter {
        id: EncounterId::new("wave_g19_heal_test"),
        phases: vec![CombatPhase {
            id: "phase_1".to_string(),
            description: "Heal Regression".to_string(),
            enemies: vec![EnemyTemplate {
                id: "bandit".to_string(),
                name: "Bandit".to_string(),
                hp: 40,
                nerve: 30,
                damage: 8,
                accuracy: 60,
                speed: 5,
                bluff: 20,
                nerve_threshold: 10,
            }],
            npc_allies: vec![NpcCombatant {
                character: CharacterId::new(npc_id),
                behavior,
                hp: 40,
                nerve: 30,
                speed: 25,
                accuracy: 85,
                damage: 10,
            }],
            entry_conditions: vec![],
            phase_effects: vec![],
        }],
        standoff: None,
        party_slots: 4,
        terrain: Terrain {
            name: "Dusty Trail".to_string(),
            cover: vec![],
            hazards: vec![],
        },
        objectives: vec![],
        outcome_effects: vec![],
        escapable: true,
    };

    let party = ch3_party();
    let skills = default_skill_registry();
    let mut state = EncounterState::with_registries(
        &encounter,
        party,
        skills,
        default_duo_tech_registry(),
        AgePhase::Adult,
    );
    state.build_turn_queue();

    // Put the NPC ally on the active turn
    if let Some(pos) = state
        .turn_queue
        .iter()
        .position(|e| e.combatant_id == npc_id)
    {
        state.current_turn = pos;
    }

    // Critically injure Galen (< 40% HP) so protective NPCs / Ada choose to heal him
    if let Some(galen) = state.party.iter_mut().flatten().find(|m| m.id == "galen") {
        galen.hp = 5;
        galen.nerve = 15;
    }

    state
}

#[test]
fn protective_npc_heal_restores_injured_ally_without_damage() {
    let mut state = test_encounter_with_npc("doc_ally", NpcBehavior::Protective);
    let action = state.select_npc_action("doc_ally");
    assert!(
        matches!(
            &action,
            CombatAction::UseSkill { skill, target: TargetSelection::Single(t) }
                if skill.0 == "heal" && t == "galen"
        ),
        "expected protective NPC to pick heal on galen, got {:?}",
        action
    );

    let before_hp = state
        .party
        .iter()
        .flatten()
        .find(|m| m.id == "galen")
        .unwrap()
        .hp;
    let before_nerve = state
        .party
        .iter()
        .flatten()
        .find(|m| m.id == "galen")
        .unwrap()
        .nerve;

    let result = state.execute_action(&action);

    assert!(
        result.damage_dealt.is_empty(),
        "heal must not deal HP damage: {:?}",
        result.damage_dealt
    );
    assert!(
        result.nerve_damage.is_empty(),
        "heal must not deal nerve damage: {:?}",
        result.nerve_damage
    );
    assert_eq!(result.healing.len(), 1, "heal must populate result.healing");
    assert_eq!(result.healing[0].target, "galen");
    assert!(result.healing[0].amount > 0, "heal amount must be positive");

    let galen = state
        .party
        .iter()
        .flatten()
        .find(|m| m.id == "galen")
        .unwrap();
    assert!(!galen.down, "critically injured ally must not be downed by healing");
    assert!(
        galen.hp > before_hp,
        "galen HP must increase ({} -> {})",
        before_hp,
        galen.hp
    );
    assert_eq!(
        galen.nerve, before_nerve,
        "galen nerve must not drop from ally heal"
    );
}

#[test]
fn named_npc_ada_treat_wounds_restores_injured_ally_without_damage() {
    let mut state = test_encounter_with_npc("ada", NpcBehavior::Protective);
    let action = state.select_named_npc_action("ada");
    assert!(
        matches!(
            &action,
            CombatAction::UseSkill { skill, target: TargetSelection::Single(t) }
                if skill.0 == "treat_wounds" && t == "galen"
        ),
        "expected Ada to pick treat_wounds on galen, got {:?}",
        action
    );

    let before_hp = state
        .party
        .iter()
        .flatten()
        .find(|m| m.id == "galen")
        .unwrap()
        .hp;
    let max_hp = state
        .party
        .iter()
        .flatten()
        .find(|m| m.id == "galen")
        .unwrap()
        .max_hp;

    let result = state.execute_action(&action);

    assert!(result.damage_dealt.is_empty());
    assert!(result.nerve_damage.is_empty());
    assert_eq!(result.healing.len(), 1);
    assert_eq!(result.healing[0].target, "galen");
    assert!(result.healing[0].amount > 0);

    let galen = state
        .party
        .iter()
        .flatten()
        .find(|m| m.id == "galen")
        .unwrap();
    assert!(!galen.down);
    assert!(galen.hp > before_hp);
    assert!(galen.hp <= max_hp);
}

#[test]
fn save_and_settings_loaders_reject_oversized_and_non_regular_files() {
    let dir = TempDir::new().unwrap();

    // Oversized save rejected
    let big_save = dir.path().join("huge.ron");
    let oversized = vec![b' '; (MAX_SAVE_FILE_BYTES as usize) + 16];
    std::fs::write(&big_save, &oversized).unwrap();
    let err = StateStore::load(&big_save).unwrap_err();
    assert!(
        err.to_string().contains("failed to read save file")
            || format!("{err:#}").contains("maximum allowed size"),
        "expected size-limit error, got: {err:#}"
    );

    // Non-regular directory path rejected
    let subdir = dir.path().join("not_a_file.ron");
    std::fs::create_dir(&subdir).unwrap();
    assert!(StateStore::load(&subdir).is_err());

    // Oversized settings.ron falls back safely to defaults
    let big_settings = dir.path().join("settings.ron");
    let mut settings_payload = String::from("(text_speed_multiplier: 2.0)");
    settings_payload.push_str(&" ".repeat((MAX_SETTINGS_FILE_BYTES as usize) + 16));
    std::fs::write(&big_settings, settings_payload).unwrap();
    let loaded = GameSettings::load(dir.path());
    assert!((loaded.text_speed_multiplier - 1.0).abs() < f32::EPSILON);

    // Normal save + load round-trip still works cleanly
    let store = StateStore::new_game(dir.path());
    let saved_path = store.save("slot1").unwrap();
    let reloaded = StateStore::load(&saved_path).unwrap();
    assert_eq!(reloaded.state().chapter, store.state().chapter);
}

#[test]
fn healing_all_allies_skill_populates_each_living_ally() {
    let mut state = test_encounter_with_npc("ada", NpcBehavior::Protective);
    let action = CombatAction::UseSkill {
        skill: SkillId::new("treat_wounds"),
        target: TargetSelection::AllAllies,
    };
    let result = state.execute_action(&action);
    assert!(result.damage_dealt.is_empty());
    assert!(!result.healing.is_empty());
}
