//! Privacy, a full rolling window and atomic refusals in the public API.
use super::{
    Activity, Clock, Error, Perception, Probe, Refusal, Resident, ResidentError, START, Signal,
    Tension, Traits, receipt,
};
use hermeneutic_core::resident::Emotion;

fn evidence() -> [Perception; 8] {
    let mut list = std::array::from_fn(|i| Perception {
        importance: 1000,
        fidelity: 10000,
        ..receipt(7, Signal::Surprise, i as u64)
    });
    list[0] = Perception {
        source: Some(0),
        signal: Signal::Threat,
        importance: 10000,
        ..list[0]
    };
    list[1] = Perception {
        signal: Signal::Offense,
        importance: 8000,
        ..list[1]
    };
    list
}

fn private(probe: &Probe<'_>, one: &Clock) -> Vec<Resident> {
    let pair = [7, 8].map(|id| Resident::new(id, START, Traits::default()));
    let shared = evidence();
    let after = probe.advance(&pair, Activity::Wait, one, &shared).unwrap();
    let reverse = [pair[1].clone(), pair[0].clone()];
    let permuted = probe
        .advance(&reverse, Activity::Wait, one, &shared)
        .unwrap();
    assert_eq!(after, [permuted[1].clone(), permuted[0].clone()]);
    assert_eq!(after[1], probe.wait(&pair, one)[1]);
    let recipient = &after[0];
    assert_eq!(recipient.memories(), shared);
    assert_eq!(recipient.memories()[0].source, Some(0));
    assert_eq!(recipient.memories()[1].source, None);
    assert_eq!(recipient.feeling(Emotion::Fear).unwrap().level, 10000);
    assert_eq!(recipient.feeling(Emotion::Anger).unwrap().level, 8500);
    assert_eq!(recipient.feeling(Emotion::Surprise).unwrap().level, 6000);
    assert_eq!(recipient.pressure().unwrap().level, 9000);
    assert_eq!(recipient.tension(), Some(Tension::Marked));
    assert!(after[1].memories().is_empty());
    after
}

// A fresh recipient has no earlier cut that could mask a duplicate in this batch.
fn duplicate(probe: &Probe<'_>, one: &Clock) {
    let pair = [7, 8].map(|id| Resident::new(id, START, Traits::default()));
    let item = evidence()[0];
    let alias = Perception {
        source: None,
        ..item
    };
    assert_eq!(
        probe.advance(&pair, Activity::Wait, one, &[item, alias]),
        Err(ResidentError::Refused(0, Refusal::Duplicate))
    );
}

fn refuse(probe: &Probe<'_>, start: &Clock, one: &Clock, state: &[Resident]) {
    use ResidentError::Refused;
    let old = state.to_vec();
    let item = evidence()[0];
    let later = Perception {
        at: one.now + 1,
        ..item
    };
    let invalid = Perception {
        fidelity: 10001,
        ..item
    };
    let submit = |cut: &Clock, rows: &[Perception]| probe.advance(state, Activity::Wait, cut, rows);
    assert_eq!(submit(start, &[]), Err(Refused(0, Refusal::Time)));
    assert_eq!(submit(one, &[later]), Err(Refused(0, Refusal::Time)));
    duplicate(probe, one);
    assert_eq!(submit(one, &[item]), Err(Refused(0, Refusal::Duplicate)));
    assert_eq!(submit(one, &[invalid]), Err(Refused(0, Refusal::Range)));
    let overflow = Resident::new(
        9,
        START,
        Traits {
            courage: i32::MIN,
            ..Traits::default()
        },
    );
    assert_eq!(
        probe.advance(&[state[0].clone(), overflow], Activity::Wait, one, &[]),
        Err(Refused(1, Refusal::Range))
    );
    assert_eq!(state, old);
}

fn geometry(probe: &Probe<'_>, one: &Clock, person: &Resident) {
    let row = person.during(Activity::Wait);
    let invalid = Err(ResidentError::Transport(Error::Shape));
    let gpu = probe.gpu;
    assert_eq!(gpu.advance_residents(&[], one, &[], probe.width), invalid);
    assert_eq!(
        gpu.advance_residents(&[row; 1026], one, &[], probe.width),
        invalid
    );
    assert_eq!(
        gpu.advance_residents(&[row], one, &[evidence()[0]; 9], probe.width),
        invalid
    );
}

pub(super) fn check(
    probe: &Probe<'_>,
    start: &Clock,
    one: &Clock,
    end: &Clock,
    untouched: &Resident,
) -> Vec<Resident> {
    let mut state = private(probe, one);
    refuse(probe, start, one, &state);
    geometry(probe, one, &state[0]);
    let incoming = evidence().map(|e| Perception { at: end.now, ..e });
    let next = probe
        .advance(&state, Activity::Wait, end, &incoming[..1])
        .unwrap();
    assert_eq!(&next[0].memories()[..7], &evidence()[1..]);
    assert_eq!(next[0].memories()[7], incoming[0]);
    assert_eq!(next[0].memories()[0].source, None);
    assert_eq!(next[1], *untouched);
    let full = probe
        .advance(&state, Activity::Wait, end, &incoming)
        .unwrap();
    assert_eq!(full[0].memories(), incoming);
    assert_eq!(full[1], *untouched);
    println!(
        "T3 width={} recipient=7 observer=8 window=8 stress=9000 reversed=1 unknown=1",
        probe.width
    );
    println!(
        "negative width={} Time=2 Duplicate=2 Range=2 Shape=3 preserved=1",
        probe.width
    );
    state.extend(next);
    state.extend(full);
    state
}
