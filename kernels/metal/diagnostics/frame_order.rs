//! Expected word offsets from the fixed publication and capacity scripts.
//! Ranges are literal access lists. No device operation runs on the host.
pub const W: u32 = 256;

fn observe(v: &mut Vec<u32>, page: u32) {
    for i in 0..8 {
        v.extend([page + i, W + 48 + i]);
    }
    v.extend([16, W + 56, 17, W + 57, W + 58]);
}

fn begin(v: &mut Vec<u32>, offsets: &[u32], page: u32) {
    v.extend(offsets);
    v.extend(W + page..W + page + 8);
    v.extend(W + 11..=W + 15);
    v.extend([W + 11, 9, W + 15]);
}

fn selection(event: usize, v: &mut Vec<u32>) {
    match event {
        1 => v.extend([21, 24, W + 18, 9, W + 21]),
        2 => v.extend([22, 24, W + 19, 9, W + 22]),
        3 | 6 | 36 => observe(v, 24),
        4 | 8 | 12 | 16 | 20 | 25 | 29 | 34 => begin(v, &[24, 32], 32),
        40 => (),
        41 => observe(v, 32),
        42 => v.extend([23, 32, W + 20, 9, W + 23]),
        43 => begin(v, &[32, 24, 18, 40], 40),
        _ => readers(event, v),
    }
}

fn readers(event: usize, v: &mut Vec<u32>) {
    match event {
        49 | 64 => observe(v, 40),
        50 => {
            v.extend([21, 18, 24]);
            observe(v, 24);
        }
        51 | 56 => {
            v.extend([22, 19, 24]);
            observe(v, 24);
        }
        52 => {
            v.extend([23, 20, 24, 32]);
            observe(v, 32);
        }
        _ => release(event, v),
    }
}

fn release(event: usize, v: &mut Vec<u32>) {
    match event {
        59 => begin(v, &[40, 24, 18, 19, 20], 24),
        53 => v.extend([40, 24, 18, 32, 18, 19, 20]),
        54 => v.extend([21, W + 18, W + 21]),
        55 => v.extend([40, 24, 18, 19, 32, 18, 19, 20]),
        57 => v.push(21),
        58 => v.extend([22, W + 19, W + 22]),
        60 => v.push(22),
        62 => v.extend([23, W + 20, W + 23]),
        _ => unreachable!(),
    }
}

fn reject(v: &mut Vec<u32>, reads: &[u32], page: u32) {
    v.extend(reads);
    v.extend(W + page..W + page + 8);
    v.extend(W + 11..=W + 15);
}

fn updates(event: usize, v: &mut Vec<u32>) {
    match event {
        5 | 9 | 13 | 17 | 21 | 26 | 30 | 35 => v.extend([15, 13, W + 34, W + 35, 12, W + 12]),
        10 | 14 | 18 | 22 | 27 | 31 | 37 => v.extend([15, 13, W + 36, W + 37, 12, W + 12]),
        23 => v.extend([15, 13, W + 14]),
        44 | 61 => v.push(15),
        45 => v.extend([15, 13, W + 42, W + 43, 12, W + 12]),
        46 => v.extend([15, 13, W + 44, W + 45, 12, W + 12]),
        _ => checks(event, v),
    }
}

const ALL: &[u32] = &[15, 13, 12, 33, 34, 35, 36, 37, 38, 39, 14];
const THIRD: &[u32] = &[15, 13, 12, 41, 42, 43, 44, 45, 46, 47, 14];
fn checks(event: usize, v: &mut Vec<u32>) {
    match event {
        7 => reject(v, &ALL[..3], 32),
        11 => reject(v, &ALL[..4], 32),
        15 => reject(v, &ALL[..10], 32),
        19 => reject(v, &ALL[..8], 32),
        24 | 33 => reject(v, ALL, 32),
        28 => reject(v, &ALL[..2], 32),
        63 => reject(v, &ALL[..3], 24),
        _ => publication_checks(event, v),
    }
}

fn publication_checks(event: usize, v: &mut Vec<u32>) {
    match event {
        32 | 38 | 47 => {
            v.extend(if event == 47 { THIRD } else { ALL });
            v.push(W + 13);
        }
        39 | 48 => {
            v.extend(if event == 48 { THIRD } else { ALL });
            v.extend(W + 11..=W + 15);
            v.push(W + 10);
        }
        _ => selection(event, v),
    }
}

pub fn publication(event: usize) -> Vec<u32> {
    let mut v = vec![0, 1, 3, 4, 9, 2, 5, 6, 7, 10, 11, W + 9];
    v.push(match event {
        1..=39 => 24,
        40..=48 => 32,
        _ => 40,
    });
    match event {
        5..=7 | 9..=11 | 13..=15 | 17..=19 | 21..=24 | 26..=28 | 30..=33 | 35..=39 => {
            v.extend([32, 15, 18, 19, 20])
        }
        44..=48 => v.extend([40, 15, 18, 19, 20]),
        60..=63 => v.extend([24, 15, 18, 19, 20]),
        _ => v.push(15),
    }
    updates(event, &mut v);
    v.push(W + 8);
    v
}

pub fn queue(op: u32, items: u32) -> Vec<u32> {
    let mut v = vec![
        0, 1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 2, 12, 13, 14, 15, 24, 25, 26, 27,
    ];
    if op == 1 {
        v.extend([280, 281, 282, 283, 269, 270, 271, 268]);
    } else {
        v.extend(16..24);
        v.extend(28..128);
        v.extend(W + 32..W + 32 + items);
        v.push(W + 15);
    }
    v
}
