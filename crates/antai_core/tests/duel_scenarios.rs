use antai_core::{CombatFeedback, CombatStatus, Combatant, HeroInput, Position, Simulation};

struct Scenario {
    name: &'static str,
    aim_x: f32,
    raider_armor: u16,
    // Losses for (hero, raider). None is a miss; Some(0) is a blocked hit.
    exchanges: &'static [(u16, Option<u16>)],
}

const MELEE_EXCHANGES: &[Scenario] = &[
    Scenario {
        name: "unarmed fighters in gambesons trade until both die",
        aim_x: 0.6,
        raider_armor: 3,
        exchanges: &[
            (22, Some(22)),
            (22, Some(22)),
            (22, Some(22)),
            (22, Some(22)),
            (12, Some(12)),
        ],
    },
    Scenario {
        name: "raider behind the attack arc takes no hit",
        aim_x: -0.6,
        raider_armor: 3,
        exchanges: &[(22, None)],
    },
    Scenario {
        name: "armor absorbs the entire hit inside the attack arc",
        aim_x: 0.6,
        raider_armor: 25,
        exchanges: &[(22, Some(0))],
    },
];

#[test]
fn melee_exchanges() {
    for scenario in MELEE_EXCHANGES {
        let name = scenario.name;
        let mut sim = Simulation::new(42);
        let origin = Position::from_metres(0.0, 0.0);
        let opponent = Position::from_metres(0.6, 0.0);
        sim.duel.hero.position = origin;
        sim.duel.raider.position = opponent;
        for fighter in [&sim.duel.hero, &sim.duel.raider] {
            assert!(fighter.equipment.weapon.is_none(), "{name}");
            assert_eq!(fighter.equipment.armor.protection, 3, "{name}");
            assert_eq!(fighter.equipment.strike().damage, 25, "{name}");
        }
        sim.duel.raider.equipment.armor.protection = scenario.raider_armor;
        let attack = HeroInput {
            attack_target: Some(Position::from_metres(scenario.aim_x, 0.0)),
            ..HeroInput::default()
        };
        let (mut hero_hp, mut raider_hp) = (100, 100);

        for _ in 0..74 {
            assert!(
                sim.step(HeroInput::default()).is_empty(),
                "{name}, detection"
            );
            assert_eq!(sim.duel.raider.status(), CombatStatus::Ready, "{name}");
        }

        for (index, &(hero_loss, raider_loss)) in scenario.exchanges.iter().enumerate() {
            let at = format!("{name}, exchange {}", index + 1);
            for tick in 1..=17 {
                let input = if tick == 1 {
                    attack
                } else {
                    HeroInput::default()
                };
                assert!(sim.step(input).is_empty(), "{at}, windup tick {tick}");
                assert_eq!(sim.duel.hero.status(), CombatStatus::Windup, "{at}");
                assert_eq!(sim.duel.raider.status(), CombatStatus::Windup, "{at}");
            }

            let mut swings = Vec::new();
            let mut hits = Vec::new();
            for event in sim.step(HeroInput::default()) {
                match event {
                    CombatFeedback::Swing { attacker, .. } => swings.push(attacker),
                    CombatFeedback::Damage {
                        attacker,
                        recipient,
                        position,
                        amount,
                    } => {
                        hits.push((attacker, recipient, position, amount));
                    }
                }
            }
            assert_eq!(swings, [Combatant::Hero, Combatant::Raider], "{at}");
            let mut expected_hits = Vec::new();
            if let Some(raider_loss) = raider_loss {
                expected_hits.push((Combatant::Hero, Combatant::Raider, opponent, raider_loss));
            }
            expected_hits.push((Combatant::Raider, Combatant::Hero, origin, hero_loss));
            assert_eq!(hits, expected_hits, "{at}");

            hero_hp -= hero_loss;
            raider_hp -= raider_loss.unwrap_or_default();
            assert_eq!(
                (sim.duel.hero.health(), sim.duel.raider.health()),
                (hero_hp, raider_hp),
                "{at}"
            );
            if hero_hp == 0 && raider_hp == 0 {
                assert_eq!(sim.duel.hero.status(), CombatStatus::Dead, "{at}");
                assert_eq!(sim.duel.raider.status(), CombatStatus::Dead, "{at}");
                assert!(sim.step(attack).is_empty(), "{at}, attack after death");
                continue;
            }
            assert_eq!(sim.duel.hero.status(), CombatStatus::Recovery, "{at}");
            assert_eq!(sim.duel.raider.status(), CombatStatus::Recovery, "{at}");
            for _ in 0..27 {
                assert!(sim.step(attack).is_empty(), "{at}, attack during recovery");
            }
            assert_eq!(sim.duel.hero.status(), CombatStatus::Ready, "{at}");
            assert_eq!(sim.duel.raider.status(), CombatStatus::Ready, "{at}");
        }
    }
}

