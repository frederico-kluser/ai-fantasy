// Test-only HCQ6 reference vectors, shared with the driver's readback doubles.
const ITEMS: [u32; 65] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 65536, 65537, 65538, 65539, 65540, 65541, 65542, 65543,
    65544, 65545, 65546, 65547, 65548, 65549, 65550, 65551, 65552, 131072, 131073, 131074, 131075,
    131076, 131077, 131078, 131079, 131080, 131081, 131082, 131083, 131084, 131085, 131086, 131087,
    131088, 131089, 131090, 196608, 196609, 196610, 196611, 196612, 196613, 196614, 196615, 196616,
    196617, 196618, 196619, 196620, 196621, 196622, 196623, 196624, 196625,
];

/// Expected readback for one of the reviewed qualification cases.
pub fn reference(width: u32, items: u32, limit: u32, op: u32) -> [u32; 128] {
    let mut frame = [0xd3d3_d3d3; 128];
    frame[..11].copy_from_slice(&[0x3651_4348, 1, op, 1, width, limit, 4, 0, 11, 17, 19]);
    let end = match (items, limit, op) {
        (63, 64, 1) => [16, 0, 63, u32::MAX, 0],
        (63, 64, 2) => [16, 0, 63, u32::MAX, 63],
        (64, 64, 1) => [17, 0, 64, u32::MAX, 0],
        (64, 64, 2) => [17, 0, 64, u32::MAX, 64],
        (65, 64, 1) => [18, 1, 65, 3, 0],
        (65, 65, 1) => [18, 0, 65, u32::MAX, 0],
        (65, 65, 2) => [18, 0, 65, u32::MAX, 65],
        _ => panic!("unreviewed test case"),
    };
    frame[11..16].copy_from_slice(&end);
    frame[24..28].copy_from_slice(&[0, 11, 28, 47]);
    let count = end[4] as usize;
    frame[32..32 + count].copy_from_slice(&ITEMS[..count]);
    frame
}
