//! Hand-specified milestones, plus corruption across the entire transcript.
use super::{vectors::reference, *};

#[test]
fn given_the_initial_upload_when_preparing_then_only_the_first_page_is_visible() {
    let start = initial(128);
    assert_eq!(&start[..8], &[0x52504348, 1, 0, 1, 128, 0, 0, 0]);
    assert_eq!(&start[8..16], &[0, 0, 0, 3, 0, 0, 0, 0]);
    assert_eq!(&start[16..24], &[71, 72, 0, 0, 0, 0, 0, 0]);
    assert_eq!(&start[24..32], &[1, 2, 10, 11, 20, 21, 0, 1]);
    assert_eq!(&start[32..59], &[0; 27]);
    assert_eq!(&start[59..], &[0xd3d3_d3d3; 5]);
}

#[test]
fn given_only_the_first_write_when_reading_then_the_active_page_and_index_are_unchanged() {
    let frames = reference(64);
    assert_eq!(COMMANDS[5], [9, 3, 0, 0]);
    assert_eq!(&frames[5][32..40], &[2, 2, 12, 13, 0, 0, 1, 0]);
    assert_eq!(&frames[5][48..59], &[1, 2, 10, 11, 20, 21, 0, 1, 71, 72, 0]);
    assert_eq!(&frames[6][32..40], &[0; 8]);
    assert_eq!([6, 10, 14, 18].map(|i| frames[i][8]), [3, 4, 6, 5]);
    assert_eq!(verify(64, &frames), Ok(()));
}

#[test]
fn given_failed_barriers_when_inspecting_then_only_a_validated_commit_moves_the_root() {
    let frames = reference(128);
    assert_eq!([23, 27, 32, 39].map(|i| frames[i][8]), [7, 8, 9, 1]);
    assert_eq!(&frames[31][10..16], &[0, 1, 3, 1, 0, 29]);
    assert_eq!(&frames[32][16..32], &frames[31][16..32]);
    assert_eq!(&frames[32][32..40], &[0; 8]);
    assert_eq!(&frames[37][10..16], &[0, 1, 3, 1, 0, 34]);
    assert_eq!(&frames[38][10..16], &[1, 3, 0, 0, 0, 0]);
    assert_eq!(&frames[39][10..], &frames[38][10..]);
    assert_eq!(verify(128, &frames), Ok(()));
}

#[test]
fn given_old_readers_when_all_three_pages_are_occupied_then_only_the_last_return_allows_reuse() {
    let frames = reference(256);
    assert_eq!(&frames[47][18..24], &[1, 1, 2, 1, 2, 42]);
    assert_eq!(&frames[48][48..56], &[3, 2, 14, 15, 24, 25, 0, 1]);
    assert_eq!(&frames[49][48..56], &[1, 2, 10, 11, 20, 21, 0, 1]);
    assert_eq!(&frames[51][48..56], &[2, 2, 12, 13, 22, 23, 1, 0]);
    assert_eq!(
        [52, 54, 56, 58, 59, 60].map(|i| frames[i][8]),
        [2, 2, 10, 0, 10, 10]
    );
    assert_eq!(&frames[55][48..56], &frames[49][48..56]);
    assert_eq!(&frames[58][24..32], &[4, 2, 0, 0, 0, 0, 1, 0]);
    assert_eq!(&frames[60][24..32], &frames[58][24..32]);
    assert_eq!(&frames[63][18..24], &[0; 6]);
    assert_eq!(verify(256, &frames), Ok(()));
}

#[test]
fn given_truncation_extra_results_or_unreviewed_width_when_checking_then_the_batch_is_invalid() {
    let frames = reference(64);
    let mut long = frames.to_vec();
    long.push(frames[0]);
    assert_eq!(verify(63, &frames), Err(Difference::Block));
    assert_eq!(verify(64, &frames[..STEPS - 1]), Err(Difference::Count));
    assert_eq!(verify(64, &long), Err(Difference::Count));
    assert_eq!(verify_step(64, STEPS, &frames[0]), Err(Difference::Count));
    assert_eq!(
        verify(128, &frames),
        Err(Difference::Word { step: 0, word: 4 })
    );
    assert!(report(&long).is_none());
}

fn check_words(step: usize, mut frame: [u32; 64]) {
    for word in 0..64 {
        frame[word] ^= 1;
        assert_eq!(
            verify_step(128, step, &frame),
            Err(Difference::Word { step, word })
        );
        frame[word] ^= 1;
    }
}

#[test]
fn given_one_mutation_at_any_step_when_checking_then_the_exact_bad_word_is_identified() {
    reference(128)
        .into_iter()
        .enumerate()
        .for_each(|(step, frame)| check_words(step, frame));
}

#[test]
fn given_a_bad_root_in_a_refused_step_when_verifying_then_the_refusal_cannot_hide_the_change() {
    let mut frames = reference(256);
    frames[32][10] = u32::MAX;
    assert_eq!(
        verify(256, &frames),
        Err(Difference::Word { step: 32, word: 10 })
    );
    assert!(report(&frames).unwrap().contains("invalid"));
}

#[test]
fn given_the_complete_report_when_reviewing_then_before_and_after_include_the_shared_column() {
    let text = report(&reference(64)).unwrap();
    assert_eq!(text.lines().count(), 64);
    let commit = text.lines().nth(38).unwrap();
    assert!(commit.contains("event=39 command=[6, 0, 0, 34] status=0"));
    assert!(commit.contains(
        "before root=0 revision=1 count=2 data=[10, 11, 20, 21] index=[0, 1] shared=[71, 72]"
    ));
    assert!(commit.contains(
        "after root=1 revision=2 count=2 data=[12, 13, 22, 23] index=[1, 0] shared=[71, 72]"
    ));
    assert!(
        text.lines()
            .nth(47)
            .unwrap()
            .contains("reader_events=[1, 2, 42]")
    );
}

#[test]
fn given_maximal_raw_words_when_reporting_then_the_output_stays_inside_the_priced_reservation() {
    let mut frame = [u32::MAX; 64];
    frame[10] = 2;
    let text = report(&[frame; STEPS]).unwrap();
    assert_eq!(text.lines().nth(1).unwrap().len(), 767);
    assert!(text.capacity() <= 768 * STEPS);
}
