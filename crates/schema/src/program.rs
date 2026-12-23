//! There is no externally addressable function pointer in a scene.
//! The top byte distinguishes an internal dispatch. The next byte
//! is reserved. Then come an eight-bit row mask. The low byte is the count.

use crate::batch::{FENCE, Mode};

/// Start of the child row in a Play record, in words.
pub const SLOT: usize = Mode::Play.stride() - FENCE - Mode::Floor.stride();

/// Fixed set of admissible modules for the current script version.
pub const PROGRAM: [Mode; 13] = [
    Mode::Floor,
    Mode::Response,
    Mode::Insight,
    Mode::Menu,
    Mode::Utility,
    Mode::Verdict,
    Mode::Voice,
    Mode::Impact,
    Mode::Direction,
    Mode::Chronicle,
    Mode::March,
    Mode::Cast,
    Mode::Reunion,
];

/// Control word tag. Only the private driver can construct an inner launch.
pub const INNER: u32 = 1 << 31;

/// Encode a valid physical block count and a nonempty subset of the blocks.
#[must_use]
pub fn encode(rows: u32, mask: u32) -> Option<u32> {
    if rows == 0 || rows > Mode::Play.limit() || mask == 0 || mask >= (1 << rows) {
        return None;
    }
    Some(INNER | (mask << 8) | rows)
}

/// Decode a private sublaunch, dropping unselected or invalid blocks.
#[must_use]
pub fn decode(mode: Mode, token: u32, index: u32) -> Option<u32> {
    let n = token & 255;
    let mask = (token >> 8) & 255;
    if !PROGRAM.contains(&mode)
        || encode(n, mask) != Some(token)
        || index >= n
        || mask & (1 << index) == 0
    {
        return None;
    }
    Some(n)
}

const _: () = {
    let mut i = 0;
    while i < PROGRAM.len() {
        let m = PROGRAM[i];
        assert!(m.cooperative() && m.inputs() <= Mode::Floor.inputs());
        assert!(m.stride() <= Mode::Floor.stride() && m.values() <= Mode::Floor.values());
        assert!(m.limit() >= Mode::Play.limit());
        i += 1;
    }
};

/// Inputs in one atomic transaction. Longer sessions use confirmed cuts.
pub const STEPS: u32 = 64;
/// Opening and publication surround up to twenty phases per input.
pub const ROUNDS: u32 = STEPS * 20 + 2;
/// A control sweep may dispatch at most one distinct kernel per scene.
pub const MAX_CALLS: u32 = ROUNDS * (Mode::Play.limit() + 1);
