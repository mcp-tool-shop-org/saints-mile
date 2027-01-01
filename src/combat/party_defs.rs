//! Party member definitions — stats and skills per age phase.
//!
//! The command menu carries biography. Young Galen is not adult Galen
//! with smaller numbers. He is a different fighter because life changed him.

use crate::types::*;
use crate::combat::types::*;

/// Party member template — generates live combat data for an age phase.
pub struct PartyTemplate {
    pub id: &'static str,
    pub name: &'static str,
    pub hp: i32,
    pub nerve: i32,
    pub ammo: i32,
    pub speed: i32,
    pub accuracy: i32,
    pub damage: i32,
    pub skills: Vec<SkillId>,
    pub duo_techs: Vec<DuoTechId>,
}

/// Build Galen for a specific age phase.
pub fn galen(phase: AgePhase) -> PartyTemplate {
    match phase {
        AgePhase::Youth => PartyTemplate {
            id: "galen", name: "Galen Rook",
            hp: 30, nerve: 20, ammo: 8,
            speed: 14, accuracy: 65, damage: 7,
            skills: vec![
                SkillId::new("quick_draw"),
                SkillId::new("snap_shot"),
                SkillId::new("duck"),
                SkillId::new("sprint"),
            ],
            duo_techs: vec![],
        },
        AgePhase::YoungMan => PartyTemplate {
            id: "galen", name: "Galen Rook",
            hp: 35, nerve: 25, ammo: 10,
            speed: 13, accuracy: 68, damage: 9,
            skills: vec![
                SkillId::new("quick_draw"),
                SkillId::new("snap_shot"),
                SkillId::new("duck"),
                SkillId::new("steady_aim"),
                SkillId::new("trail_eye"),
                SkillId::new("called_shot_basic"),
                SkillId::new("cold_read"),
                SkillId::new("grit"),
            ],
            duo_techs: vec![],
        },
        AgePhase::Adult => PartyTemplate {
            id: "galen", name: "Galen Rook",
            hp: 40, nerve: 30, ammo: 12,
            speed: 12, // slower than youth — judgment replaces reflex
            accuracy: 70, // more accurate
            damage: 10, // harder-hitting
            skills: vec![
                SkillId::new("quick_draw"),
                SkillId::new("called_shot"),   // upgraded from basic
                SkillId::new("take_cover"),     // replaces duck — positional, not reactive
                SkillId::new("trail_sense"),    // passive upgrade from trail_eye
                SkillId::new("rally"),          // first outward Command skill
                SkillId::new("setup_shot"),     // party synergy — marks target
                SkillId::new("overwatch"),      // patience as power
                SkillId::new("steady_aim"),     // Voss's gift persists
                SkillId::new("cold_read"),
                SkillId::new("grit"),
            ],
            duo_techs: vec![
                DuoTechId::new("loaded_deck"),    // Galen + Eli
                DuoTechId::new("stay_with_me"),   // Galen + Ada (Ch3 unlock)
            ],
        },
        AgePhase::Older => PartyTemplate {
            id: "galen", name: "Galen Rook",
            hp: 35, nerve: 35, ammo: 10,
            speed: 8,     // much slower — hand is damaged
            accuracy: 75, // most accurate he's ever been
            damage: 12,   // hardest-hitting — one shot, certain
            skills: vec![
                SkillId::new("called_shot_precise"),  // one shot, chosen with certainty
                SkillId::new("overwatch"),             // his signature now
                SkillId::new("initiative_read"),       // predicts enemy action
                SkillId::new("party_command"),         // directs others' turns
                SkillId::new("judgment_shot"),         // devastating single strike
                SkillId::new("steady_aim"),            // the gift that outlives the giver
                SkillId::new("cold_read"),
                SkillId::new("grit"),
            ],
            duo_techs: vec![
                DuoTechId::new("loaded_deck"),
                DuoTechId::new("stay_with_me"),
            ],
        },
    }
}

