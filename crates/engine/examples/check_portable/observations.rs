//! The observer receives a detached witness. Keep private history in the
//! coordinator and compare only files from the same revision and toolchain.
use hermeneutic_core::{chronicle::Chronicle, encounter::Witness};
use std::{
    fmt::Write,
    hint::black_box,
    time::{Duration, Instant},
};

// Preserve the journal, all resident cuts, balances, commercial receipts,
// utterances and each listener's own interpretation. Encounter's Debug
// output is redacted, so explicitly traverse its two authorized slots.
pub(super) fn transcript(world: &Chronicle) -> Vec<u8> {
    let mut text = format!("occupation {:?}\n", world.occupation());
    for day in 1..=world.day() {
        let cut = world.on(day).unwrap();
        let record = &world.journal().records()[day as usize - 1];
        writeln!(text, "day {day} {record:?}").unwrap();
        writeln!(text, "{:?} {:?}", cut.residents(), cut.accounts()).unwrap();
        writeln!(text, "{:?} {:?}", cut.sale(), cut.credit()).unwrap();
        if let Some(turn) = cut.encounter() {
            let place = if matches!(day, 5 | 23) { 77 } else { 42 };
            writeln!(text, "{place} {} {:?}", turn.at(), turn.outcome()).unwrap();
            for slot in 0..2 {
                let id = turn.person(slot).unwrap();
                let view = world.witness(day, place, id).unwrap();
                assert!(Some(view) == turn.witness(id));
                writeln!(text, "{id} {view:?} {:?}", turn.resume(id)).unwrap();
            }
            assert!(turn.person(2).is_none());
        }
    }
    text.into_bytes()
}

// The same 100 identities query the same day and place at both horizons.
// Measure lookup before delaying consumption. Include misses and hits.
// Never include formatting, logging or sleeping in lookup_ns.
fn query(world: &Chronicle, reader: u32, mode: &str, csv: &mut String) -> Option<Witness> {
    let day = world.day();
    let start = Instant::now();
    let view = black_box(world.witness(15, 42, black_box(reader)));
    let lookup = start.elapsed().as_nanos();
    if mode == "slow" {
        std::thread::sleep(Duration::from_millis(1));
    }
    black_box(view);
    let elapsed = start.elapsed().as_nanos();
    assert_eq!(view.is_some(), matches!(reader, 7 | 8));
    writeln!(csv, "{day},{mode},{reader},{lookup},{elapsed}").unwrap();
    view
}

pub(super) fn read(world: &Chronicle, csv: &mut String) {
    let before = world.clone();
    let fast: Vec<_> = (0..100).map(|id| query(world, id, "fast", csv)).collect();
    for (reader, view) in fast.into_iter().enumerate() {
        assert!(query(world, reader as u32, "slow", csv) == view);
    }
    assert!(world == &before);
}
