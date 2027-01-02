//! Only the four camera changes and the presentation of a free journey
//! can add submissions. Every simulation request and answer must match.
use hermeneutic_core::{package::Transaction, society::Program};

const SESSION: u32 = Program::Session as u32;
const AGENDA: u32 = Program::Agenda as u32;
const REPORT: &str = "REPORT 1 19 16 arrived 1310400";

// One catalog, 29 calls on the teaching day, 19 on later days and
// a final catalog. The presented journey splits day 16 into two commands.
const PLAIN: [(usize, u32, &str); 2] = [(0, SESSION, ""), (581, SESSION, "DAY")];
const VISIT: [(usize, u32, &str); 11] = [
    (0, SESSION, ""),
    (106, SESSION, "LOCATE 0 1"),
    (202, SESSION, "LOCATE 0 none"),
    (298, SESSION, "LOCATE 0 42"),
    (309, AGENDA, "WAIT"),
    (310, SESSION, "WAIT"),
    (311, SESSION, "WAIT"),
    (321, SESSION, REPORT),
    (322, SESSION, REPORT),
    (399, SESSION, "LOCATE 0 none"),
    (590, SESSION, "DAY"),
];

fn business(row: &Transaction<'_>) -> bool {
    !matches!((row.job, row.operation), (14, SESSION | AGENDA))
}

fn schedule(rows: &[Transaction<'_>], expected: &[(usize, u32, &str)]) -> bool {
    rows.iter()
        .enumerate()
        .filter(|(_, row)| !business(row))
        .map(|(index, row)| (index, row.operation, row.command))
        .eq(expected.iter().copied())
}

fn decisions<'a>(
    rows: &'a [Transaction<'a>],
) -> impl Iterator<Item = (u32, u32, &'a [u8], &'a [u8])> {
    rows.iter()
        .filter(|row| business(row))
        .map(|r| (r.job, r.operation, r.input, r.output))
}

pub(super) fn same(plain: &[Transaction<'_>], seen: &[Transaction<'_>]) -> bool {
    plain.len() == 582
        && seen.len() == 591
        && schedule(plain, &PLAIN)
        && schedule(seen, &VISIT)
        && decisions(plain).eq(decisions(seen))
}
