//! Frozen private appraisals. Each of ten people receives exactly one signal.
use super::{Activity, Clock, ONE, Probe, Resident, Signal, Tension, Traits, receipt};
use hermeneutic_core::resident::{Emotion, Feeling};

const TRAITS: Traits = Traits {
    courage: -3000,
    empathy: 2000,
    trust: -1000,
    pride: 5000,
    temper: 2000,
    honesty: -8000,
    sociability: 1000,
    humor: 2000,
    self_control: -10000,
    romantic_boldness: 10000,
};
const AXES: [Emotion; 10] = [
    Emotion::Joy,
    Emotion::Sadness,
    Emotion::Fear,
    Emotion::Anger,
    Emotion::Disgust,
    Emotion::Surprise,
    Emotion::Shame,
    Emotion::Guilt,
    Emotion::Jealousy,
    Emotion::Boredom,
];
const BASE: [u32; 10] = [1600, 300, 800, 700, 0, 0, 0, 0, 0, 0];
const CAUSES: [Signal; 10] = [
    Signal::Gain,
    Signal::Loss,
    Signal::Threat,
    Signal::Offense,
    Signal::Revulsion,
    Signal::Surprise,
    Signal::Exposure,
    Signal::Remorse,
    Signal::Exclusion,
    Signal::Idle,
];
const PEAKS: [[u32; 10]; 10] = [
    [7600, 300, 800, 700, 0, 0, 0, 0, 0, 0],
    [1600, 6300, 800, 700, 0, 0, 0, 0, 0, 0],
    [1600, 300, 6800, 700, 0, 0, 0, 0, 0, 0],
    [1600, 300, 800, 6700, 0, 0, 0, 0, 0, 0],
    [1600, 300, 800, 700, 6000, 0, 0, 0, 0, 0],
    [1600, 300, 800, 700, 0, 6000, 0, 0, 0, 0],
    [1600, 300, 800, 700, 0, 0, 6000, 0, 0, 0],
    [1600, 300, 800, 700, 0, 0, 0, 6000, 0, 0],
    [1600, 300, 800, 700, 0, 0, 0, 0, 6000, 0],
    [1600, 300, 800, 700, 0, 0, 0, 0, 0, 6000],
];
const PRESSURE: [u32; 10] = [0, 3000, 3000, 3000, 3000, 0, 3000, 3000, 3000, 0];

fn tracks(person: &Resident) -> [Feeling; 10] {
    AXES.map(|axis| person.feeling(axis).unwrap())
}

fn stimulate(probe: &Probe<'_>, one: &Clock) -> Vec<Resident> {
    let people: Vec<_> = (100..110)
        .map(|id| Resident::new(id, ONE, TRAITS))
        .collect();
    let signals: Vec<_> = people
        .iter()
        .zip(CAUSES)
        .map(|(p, cause)| receipt(p.id(), cause, 0x1_0000_0000 + u64::from(p.id())))
        .collect();
    let mut affected = Vec::new();
    for (group, inputs) in people.chunks(5).zip(signals.chunks(5)) {
        affected.extend(probe.advance(group, Activity::Wait, one, inputs).unwrap());
    }
    assert_eq!(affected.len(), 10);
    for (i, p) in affected.iter().enumerate() {
        assert_eq!(p.id(), people[i].id());
        assert_eq!(p.traits(), TRAITS);
        assert_eq!(p.memories(), [signals[i]]);
        assert_eq!(tracks(p).map(|f| f.baseline), BASE);
        assert_eq!(tracks(p).map(|f| f.level), PEAKS[i]);
        assert_eq!(p.pressure().unwrap().level, PRESSURE[i]);
    }
    assert_eq!(affected[1].tension(), Some(Tension::Tense));
    assert_eq!(affected[5].tension(), Some(Tension::None));
    affected
}

pub(super) fn check(probe: &Probe<'_>, one: &Clock) -> Vec<Resident> {
    let first = probe.cut(one, ONE + 17);
    let half = probe.cut(&first, ONE + 43200);
    let end = probe.cut(one, ONE + 604800);
    assert_eq!(probe.cut(&half, end.now), end);
    let mut affected = stimulate(probe, one);
    let sleep = |people: &[Resident], cut: &Clock| {
        probe.advance(people, Activity::Sleep, cut, &[]).unwrap()
    };
    let direct = sleep(&affected, &end);
    let pause = sleep(&affected, &first);
    let middle = sleep(&pause, &half);
    assert_eq!(
        middle[1].pressure(),
        Some(Feeling {
            origin: 3000,
            age: 172800,
            level: 1500,
            baseline: 0
        })
    );
    assert_eq!(sleep(&middle, &end), direct);
    for (p, before) in direct.iter().zip(&affected) {
        assert_eq!(p.traits(), TRAITS);
        assert_eq!(p.memories(), before.memories());
        assert_eq!(tracks(p).map(|f| f.level), BASE);
        assert_eq!(tracks(p).map(|f| f.baseline), BASE);
        assert_eq!(p.pressure().unwrap().level, 0);
        assert_eq!(p.tension(), Some(Tension::None));
    }
    println!(
        "T2 width={} axes=10 traits=10 pressure=3000,1500,0 resumed=1",
        probe.width
    );
    affected.extend(direct);
    affected
}