/// Build Eli for the adult party.
pub fn eli_adult() -> PartyTemplate {
    PartyTemplate {
        id: "eli", name: "Eli Winter",
        hp: 30, nerve: 25, ammo: 8,
        speed: 10, accuracy: 50, damage: 6,
        skills: vec![
            SkillId::new("sidearm"),
            SkillId::new("fast_talk"),
            SkillId::new("quick_hands"),
            SkillId::new("bluff"),
            SkillId::new("dirty_trick"),
            SkillId::new("patch_up"),
            SkillId::new("read_the_room"),   // Ch3 unlock
            SkillId::new("double_down"),     // Ch3 unlock
            // Loyalty line: grayed out, not here yet
        ],
        duo_techs: vec![
            DuoTechId::new("loaded_deck"),
            DuoTechId::new("second_opinion"), // Eli + Ada
        ],
    }
}

/// Build Ada Mercer.
pub fn ada() -> PartyTemplate {
    PartyTemplate {
        id: "ada", name: "Dr. Ada Mercer",
        hp: 25, nerve: 30, ammo: 4,  // derringer only
        speed: 8, accuracy: 40, damage: 4,
        skills: vec![
            SkillId::new("treat_wounds"),
            SkillId::new("tourniquet"),
            SkillId::new("steady_nerves"),
            SkillId::new("smelling_salts"),
            SkillId::new("derringer"),
            // Diagnosis line unlocks Ch4
            // Tonics line unlocks Ch5
        ],
        duo_techs: vec![
            DuoTechId::new("stay_with_me"),   // Ada + Galen
            DuoTechId::new("second_opinion"), // Ada + Eli
        ],
    }
}

/// Initialization tuple for a single combat party slot:
/// `(id, name, hp, nerve, ammo, speed, accuracy, damage, skills, duo_techs, wounds)`.
pub type CombatPartyTuple = (
    String,
    String,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    Vec<SkillId>,
    Vec<DuoTechId>,
    Vec<Wound>,
);

impl PartyTemplate {
    /// Convert to the tuple format the combat engine expects.
    pub fn to_combat_tuple(&self) -> CombatPartyTuple {
        (
            self.id.to_string(),
            self.name.to_string(),
            self.hp, self.nerve, self.ammo,
            self.speed, self.accuracy, self.damage,
            self.skills.clone(),
            self.duo_techs.clone(),
            vec![],
        )
    }
}

/// Build the Ch3 adult party (Galen + Eli + Ada after join).
pub fn ch3_party() -> Vec<CombatPartyTuple> {
    vec![
        galen(AgePhase::Adult).to_combat_tuple(),
        eli_adult().to_combat_tuple(),
        ada().to_combat_tuple(),
    ]
}

/// Build the Ch3 party before Ada joins (Galen + Eli only).
pub fn ch3_party_pre_ada() -> Vec<CombatPartyTuple> {
    vec![
        galen(AgePhase::Adult).to_combat_tuple(),
        eli_adult().to_combat_tuple(),
    ]
}

/// Build Rosa Varela — Ranch Hand.
/// She is not "the tank." She is land, blood, memory, distrust, and physical certainty.
pub fn rosa() -> PartyTemplate {
    PartyTemplate {
        id: "rosa", name: "Rosa Varela",
        hp: 38, nerve: 22, ammo: 6,
        speed: 9,      // not fast — deliberate, physical
        accuracy: 55,   // rifle, not pistol
        damage: 11,     // hardest-hitting party member besides older Galen
        skills: vec![
            SkillId::new("lariat"),       // rope restraint, crowd control
            SkillId::new("brace"),        // damage reduction stance, bodyguard
            SkillId::new("rifle_shot"),   // strong, slow
            SkillId::new("grit"),         // self-heal through stubbornness (shared with Galen)
        ],
        duo_techs: vec![
            DuoTechId::new("rope_and_shot"),    // Rosa + Galen
            DuoTechId::new("fencepost_thunder"), // Rosa + Lucien (later)
        ],
    }
}

