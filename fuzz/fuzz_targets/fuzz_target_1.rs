#![no_main]

use libfuzzer_sys::fuzz_target;
use saints_mile::dev::event_log::LogEntry;
use saints_mile::state::settings::{GameSettings, TEXT_SPEED_MAX, TEXT_SPEED_MIN};
use saints_mile::state::store::{is_valid_slot_name, SaveEnvelope, SAVE_VERSION};
use saints_mile::state::types::{available_party_members, relay_evidence_available};

const MAX_INPUT_BYTES: usize = 64 * 1024;

fuzz_target!(|data: &[u8]| {
    if data.len() > MAX_INPUT_BYTES {
        return;
    }

    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };

    if is_valid_slot_name(text) {
        assert!(!text.is_empty() && text.len() <= 64);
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
        let _ = ron::to_string(&envelope);
    }

    let _ = ron::from_str::<Vec<LogEntry>>(text);
});