#[test]
fn escape_and_ambush() {
    use antai_core::RaiderBehavior;
    let mut sim = Simulation::default();
    sim.duel.hero.position = Position::from_metres(-0.8, 0.0);
    sim.duel.raider.position = Position::from_metres(0.6, 0.0);
    let sprint = |horizontal| HeroInput {
        horizontal,
        sprinting: true,
        ..HeroInput::default()
    };
    for _ in 0..75 {
        sim.step(HeroInput::default());
    }
    assert_eq!(sim.duel.raider.status(), CombatStatus::Windup);
    for _ in 0..105 {
        sim.step(sprint(-1.0));
    }
    assert!(matches!(
        sim.duel.raider_behavior(),
        RaiderBehavior::Searching { .. }
    ));
    for _ in 0..90 {
        sim.step(HeroInput::default());
    }
    assert_eq!(sim.duel.raider_behavior(), RaiderBehavior::Idle);
    let waiting = sim.duel.raider.position;
    for _ in 0..110 {
        if waiting.metres().0 - sim.duel.hero.position.metres().0 < 1.2 {
            break;
        }
        sim.step(sprint(1.0));
    }
    assert_eq!(sim.duel.raider.position, waiting);
    assert!(matches!(
        sim.duel.raider_behavior(),
        RaiderBehavior::Detecting { .. }
    ));
    sim.step(HeroInput {
        attack_target: Some(waiting),
        ..HeroInput::default()
    });
    for _ in 0..17 {
        sim.step(HeroInput::default());
    }
    assert_eq!(sim.duel.raider.health(), 78);
    for _ in 0..45 {
        sim.step(sprint(-1.0));
    }
    assert_eq!(sim.duel.raider_behavior(), RaiderBehavior::Idle);
    assert_eq!(sim.duel.hero.health(), 100);
}

#[test]
fn visibility_thresholds_and_search_cooldown() {
    use antai_core::{RaiderBehavior, units::UNITS_PER_METRE};
    let unit = 1.0 / f32::from(UNITS_PER_METRE);
    let mut sim = Simulation::default();
    sim.duel.raider.position = Position::from_metres(0.0, 0.0);
    sim.duel.hero.position = Position::from_metres(3.0 + unit, 0.0);
    sim.step(HeroInput::default());
    assert_eq!(sim.duel.raider_behavior(), RaiderBehavior::Idle);
    sim.duel.hero.position = Position::from_metres(3.0, 0.0);
    for _ in 0..75 {
        sim.step(HeroInput::default());
    }
    assert!(matches!(
        sim.duel.raider_behavior(),
        RaiderBehavior::Pursuing { .. }
    ));
    let (x, y) = sim.duel.raider.position.metres();
    sim.duel.hero.position = Position::from_metres(x + 4.5, y);
    sim.step(HeroInput::default());
    assert!(matches!(
        sim.duel.raider_behavior(),
        RaiderBehavior::Pursuing { .. }
    ));
    let (x, y) = sim.duel.raider.position.metres();
    sim.duel.hero.position = Position::from_metres(x + 4.5 + unit, y);
    sim.step(HeroInput::default());
    assert!(matches!(
        sim.duel.raider_behavior(),
        RaiderBehavior::Searching { .. }
    ));
    sim.duel.hero.position = Position::from_metres(x + 7.0, y);
    for remaining in (1..=90_u16).rev() {
        let progress = sim.duel.raider_behavior().alert_progress().unwrap();
        assert!((progress - f32::from(remaining) / 90.0).abs() < f32::EPSILON);
        sim.step(HeroInput::default());
    }
    assert_eq!(sim.duel.raider_behavior().alert_progress(), None);
}