/// Build Reverend Miriam Slate — Preacher.
/// She is not "the buff class." She holds rooms by voice, conviction, and timing.
pub fn miriam() -> PartyTemplate {
    PartyTemplate {
        id: "miriam", name: "Rev. Miriam Slate",
        hp: 28, nerve: 35, ammo: 3,  // near-unarmed, highest nerve in the game
        speed: 7,      // deliberate, not slow — measured
        accuracy: 35,   // not a shooter
        damage: 3,      // shotgun is last resort
        skills: vec![
            SkillId::new("hymn"),           // party nerve restoration
            SkillId::new("witness"),         // battlefield awareness, enemy-read buff
            SkillId::new("sermon"),          // channeled party buff — her signature
            SkillId::new("rebuke"),          // single-target nerve attack through conviction
            SkillId::new("shotgun"),         // last resort — slow, devastating, rare
        ],
        duo_techs: vec![
            DuoTechId::new("false_confession"),   // Miriam + Eli
            DuoTechId::new("sheltered_fire"),      // Miriam + Rosa
        ],
    }
}

/// Build the Ch5 roster: Galen + Eli + Ada + Rosa + Miriam.
/// 5 members, 4 active slots. First swap decision.
pub fn ch5_roster() -> Vec<CombatPartyTuple> {
    vec![
        galen(AgePhase::Adult).to_combat_tuple(),
        eli_adult().to_combat_tuple(),
        ada().to_combat_tuple(),
        rosa().to_combat_tuple(),
        miriam().to_combat_tuple(),
    ]
}

/// Build Lucien "Fuse" Marr — Dynamiter.
/// He is NOT a party member in Chapter 6. He is an antagonist.
/// Do not make him likable. Make him competent and hateable.
pub fn lucien() -> PartyTemplate {
    PartyTemplate {
        id: "lucien", name: "Lucien \"Fuse\" Marr",
        hp: 32, nerve: 18, ammo: 5,  // demolitions, not gunfighting
        speed: 8,
        accuracy: 48,   // not a marksman
        damage: 8,      // moderate direct, massive environmental
        skills: vec![
            SkillId::new("throw_dynamite"),    // delayed AOE
            SkillId::new("quick_fuse"),         // instant but weaker
            SkillId::new("pistol"),             // standard shot
            SkillId::new("demolish"),           // destroy cover/terrain
            SkillId::new("gut_feeling"),         // self-buff when wounded
        ],
        duo_techs: vec![
            DuoTechId::new("fencepost_thunder"), // Lucien + Rosa
        ],
    }
}

/// Build the Ch4 full party: Galen + Eli + Ada + Rosa.
/// This is the 90s JRPG party in full.
pub fn ch4_party() -> Vec<CombatPartyTuple> {
    vec![
        galen(AgePhase::Adult).to_combat_tuple(),
        eli_adult().to_combat_tuple(),
        ada().to_combat_tuple(),
        rosa().to_combat_tuple(),
    ]
}

/// Canonical partner pairs for all 7 authored duo techs.
pub fn duo_tech_members(duo_id: &str) -> Option<(&'static str, &'static str)> {
    match duo_id {
        "loaded_deck" => Some(("galen", "eli")),
        "stay_with_me" => Some(("galen", "ada")),
        "second_opinion" => Some(("eli", "ada")),
        "rope_and_shot" => Some(("rosa", "galen")),
        "fencepost_thunder" => Some(("rosa", "lucien")),
        "false_confession" => Some(("miriam", "eli")),
        "sheltered_fire" => Some(("miriam", "rosa")),
        _ => None,
    }
}

