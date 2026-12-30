// Hand-drawn checkpoints, independent of the device implementation.
// The command list is the only executable input to the device.

/// One full readback is required after each command, including each refusal.
pub const STEPS: usize = 64;

/// Fixed [opcode, arg0, arg1, arg2] packets in submission order.
/// Candidate and reader tokens are the serials of their creating events.
pub const COMMANDS: [[u32; 4]; STEPS] = [
    // Hold two claims on revision 1. Read between the two column writes.
    [7, 0, 1, 0], // 1
    [7, 1, 1, 0],
    [9, 3, 0, 0],
    [1, 2, 1, 0], // 4
    [2, 12, 13, 4],
    [9, 3, 0, 0],
    [5, 0, 0, 4],
    // Wrong count, duplicate index and one field above the upper bound.
    [1, 1, 1, 0], // 8
    [2, 12, 13, 8],
    [3, 22, 23, 8],
    [5, 0, 0, 8],
    [1, 2, 0, 0], // 12
    [2, 12, 13, 12],
    [3, 22, 23, 12],
    [5, 0, 0, 12],
    [1, 2, 1, 0], // 16
    [2, 12, 13, 16],
    [3, 22, 65536, 16],
    [5, 0, 0, 16],
    // Kernel fault, missing barrier, then failure immediately before commit.
    [1, 2, 1, 0], // 20
    [2, 12, 13, 20],
    [3, 22, 23, 20],
    [4, 0, 0, 20],
    [5, 0, 0, 20],
    [1, 2, 1, 0], // 25
    [2, 12, 13, 25],
    [3, 22, 23, 25],
    [6, 0, 0, 25],
    [1, 2, 1, 0], // 29
    [2, 12, 13, 29],
    [3, 22, 23, 29],
    [5, 0, 0, 29],
    [6, 1, 0, 29],
    // Publish revision 2 exactly once and retain it through revision 3.
    [1, 2, 1, 0], // 34
    [2, 12, 13, 34],
    [9, 3, 0, 0],
    [3, 22, 23, 34],
    [5, 0, 0, 34],
    [6, 0, 0, 34],
    [6, 0, 0, 34],
    [9, 3, 0, 0],
    [7, 2, 2, 0], // 42
    [1, 2, 0, 1],
    [2, 90, 91, 34], // Late write against a new candidate.
    [2, 14, 15, 43],
    [3, 24, 25, 43],
    [5, 0, 0, 43],
    [6, 0, 0, 43],
    // Read the active revision and all three older claims.
    [9, 3, 0, 0], // 49
    [9, 0, 1, 0],
    [9, 1, 2, 0],
    [9, 2, 42, 0],
    // Both attempts to claim a fourth page must fail.
    [1, 2, 1, 0], // 53
    [8, 0, 1, 0],
    [1, 2, 1, 0],
    [9, 1, 2, 0],
    [8, 0, 1, 0],
    [8, 1, 2, 0],
    // Reuse page zero, reject stale tokens and discard the partial attempt.
    [1, 2, 1, 0], // 59
    [9, 1, 2, 0],
    [2, 90, 91, 43],
    [8, 2, 42, 0],
    [5, 0, 0, 59],
    [9, 3, 0, 0], // 64
];

type Page = [u32; 8];
type Readers = [u32; 6];
type View = [u32; 11];
type Snapshot = ([u32; 8], Readers, [Page; 3], View);

// Pages contain revision, count, A, B and the two index entries.
const Z: Page = [0; 8];
const R1: Page = [1, 2, 10, 11, 20, 21, 0, 1];
const P2: Page = [2, 2, 0, 0, 0, 0, 1, 0];
const A2: Page = [2, 2, 12, 13, 0, 0, 1, 0];
const R2: Page = [2, 2, 12, 13, 22, 23, 1, 0];
const P3: Page = [3, 2, 0, 0, 0, 0, 0, 1];
const A3: Page = [3, 2, 14, 15, 0, 0, 0, 1];
const R3: Page = [3, 2, 14, 15, 24, 25, 0, 1];
const P4: Page = [4, 2, 0, 0, 0, 0, 1, 0];

// Three retained revisions followed by the three event identities.
const FIRST: Readers = [1, 0, 0, 1, 0, 0];
const BOTH: Readers = [1, 1, 0, 1, 2, 0];
const ALL: Readers = [1, 1, 2, 1, 2, 42];
const PAIR: Readers = [0, 1, 2, 0, 2, 42];
const LAST: Readers = [0, 0, 2, 0, 0, 42];
const NONE: Readers = [0; 6];

