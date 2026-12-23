//! Word offsets shared between controller invocations.
//! Only the input, receipt and public output survive closing the script.
use hermeneutic_schema::{
    batch::{FENCE, Mode},
    program::SLOT,
};
pub(super) const HEADER: u32 = Mode::Play.header() as u32;
pub(super) const STATUS: u32 = Mode::Play.status() as u32;
pub(super) const OUTPUT: u32 = STATUS + 2;
pub(super) const HEAP: u32 = Mode::Play.workspace() as u32;
pub(super) const CHILD: u32 = SLOT as u32;
pub(super) const INNER: u32 = CHILD + FENCE as u32;
pub(super) const END: u32 = CHILD + Mode::Floor.stride() as u32;
pub(super) const ACK: u32 = CHILD + Mode::Floor.header() as u32;
pub(super) const RESULT: u32 = ACK + 4;
pub(super) const PAGE: u32 = 32768;
pub(super) const A: u32 = HEAP + 1024;
pub(super) const B: u32 = A + PAGE;
pub(super) const ASIDE: u32 = B + PAGE;
pub(super) const GRADES: u32 = ASIDE + PAGE;
pub(super) const OPTIONS: u32 = GRADES + PAGE;
pub(super) const LOG: u32 = OPTIONS + PAGE;
pub(super) const LOG_END: u32 = CHILD;
pub(super) const FLAGS: u32 = 0;
pub(super) const STEPS: u32 = 1;
pub(super) const NEXT: u32 = 2;
pub(super) const CURSOR: u32 = 3;
pub(super) const INPUT_END: u32 = 4;
pub(super) const OUT: u32 = 5;
pub(super) const BLOCK: u32 = 6;
pub(super) const ROUTE: u32 = 7;
pub(super) const SPEAKER: u32 = 8;
pub(super) const INTERRUPT: u32 = 9;
pub(super) const TICKS: u32 = 10;
pub(super) const FOCUS: u32 = 11;
pub(super) const LYING: u32 = 12;
pub(super) const EVENTS: u32 = 13;
pub(super) const TRACE: u32 = 14;
pub(super) const START_TIME: u32 = 15;
pub(super) const ASK: u32 = 16;
pub(super) const MOVES: u32 = 17;
// Pairs of words below contain a checked source offset and an extent.
pub(super) const STATE: u32 = 20;
pub(super) const INACTIVE: u32 = 22;
pub(super) const MENU: u32 = 24;
pub(super) const GRADING: u32 = 26;
pub(super) const PAST: u32 = 28;
pub(super) const CONTACT: u32 = 30;
pub(super) const CHANGES: u32 = 32;
pub(super) const HEADING: u32 = 34;
// Fixed records and a small cooperative copy list.
pub(super) const LABEL: u32 = HEAP + 48;
pub(super) const SENSE: u32 = HEAP + 64;
pub(super) const SHIFTS: u32 = HEAP + 128;
pub(super) const MOVELIM: u32 = (A - SHIFTS) / 3;
const _: () = assert!(LOG + 30000 < LOG_END && END + FENCE as u32 == Mode::Play.stride() as u32);
pub(super) const ZIP: u32 = 18;
pub(super) const COUNT: u32 = 19;