/// Build the default runtime DuoTechRegistry containing all 7 authored duo techs.
pub fn default_duo_tech_registry() -> crate::combat::engine::DuoTechRegistry {
    struct DuoSpec {
        id: &'static str,
        name: &'static str,
        desc: &'static str,
        members: (&'static str, &'static str),
        ammo: i32,
        nerve: i32,
        damage: i32,
        nerve_damage: i32,
    }

    let mut reg = crate::combat::engine::DuoTechRegistry::new();
    let specs = [
        DuoSpec {
            id: "loaded_deck",
            name: "Loaded Deck",
            desc: "Eli draws their eye; Galen takes the shot.",
            members: ("galen", "eli"),
            ammo: 2, nerve: 4, damage: 18, nerve_damage: 10,
        },
        DuoSpec {
            id: "stay_with_me",
            name: "Stay With Me",
            desc: "Galen pins the line while Ada steadies the fire.",
            members: ("galen", "ada"),
            ammo: 1, nerve: 4, damage: 14, nerve_damage: 8,
        },
        DuoSpec {
            id: "second_opinion",
            name: "Second Opinion",
            desc: "Eli bluffs an opening and Ada exploits the weak spot.",
            members: ("eli", "ada"),
            ammo: 1, nerve: 4, damage: 13, nerve_damage: 10,
        },
        DuoSpec {
            id: "rope_and_shot",
            name: "Rope and Shot",
            desc: "Rosa snags the target out of cover; Galen finishes it.",
            members: ("rosa", "galen"),
            ammo: 2, nerve: 4, damage: 20, nerve_damage: 9,
        },
        DuoSpec {
            id: "fencepost_thunder",
            name: "Fencepost Thunder",
            desc: "Rosa herds them tight; Lucien lights the charge.",
            members: ("rosa", "lucien"),
            ammo: 2, nerve: 5, damage: 22, nerve_damage: 12,
        },
        DuoSpec {
            id: "false_confession",
            name: "False Confession",
            desc: "Miriam's sermon and Eli's misdirection shatter enemy nerve.",
            members: ("miriam", "eli"),
            ammo: 0, nerve: 5, damage: 12, nerve_damage: 14,
        },
        DuoSpec {
            id: "sheltered_fire",
            name: "Sheltered Fire",
            desc: "Miriam holds the line while Rosa takes a braced rifle shot.",
            members: ("miriam", "rosa"),
            ammo: 1, nerve: 4, damage: 16, nerve_damage: 10,
        },
    ];

    for spec in specs {
        reg.register(DuoTech {
            id: DuoTechId::new(spec.id),
            name: spec.name.to_string(),
            description: spec.desc.to_string(),
            members: (CharacterId::new(spec.members.0), CharacterId::new(spec.members.1)),
            unlock: UnlockCondition::StartOfPhase(AgePhase::Adult),
            cost: DuoTechCost { ammo: spec.ammo, nerve: spec.nerve, both_turns: true },
            effect: DuoTechEffect {
                description: spec.desc.to_string(),
                damage: spec.damage,
                accuracy_bonus: 15,
                nerve_damage: spec.nerve_damage,
                special: None,
            },
        });
    }
    reg
}