// Last observation, including the shared column and source slot.
const V0: View = [0; 11];
const V1: View = [1, 2, 10, 11, 20, 21, 0, 1, 71, 72, 0];
const V2: View = [2, 2, 12, 13, 22, 23, 1, 0, 71, 72, 1];
const V3: View = [3, 2, 14, 15, 24, 25, 0, 1, 71, 72, 2];

// The eight control words are status, serial, root, candidate, dirty mask,
// validation, kernel fault and candidate event. Every row is self-contained.
pub(super) const SNAPSHOTS: [Snapshot; STEPS] = [
    ([0, 1, 0, 3, 0, 0, 0, 0], FIRST, [R1, Z, Z], V0),
    ([0, 2, 0, 3, 0, 0, 0, 0], BOTH, [R1, Z, Z], V0),
    ([0, 3, 0, 3, 0, 0, 0, 0], BOTH, [R1, Z, Z], V1),
    ([0, 4, 0, 1, 0, 0, 0, 4], BOTH, [R1, P2, Z], V1),
    ([0, 5, 0, 1, 1, 0, 0, 4], BOTH, [R1, A2, Z], V1),
    ([0, 6, 0, 1, 1, 0, 0, 4], BOTH, [R1, A2, Z], V1),
    ([3, 7, 0, 3, 0, 0, 0, 0], BOTH, [R1, Z, Z], V1),
    (
        [0, 8, 0, 1, 0, 0, 0, 8],
        BOTH,
        [R1, [2, 1, 0, 0, 0, 0, 1, 0], Z],
        V1,
    ),
    (
        [0, 9, 0, 1, 1, 0, 0, 8],
        BOTH,
        [R1, [2, 1, 12, 13, 0, 0, 1, 0], Z],
        V1,
    ),
    (
        [0, 10, 0, 1, 3, 0, 0, 8],
        BOTH,
        [R1, [2, 1, 12, 13, 22, 23, 1, 0], Z],
        V1,
    ),
    ([4, 11, 0, 3, 0, 0, 0, 0], BOTH, [R1, Z, Z], V1),
    (
        [0, 12, 0, 1, 0, 0, 0, 12],
        BOTH,
        [R1, [2, 2, 0, 0, 0, 0, 0, 0], Z],
        V1,
    ),
    (
        [0, 13, 0, 1, 1, 0, 0, 12],
        BOTH,
        [R1, [2, 2, 12, 13, 0, 0, 0, 0], Z],
        V1,
    ),
    (
        [0, 14, 0, 1, 3, 0, 0, 12],
        BOTH,
        [R1, [2, 2, 12, 13, 22, 23, 0, 0], Z],
        V1,
    ),
    ([6, 15, 0, 3, 0, 0, 0, 0], BOTH, [R1, Z, Z], V1),
    ([0, 16, 0, 1, 0, 0, 0, 16], BOTH, [R1, P2, Z], V1),
    ([0, 17, 0, 1, 1, 0, 0, 16], BOTH, [R1, A2, Z], V1),
    (
        [0, 18, 0, 1, 3, 0, 0, 16],
        BOTH,
        [R1, [2, 2, 12, 13, 22, 65536, 1, 0], Z],
        V1,
    ),
    ([5, 19, 0, 3, 0, 0, 0, 0], BOTH, [R1, Z, Z], V1),
    ([0, 20, 0, 1, 0, 0, 0, 20], BOTH, [R1, P2, Z], V1),
    ([0, 21, 0, 1, 1, 0, 0, 20], BOTH, [R1, A2, Z], V1),
    ([0, 22, 0, 1, 3, 0, 0, 20], BOTH, [R1, R2, Z], V1),
    ([0, 23, 0, 1, 3, 0, 1, 20], BOTH, [R1, R2, Z], V1),
    ([7, 24, 0, 3, 0, 0, 0, 0], BOTH, [R1, Z, Z], V1),
    ([0, 25, 0, 1, 0, 0, 0, 25], BOTH, [R1, P2, Z], V1),
    ([0, 26, 0, 1, 1, 0, 0, 25], BOTH, [R1, A2, Z], V1),
    ([0, 27, 0, 1, 3, 0, 0, 25], BOTH, [R1, R2, Z], V1),
    ([8, 28, 0, 3, 0, 0, 0, 0], BOTH, [R1, Z, Z], V1),
    ([0, 29, 0, 1, 0, 0, 0, 29], BOTH, [R1, P2, Z], V1),
    ([0, 30, 0, 1, 1, 0, 0, 29], BOTH, [R1, A2, Z], V1),
    ([0, 31, 0, 1, 3, 0, 0, 29], BOTH, [R1, R2, Z], V1),
    ([0, 32, 0, 1, 3, 1, 0, 29], BOTH, [R1, R2, Z], V1),
    ([9, 33, 0, 3, 0, 0, 0, 0], BOTH, [R1, Z, Z], V1),
    ([0, 34, 0, 1, 0, 0, 0, 34], BOTH, [R1, P2, Z], V1),
    ([0, 35, 0, 1, 1, 0, 0, 34], BOTH, [R1, A2, Z], V1),
    ([0, 36, 0, 1, 1, 0, 0, 34], BOTH, [R1, A2, Z], V1),
    ([0, 37, 0, 1, 3, 0, 0, 34], BOTH, [R1, R2, Z], V1),
    ([0, 38, 0, 1, 3, 1, 0, 34], BOTH, [R1, R2, Z], V1),
    ([0, 39, 1, 3, 0, 0, 0, 0], BOTH, [R1, R2, Z], V1),
    ([1, 40, 1, 3, 0, 0, 0, 0], BOTH, [R1, R2, Z], V1),
    ([0, 41, 1, 3, 0, 0, 0, 0], BOTH, [R1, R2, Z], V2),
    ([0, 42, 1, 3, 0, 0, 0, 0], ALL, [R1, R2, Z], V2),
    ([0, 43, 1, 2, 0, 0, 0, 43], ALL, [R1, R2, P3], V2),
    ([10, 44, 1, 2, 0, 0, 0, 43], ALL, [R1, R2, P3], V2),
    ([0, 45, 1, 2, 1, 0, 0, 43], ALL, [R1, R2, A3], V2),
    ([0, 46, 1, 2, 3, 0, 0, 43], ALL, [R1, R2, R3], V2),
    ([0, 47, 1, 2, 3, 1, 0, 43], ALL, [R1, R2, R3], V2),
    ([0, 48, 2, 3, 0, 0, 0, 0], ALL, [R1, R2, R3], V2),
    ([0, 49, 2, 3, 0, 0, 0, 0], ALL, [R1, R2, R3], V3),
    ([0, 50, 2, 3, 0, 0, 0, 0], ALL, [R1, R2, R3], V1),
    ([0, 51, 2, 3, 0, 0, 0, 0], ALL, [R1, R2, R3], V1),
    ([0, 52, 2, 3, 0, 0, 0, 0], ALL, [R1, R2, R3], V2),
    ([2, 53, 2, 3, 0, 0, 0, 0], ALL, [R1, R2, R3], V2),
    ([0, 54, 2, 3, 0, 0, 0, 0], PAIR, [R1, R2, R3], V2),
    ([2, 55, 2, 3, 0, 0, 0, 0], PAIR, [R1, R2, R3], V2),
    ([0, 56, 2, 3, 0, 0, 0, 0], PAIR, [R1, R2, R3], V1),
    ([10, 57, 2, 3, 0, 0, 0, 0], PAIR, [R1, R2, R3], V1),
    ([0, 58, 2, 3, 0, 0, 0, 0], LAST, [R1, R2, R3], V1),
    ([0, 59, 2, 0, 0, 0, 0, 59], LAST, [P4, R2, R3], V1),
    ([10, 60, 2, 0, 0, 0, 0, 59], LAST, [P4, R2, R3], V1),
    ([10, 61, 2, 0, 0, 0, 0, 59], LAST, [P4, R2, R3], V1),
    ([0, 62, 2, 0, 0, 0, 0, 59], NONE, [P4, R2, R3], V1),
    ([3, 63, 2, 3, 0, 0, 0, 0], NONE, [Z, R2, R3], V1),
    ([0, 64, 2, 3, 0, 0, 0, 0], NONE, [Z, R2, R3], V3),
];

/// Positive frames only for offline tests of the two transports.
#[cfg(test)]
pub fn reference(block: u32) -> [[u32; 64]; STEPS] {
    std::array::from_fn(|i| {
        let [op, a, b, c] = COMMANDS[i];
        let (meta, readers, pages, view) = SNAPSHOTS[i];
        let mut row = [0xd3d3_d3d3; 64];
        row[..8].copy_from_slice(&[0x52504348, 1, op, 1, block, a, b, c]);
        row[8..16].copy_from_slice(&meta);
        row[16..18].copy_from_slice(&[71, 72]);
        row[18..24].copy_from_slice(&readers);
        row[24..48].copy_from_slice(pages.as_flattened());
        row[48..59].copy_from_slice(&view);
        row
    })
}
