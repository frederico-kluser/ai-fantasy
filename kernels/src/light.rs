//! One five- second scene tick. Inputs have already been range checked.
pub(crate) fn clock(start: u32, tick: u32, flags: u32) -> [u32; 4] {
    let minute = (start + tick / 12) % 1440;
    let phase = match minute {
        0..300 => 0,
        300..720 => 1,
        720..1080 => 2,
        1080..1320 => 3,
        _ => 4,
    };
    let base = [2, 0, 0, 1, 2][phase as usize];
    let lit = if base == 2 && flags & 1 != 0 { 1 } else { base };
    let light = (lit + (flags & 6).count_ones()).min(2);
    let vision = [20, 8, 3][light as usize] >> (flags >> 3);
    [minute, phase, light, vision]
}