/// Build the default runtime SkillRegistry with age-aware variants and costs.
pub fn default_skill_registry() -> crate::combat::engine::SkillRegistry {
    let mut reg = crate::combat::engine::SkillRegistry::new();

    let register_uniform = |reg: &mut crate::combat::engine::SkillRegistry,
                            id: &str,
                            name: &str,
                            line: SkillLine,
                            ammo: i32,
                            nerve: i32,
                            cooldown_turns: u8,
                            accuracy: i32,
                            damage: i32,
                            speed_priority: i32,
                            nerve_damage: i32| {
        let variants = [
            AgePhase::Youth,
            AgePhase::YoungMan,
            AgePhase::Adult,
            AgePhase::Older,
        ]
        .into_iter()
        .map(|phase| AgeVariant {
            phase,
            accuracy,
            damage,
            speed_priority,
            nerve_damage,
            description_override: None,
        })
        .collect();

        reg.register(Skill {
            id: SkillId::new(id),
            name: name.to_string(),
            description: name.to_string(),
            line,
            unlock: UnlockCondition::StartOfPhase(AgePhase::Youth),
            age_variants: variants,
            cost: SkillCost { ammo, nerve, cooldown_turns },
        });
    };

    // Galen's Quick Draw changes with age — youth is fastest, older is steadier.
    reg.register(Skill {
        id: SkillId::new("quick_draw"),
        name: "Quick Draw".to_string(),
        description: "Fast draw under pressure.".to_string(),
        line: SkillLine::Deadeye,
        unlock: UnlockCondition::StartOfPhase(AgePhase::Youth),
        age_variants: vec![
            AgeVariant { phase: AgePhase::Youth, accuracy: 0, damage: 7, speed_priority: 4, nerve_damage: 2, description_override: None },
            AgeVariant { phase: AgePhase::YoungMan, accuracy: 3, damage: 9, speed_priority: 3, nerve_damage: 3, description_override: None },
            AgeVariant { phase: AgePhase::Adult, accuracy: 5, damage: 11, speed_priority: 2, nerve_damage: 4, description_override: None },
            AgeVariant { phase: AgePhase::Older, accuracy: 10, damage: 13, speed_priority: 0, nerve_damage: 5, description_override: None },
        ],
        cost: SkillCost { ammo: 1, nerve: 0, cooldown_turns: 0 },
    });

    register_uniform(&mut reg, "snap_shot", "Snap Shot", SkillLine::Deadeye, 1, 0, 0, -5, 8, 2, 2);
    register_uniform(&mut reg, "called_shot_basic", "Called Shot", SkillLine::Deadeye, 1, 0, 0, 8, 10, 0, 3);
    register_uniform(&mut reg, "called_shot", "Called Shot", SkillLine::Deadeye, 1, 0, 0, 10, 13, 0, 4);
    register_uniform(&mut reg, "called_shot_precise", "Called Shot", SkillLine::Deadeye, 1, 0, 0, 15, 16, 0, 5);
    register_uniform(&mut reg, "steady_aim", "Steady Aim", SkillLine::Deadeye, 1, 0, 0, 15, 11, -1, 3);
    register_uniform(&mut reg, "overwatch", "Overwatch", SkillLine::Deadeye, 1, 0, 0, 10, 10, 1, 4);
    register_uniform(&mut reg, "dead_drop", "Dead Drop", SkillLine::Deadeye, 2, 5, 2, 10, 20, 0, 8);
    register_uniform(&mut reg, "judgment_shot", "Judgment Shot", SkillLine::Deadeye, 2, 4, 2, 15, 22, -1, 8);

    register_uniform(&mut reg, "duck", "Duck", SkillLine::Trailcraft, 0, 0, 0, 0, 0, 2, 0);
    register_uniform(&mut reg, "sprint", "Sprint", SkillLine::Trailcraft, 0, 0, 0, 0, 0, 3, 0);
    register_uniform(&mut reg, "trail_eye", "Trail Eye", SkillLine::Trailcraft, 0, 1, 0, 10, 6, 1, 4);
    register_uniform(&mut reg, "trail_sense", "Trail Sense", SkillLine::Trailcraft, 0, 1, 0, 12, 7, 1, 5);
    register_uniform(&mut reg, "cold_read", "Cold Read", SkillLine::Trailcraft, 0, 2, 0, 10, 5, 0, 7);
    register_uniform(&mut reg, "take_cover", "Take Cover", SkillLine::Trailcraft, 0, 0, 0, 0, 0, 1, 0);

    register_uniform(&mut reg, "rally", "Rally", SkillLine::Command, 0, 3, 0, 10, 5, 0, 6);
    register_uniform(&mut reg, "setup_shot", "Setup Shot", SkillLine::Command, 1, 0, 0, 8, 9, 1, 4);
    register_uniform(&mut reg, "grit", "Grit", SkillLine::Command, 0, 0, 0, 5, 7, 0, 3);
    register_uniform(&mut reg, "initiative_read", "Initiative Read", SkillLine::Command, 0, 2, 0, 10, 6, 2, 5);
    register_uniform(&mut reg, "party_command", "Party Command", SkillLine::Command, 0, 3, 0, 10, 8, 1, 6);

    // Eli
    register_uniform(&mut reg, "sidearm", "Sidearm", SkillLine::Hustle, 1, 0, 0, 5, 7, 1, 2);
    register_uniform(&mut reg, "fast_talk", "Fast Talk", SkillLine::Hustle, 0, 2, 0, 10, 4, 1, 8);
    register_uniform(&mut reg, "quick_hands", "Quick Hands", SkillLine::Hustle, 1, 0, 0, 5, 6, 3, 2);
    register_uniform(&mut reg, "read_the_room", "Read The Room", SkillLine::Hustle, 0, 2, 0, 10, 4, 1, 6);
    register_uniform(&mut reg, "bluff", "Bluff", SkillLine::Deceit, 0, 3, 0, 10, 4, 0, 10);
    register_uniform(&mut reg, "dirty_trick", "Dirty Trick", SkillLine::Deceit, 0, 1, 0, 10, 6, 1, 6);
    register_uniform(&mut reg, "double_down", "Double Down", SkillLine::Deceit, 1, 2, 0, 5, 11, 0, 6);
    register_uniform(&mut reg, "patch_up", "Patch Up", SkillLine::Hustle, 0, 2, 0, 10, 4, 0, 2);

    // Ada
    register_uniform(&mut reg, "treat_wounds", "Treat Wounds", SkillLine::Triage, 0, 2, 0, 15, 4, 0, 2);
    register_uniform(&mut reg, "tourniquet", "Tourniquet", SkillLine::Triage, 0, 2, 0, 15, 4, 0, 2);
    register_uniform(&mut reg, "steady_nerves", "Steady Nerves", SkillLine::Tonics, 0, 2, 0, 15, 4, 0, 4);
    register_uniform(&mut reg, "smelling_salts", "Smelling Salts", SkillLine::Tonics, 0, 1, 0, 15, 4, 1, 4);
    register_uniform(&mut reg, "derringer", "Derringer", SkillLine::Diagnosis, 1, 0, 0, 10, 6, 1, 2);

    // Rosa
    register_uniform(&mut reg, "lariat", "Lariat", SkillLine::Lariat, 0, 2, 0, 10, 8, 1, 6);
    register_uniform(&mut reg, "brace", "Brace", SkillLine::Guard, 0, 1, 0, 10, 6, 0, 3);
    register_uniform(&mut reg, "rifle_shot", "Rifle Shot", SkillLine::Break, 1, 0, 0, 8, 13, 0, 4);

    // Miriam
    register_uniform(&mut reg, "hymn", "Hymn", SkillLine::Hymn, 0, 2, 0, 20, 4, 0, 6);
    register_uniform(&mut reg, "witness", "Witness", SkillLine::Witness, 0, 2, 0, 20, 4, 0, 7);
    register_uniform(&mut reg, "sermon", "Sermon", SkillLine::Intercession, 0, 3, 0, 20, 5, 0, 9);
    register_uniform(&mut reg, "rebuke", "Rebuke", SkillLine::Intercession, 0, 2, 0, 20, 5, 0, 11);
    register_uniform(&mut reg, "shotgun", "Shotgun", SkillLine::Witness, 1, 0, 0, 15, 14, -1, 6);

    // Lucien
    register_uniform(&mut reg, "throw_dynamite", "Throw Dynamite", SkillLine::Charges, 1, 3, 2, 10, 18, -1, 10);
    register_uniform(&mut reg, "quick_fuse", "Quick Fuse", SkillLine::Charges, 1, 1, 0, 8, 11, 1, 6);
    register_uniform(&mut reg, "pistol", "Pistol", SkillLine::Smoke, 1, 0, 0, 8, 8, 0, 3);
    register_uniform(&mut reg, "demolish", "Demolish", SkillLine::Collapse, 1, 2, 1, 10, 12, 0, 6);
    register_uniform(&mut reg, "gut_feeling", "Gut Feeling", SkillLine::Smoke, 0, 1, 0, 10, 7, 1, 4);

    reg
}
