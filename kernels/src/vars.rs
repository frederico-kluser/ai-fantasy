//! Word offsets shared between controller invocations.
//! Only the input, receipt and public output survive closing the script.
use hermeneutic_schema::{
    batch::{FENCE, Mode},
    program::SLOT,
};
pub(crate) const HEADER: u32 = Mode::Play.header() as u32;
pub(crate) const STATUS: u32 = Mode::Play.status() as u32;
pub(crate) const OUTPUT: u32 = STATUS + 2;
pub(crate) const HEAP: u32 = Mode::Play.workspace() as u32;
pub(crate) const CHILD: u32 = SLOT as u32;
pub(crate) const INNER: u32 = CHILD + FENCE as u32;
pub(crate) const END: u32 = CHILD + Mode::Floor.stride() as u32;
pub(crate) const ACK: u32 = CHILD + Mode::Floor.header() as u32;
pub(crate) const RESULT: u32 = ACK + 4;
pub(crate) const PAGE: u32 = 32768;
pub(crate) const A: u32 = HEAP + 1024;
pub(crate) const B: u32 = A + PAGE;
pub(crate) const ASIDE: u32 = B + PAGE;
pub(crate) const GRADES: u32 = ASIDE + PAGE;
pub(crate) const OPTIONS: u32 = GRADES + PAGE;
pub(crate) const LOG: u32 = OPTIONS + PAGE;
pub(crate) const LOG_END: u32 = CHILD;
pub(crate) const FLAGS: u32 = 0;
pub(crate) const STEPS: u32 = 1;
pub(crate) const NEXT: u32 = 2;
pub(crate) const CURSOR: u32 = 3;
pub(crate) const INPUT_END: u32 = 4;
pub(crate) const OUT: u32 = 5;
pub(crate) const BLOCK: u32 = 6;
pub(crate) const ROUTE: u32 = 7;
pub(crate) const SPEAKER: u32 = 8;
pub(crate) const INTERRUPT: u32 = 9;
pub(crate) const TICKS: u32 = 10;
pub(crate) const FOCUS: u32 = 11;
pub(crate) const LYING: u32 = 12;
pub(crate) const EVENTS: u32 = 13;
pub(crate) const TRACE: u32 = 14;
pub(crate) const START_TIME: u32 = 15;
pub(crate) const ASK: u32 = 16;
pub(crate) const MOVES: u32 = 17;
// Pairs of words below contain a checked source offset and an extent.
pub(crate) const STATE: u32 = 20;
pub(crate) const INACTIVE: u32 = 22;
pub(crate) const MENU: u32 = 24;
pub(crate) const GRADING: u32 = 26;
pub(crate) const PAST: u32 = 28;
pub(crate) const CONTACT: u32 = 30;
pub(crate) const CHANGES: u32 = 32;
pub(crate) const HEADING: u32 = 34;
// Fixed records and a small cooperative copy list.
pub(crate) const LABEL: u32 = HEAP + 48;
pub(crate) const SENSE: u32 = HEAP + 64;
pub(crate) const SHIFTS: u32 = HEAP + 128;
pub(crate) const MOVELIM: u32 = (A - SHIFTS) / 3;
const _: () = assert!(LOG + 30000 < LOG_END && END + FENCE as u32 == Mode::Play.stride() as u32);
pub(crate) const ZIP: u32 = 18;
pub(crate) const COUNT: u32 = 19;
