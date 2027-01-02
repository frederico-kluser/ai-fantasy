//! Exercise the game worker's admission with recorded IPC headers only.
use super::{Error, pages, play, rules};
use hermeneutic_schema::{batch::Mode, rule::Rule};

fn history(rule: Rule) -> Vec<u8> {
    let mut bytes = vec![0; Mode::History.inputs() * 4];
    bytes[..4].copy_from_slice(&(rule as u32).to_le_bytes());
    bytes
}

fn page(tag: u32) -> Vec<u8> {
    pages::Frame::new(tag, &[vec![1, 2, 3]], 64).unwrap().bytes
}

#[test]
fn given_all_worker_jobs_when_sizing_then_only_admit_a_single_row_of_the_game_profile() {
    assert_eq!(play::size([4, 1, 64]), Ok(Mode::History.inputs() * 4));
    assert_eq!(play::size([14, 1, 128]), Ok(12288));
    assert_eq!(play::size([14, 1, 256]), Ok(12288));
    assert_eq!(play::size([14, 2, 64]), Err(Error::Input));
    assert_eq!(play::size([14, 0, 64]), Err(Error::Input));
    assert_eq!(play::size([4, 2, 64]), Err(Error::Input));
    assert_eq!(play::size([4, 1, 63]), Err(Error::Input));
    assert_eq!(play::size([14, 1, u32::MAX]), Err(Error::Input));
    let jobs: Vec<u32> = (0..=32)
        .filter(|&job| play::size([job, 1, 64]).is_ok())
        .collect();
    assert_eq!(jobs, [4, 14]);
}

#[test]
fn given_history_when_admitting_then_exclude_unrelated_operations_even_in_the_same_library() {
    let input = history(Rule::Timeline);
    assert_eq!(
        play::history(64, &input).unwrap().1,
        rules::Library::History
    );
    let all = Rule::ALL
        .iter()
        .copied()
        .filter(|&rule| play::history(128, &history(rule)).is_ok())
        .collect::<Vec<_>>();
    assert_eq!(all, [Rule::Timeline, Rule::Production]);
    assert_eq!(
        play::history(64, &history(Rule::Production)).unwrap().1,
        rules::Library::Production
    );
    assert_eq!(play::history(64, &input[1..]).err(), Some(Error::Input));
    let mut oversized = input;
    oversized[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(play::history(64, &oversized).err(), Some(Error::Input));
}

#[test]
fn given_the_complete_society_catalog_when_selecting_then_allow_only_runtime_images() {
    let admitted = (1..=26)
        .filter(|&tag| play::society(64, page(tag)).is_ok())
        .collect::<Vec<_>>();
    assert_eq!(admitted, [1, 2, 5, 20, 21, 22, 23, 24, 25, 26]);
    assert_eq!(play::society(64, page(17)).err(), Some(Error::Input));
    assert_eq!(play::society(64, page(18)).err(), Some(Error::Input));
    assert_eq!(play::society(64, page(19)).err(), Some(Error::Input));
}

#[test]
fn given_a_damaged_or_mixed_page_when_qualifying_then_refuse_before_allocating_metal_memory() {
    let mut data = page(20);
    data[0] ^= 1;
    assert_eq!(play::society(64, data).err(), Some(Error::Input));
    let pair = [page(20), page(17)].concat();
    assert_eq!(play::society(64, pair).err(), Some(Error::Input));
    assert_eq!(play::society(65, page(1)).err(), Some(Error::Input));
    assert_eq!(play::society(128, vec![]).err(), Some(Error::Input));
}
