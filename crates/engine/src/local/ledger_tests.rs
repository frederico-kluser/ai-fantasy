use super::*;

#[test]
fn given_private_device_rows_when_sealed_then_frame_the_input_and_output_once() {
    let t = Ledger::active();
    t.append(14, 23, &[17, 18], &[19]).unwrap();
    t.append(4, 14, &[], &[42, 0]).unwrap();
    let expected = [14u32, 23, 2, 1, 17, 18, 19, 4, 14, 0, 2, 42, 0];
    assert_eq!(
        t.complete(),
        expected
            .into_iter()
            .flat_map(u32::to_le_bytes)
            .collect::<Vec<_>>()
    );
}

#[test]
fn given_an_ordinary_gpu_when_dispatching_then_no_history_is_retained() {
    let t = Ledger::default();
    t.append(4, 14, &[1], &[2]).unwrap();
    assert!(t.complete().is_empty());
}

#[test]
fn given_a_large_submission_when_keeping_the_month_then_refuse_unbounded_frames() {
    let t = Ledger::active();
    assert!(t.append(14, 2, &[0; 1518], &[]).is_err());
    assert!(t.complete().is_empty());
}

#[test]
fn given_a_response_with_no_authority_when_recording_then_reject_the_frame() {
    let t = Ledger::active();
    assert!(t.society(Program::Quality, &[], &[]).is_err());
    assert!(t.history(&[], &[]).is_err());
    let call = crate::Call::new(crate::Rule::Timeline, &[1, 2]).unwrap();
    let output = Decision {
        rule: crate::Rule::Production,
        refusal: None,
        values: vec![],
    };
    assert!(t.history(&[call], &[output]).is_err());
    assert!(t.complete().is_empty());
}

#[test]
fn given_both_families_when_recording_then_retain_the_full_words_in_order() {
    let t = Ledger::active();
    let call = crate::Call::new(crate::Rule::Timeline, &[1, 2]).unwrap();
    let output = Decision {
        rule: crate::Rule::Timeline,
        refusal: None,
        values: vec![3, 4],
    };
    t.history(&[call], &[output]).unwrap();
    t.society(Program::Quality, &[vec![8]], &[Ok(vec![9])])
        .unwrap();
    let raw = t.complete();
    let tag = crate::Rule::Timeline as u32;
    let words = [4, tag, 4, 2, tag, 2, 1, 2, 3, 4, 14, 26, 1, 1, 8, 9];
    assert_eq!(
        raw,
        words
            .into_iter()
            .flat_map(u32::to_le_bytes)
            .collect::<Vec<_>>()
    );
}
