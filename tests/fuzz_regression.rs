//! Deterministic seed-corpus and mutation regression tests for RON save,
//! settings, event-log, and save-slot validation entrypoints.

use saints_mile::dev::event_log::{EventLog, LogEntry, LogEvent};
use saints_mile::dev::quickstart::JumpPoint;
use saints_mile::state::settings::{
    GameSettings, TEXT_SPEED_DEFAULT, TEXT_SPEED_MAX, TEXT_SPEED_MIN,
};
use saints_mile::state::store::{
    is_valid_slot_name, SaveEnvelope, StateStore, MAX_SLOT_NAME_LEN, SAVE_VERSION,
};
use saints_mile::state::types::{available_party_members, relay_evidence_available, GameState};
use tempfile::TempDir;

struct XorShift64(u64);

impl XorShift64 {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
}

fn exercise_entrypoints(data: &[u8]) {
    if let Ok(text) = std::str::from_utf8(data) {
        if is_valid_slot_name(text) {
            assert!(!text.is_empty() && text.len() <= MAX_SLOT_NAME_LEN);
            assert!(!text.contains('/') && !text.contains('\\') && !text.contains('.'));
        }

        if let Ok(settings) = GameSettings::parse_ron(text) {
            assert!(settings.text_speed_multiplier.is_finite());
            assert!((TEXT_SPEED_MIN..=TEXT_SPEED_MAX).contains(&settings.text_speed_multiplier));
            assert_eq!(settings.apply_text_speed(0), 0);
            assert!(settings.apply_text_speed(30) >= 1);
        }

        if let Ok(envelope) = SaveEnvelope::parse_ron(text) {
            assert_eq!(envelope.version, SAVE_VERSION);
            let _ = envelope.state.age_phase_label();
            let _ = relay_evidence_available(&envelope.state);
            let _ = available_party_members(&envelope.state);
            let roundtrip = ron::to_string(&envelope).expect("valid envelope must serialize");
            let reparsed =
                SaveEnvelope::parse_ron(&roundtrip).expect("serialized envelope must parse");
            assert_eq!(reparsed.state.chapter, envelope.state.chapter);
            assert_eq!(reparsed.state.beat, envelope.state.beat);
        }

        let _ = ron::from_str::<Vec<LogEntry>>(text);
    }
}

#[test]
fn settings_ron_rejects_non_finite_and_clamps_extremes() {
    for payload in [
        "(text_speed_multiplier: NaN)",
        "(text_speed_multiplier: inf)",
        "(text_speed_multiplier: -inf)",
    ] {
        let parsed = GameSettings::parse_ron(payload).expect("RON float literal should parse");
        assert!(parsed.text_speed_multiplier.is_finite());
        assert!((parsed.text_speed_multiplier - TEXT_SPEED_DEFAULT).abs() < f32::EPSILON);
        assert_eq!(parsed.apply_text_speed(30), 30);
    }

    let unvalidated = GameSettings {
        text_speed_multiplier: f32::NAN,
    };
    assert_eq!(unvalidated.apply_text_speed(30), 30);

    let zero_mult = GameSettings {
        text_speed_multiplier: 0.0,
    };
    assert_eq!(zero_mult.apply_text_speed(30), 60);
}

#[test]
fn slot_names_reject_traversal_and_special_chars() {
    let dir = TempDir::new().expect("tempdir");
    let store = StateStore::new_game(dir.path());

    let long_name = "a".repeat(MAX_SLOT_NAME_LEN + 1);
    let invalid_slots = [
        "",
        ".",
        "..",
        "../escape",
        "..\\escape",
        "slot/1",
        "slot\\1",
        "slot.1",
        "slot 1",
        "slot\0name",
        long_name.as_str(),
    ];

    for bad in invalid_slots {
        assert!(!is_valid_slot_name(bad), "slot should be rejected: {:?}", bad);
        assert!(store.save(bad).is_err(), "save should fail for {:?}", bad);
        assert!(
            StateStore::delete_save(bad, dir.path()).is_err(),
            "delete_save should fail for {:?}",
            bad
        );
    }

    assert!(is_valid_slot_name("slot1"));
    assert!(is_valid_slot_name("relay_tom-01"));
}

#[test]
fn seed_corpus_and_deterministic_mutations_never_panic() {
    let mut log = EventLog::new();
    log.set_context("prologue", "p1");
    log.scene_entered("p1", "trail");
    log.log(LogEvent::Note("seed".to_string()));
    let log_ron = ron::to_string(log.entries()).expect("serialize log");

    let env_new = SaveEnvelope::new(GameState::new_game(), "Prologue");
    let env_relay = SaveEnvelope::new(JumpPoint::RelayTriage.create_state(), "Relay");
    let settings = GameSettings {
        text_speed_multiplier: 1.25,
    };

    let seeds: Vec<Vec<u8>> = vec![
        ron::to_string(&env_new).unwrap().into_bytes(),
        ron::to_string(&env_relay).unwrap().into_bytes(),
        ron::to_string(&settings).unwrap().into_bytes(),
        log_ron.into_bytes(),
        b"".to_vec(),
        b"()".to_vec(),
        b"((((((((((((((((((((((((".to_vec(),
        b"(version: 0, label: \"old\", timestamp: 0, state: ())".to_vec(),
        b"(version: 1, label: \"\x00\", timestamp: 18446744073709551615, state: ())".to_vec(),
        vec![0xff, 0xfe, 0xfd, 0x00, 0x80],
    ];

    for seed in &seeds {
        exercise_entrypoints(seed);
    }

    let mut rng = XorShift64(0x5A17_754D_11E0_2026);
    for seed in &seeds {
        if seed.is_empty() {
            continue;
        }
        for _ in 0..64 {
            let mut mutated = seed.clone();
            let mode = rng.next() % 4;
            match mode {
                0 => {
                    // Single byte flip
                    let idx = (rng.next() as usize) % mutated.len();
                    mutated[idx] ^= (rng.next() as u8) | 1;
                }
                1 => {
                    // Prefix truncation
                    let new_len = (rng.next() as usize) % mutated.len();
                    mutated.truncate(new_len);
                }
                2 => {
                    // Splice corruption
                    let idx = (rng.next() as usize) % mutated.len();
                    mutated.insert(idx, (rng.next() & 0xff) as u8);
                }
                _ => {
                    // Overwrite window with ASCII punctuation / digits
                    let idx = (rng.next() as usize) % mutated.len();
                    let bytes = b"NaN()-99999999999999999999[]{}:,\"\\";
                    mutated[idx] = bytes[(rng.next() as usize) % bytes.len()];
                }
            }
            exercise_entrypoints(&mutated);
        }
    }
}
