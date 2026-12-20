use super::*;
fn winding(hp: u16, ticks: u16, direction: Vec2) -> State {
    State::Alive {
        hp: NonZeroU16::new(hp).unwrap(),
        phase: Phase::Windup { direction, ticks },
    }
}

#[test]
fn armor_and_death_interrupt_a_pending_strike() {
    let state = winding(4, 2, Vec2::X);
    assert_eq!(
        state.transition(Event::Hit(2), UNARMED, 3),
        (state, Outcome::Damage(0))
    );
    let (hurt, result) = state.transition(Event::Hit(4), UNARMED, 3);
    assert_eq!((hurt, result), (winding(3, 2, Vec2::X), Outcome::Damage(1)));
    assert_eq!(
        hurt.transition(Event::Hit(20), UNARMED, 3),
        (State::Dead, Outcome::Damage(3))
    );
    for event in [Event::Tick, Event::Request(Vec2::X), Event::Hit(20)] {
        assert_eq!(
            State::Dead.transition(event, UNARMED, 0),
            (State::Dead, Outcome::None)
        );
    }
}
