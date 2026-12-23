//! Indexed by the stable act and tone IDs of the legacy presets.
// speech, normal and secret durations, obligation, request, accepted topics.
pub const ACTS: [[u32; 6]; 20] = [
    [1, 1, 1, 0, 0, 129], // GREET
    [1, 3, 3, 0, 0, 239], // CHAT
    [1, 2, 2, 1, 0, 255], // ASK
    [1, 3, 6, 0, 0, 255], // TELL
    [1, 2, 2, 0, 0, 67],  // PRAISE
    [1, 2, 2, 0, 0, 75],  // TEASE
    [1, 3, 3, 1, 0, 24],  // ACCUSE
    [1, 2, 2, 1, 1, 1],   // REQUEST
    [1, 2, 2, 1, 1, 1],   // OFFER
    [1, 3, 3, 1, 1, 9],   // APOLOGIZE
    [1, 2, 2, 1, 1, 25],  // THREATEN
    [1, 1, 1, 0, 0, 512], // ACCEPT
    [1, 1, 1, 0, 0, 512], // REFUSE
    [1, 1, 1, 0, 0, 129], // FAREWELL
    [0, 1, 1, 0, 0, 256], // STAY_SILENT
    [0, 1, 1, 0, 0, 256], // MOVE
    [0, 1, 1, 0, 0, 256], // APPROACH
    [0, 1, 1, 0, 0, 256], // WITHDRAW
    [0, 1, 1, 0, 0, 256], // LEAVE
    [0, 1, 1, 0, 0, 256], // TOUCH
];
pub const TONES: [(u32, &[(u32, bool)]); 6] = [
    (500, &[(3, false)]),              // WARM
    (300, &[(4, true)]),               // NEUTRAL
    (1500, &[(5, true), (4, true)]),   // PLAYFUL
    (1500, &[(0, false), (2, false)]), // SEDUCTIVE
    (2500, &[(5, true), (2, false)]),  // IRONIC
    (500, &[(2, false)]),              // AGGRESSIVE
];
pub const REQUESTS: [[u32; 2]; 9] = [
    [1, 7],   // HELP
    [11, 10], // INFORMATION
    [2, 7],   // ITEM
    [2, 10],  // MONEY
    [4, 4],   // COMPANY
    [12, 10], // FAVOR
    [3, 5],   // PROMISE
    [9, 5],   // SECRECY
    [6, 6],   // DATE
];
// perceptiveness,eloquence,memory
