//! Malformed input probes, independent from the typed day API.
use super::*;

fn input(tag: u32) -> Vec<u32> {
    let mut page = vec![tag, 0, 3, 0, 42, 0, 1, 60, 0, 0, 0, 0, 0, 0];
    for id in 0..100 {
        let mut row = [0; 15];
        row[0] = id;
        if tag == 1 {
            row[1] = 1;
            row[5] = 700;
        } else {
            row[13] = 700;
        }
        page.extend(row);
    }
    page
}

pub(super) fn reject(gpu: &LocalGpu, width: u32) {
    let mut over = input(1);
    over[14 + 6] = 5;
    over[14 + 7] = 2;
    over[14 + 14] = 5;
    let mut mixed = input(2);
    mixed[14 + 2] = 1;
    mixed[14 + 3] = 2;
    mixed[14 + 4] = 2;
    mixed[14 + 14] = 1;
    let mut empty = input(2);
    empty[14 + 1] = 1;
    empty[14 + 7] = 2;
    empty[14 + 8] = 1;
    empty[14 + 9] = 1;
    empty[14 + 14] = 6;
    let replies = gpu
        .society(Program::Households, &[over, mixed, empty, vec![1]], width)
        .unwrap();
    assert_eq!(
        replies,
        vec![
            Err(Refusal::Range),
            Err(Refusal::Conflict),
            Err(Refusal::Missing),
            Err(Refusal::Invalid)
        ]
    );
}
