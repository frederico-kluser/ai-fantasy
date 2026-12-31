//! Synthetic records exercise transport decoding only. The driver checks the
//! input echo, fences and physical ownership before exposing real frames.
use super::*;
use crate::Mode;
use hermeneutic_schema::batch::FENCE;

fn call(rule: Rule) -> Call {
    Call::new(rule, &[]).unwrap()
}

fn row(rule: Rule, status: u32, values: &[u32]) -> Vec<u8> {
    let mode = Mode::History;
    let mut words = vec![0_u32; mode.stride()];
    words[FENCE] = rule as u32;
    words[mode.status()] = status;
    words[mode.status() + 1] = values.len() as u32;
    words[mode.status() + 2..][..values.len()].copy_from_slice(values);
    words.into_iter().flat_map(u32::to_le_bytes).collect()
}

#[test]
fn given_a_mixed_reply_when_decoded_then_values_and_refusals_follow_request_order() {
    let calls = [call(Rule::Counter), call(Rule::Join), call(Rule::Draw)];
    let mut bytes = row(Rule::Counter, 0, &[17, 35, 99, u32::MAX]);
    bytes.extend(row(Rule::Join, 0, &[1, 7, 9]));
    bytes.extend(row(Rule::Draw, Refusal::Invalid as u32, &[]));

    assert_eq!(
        decisions(&calls, &bytes).unwrap(),
        [
            Decision {
                rule: Rule::Counter,
                refusal: None,
                values: vec![17, 35, 99, u32::MAX]
            },
            Decision {
                rule: Rule::Join,
                refusal: None,
                values: vec![1, 7, 9]
            },
            Decision {
                rule: Rule::Draw,
                refusal: Some(Refusal::Invalid),
                values: vec![]
            },
        ]
    );
}

#[test]
fn given_an_unknown_refusal_in_the_final_row_when_decoding_then_no_partial_reply_is_published() {
    let mut bytes = row(Rule::Join, 0, &[0]);
    bytes.extend(row(Rule::Join, 99, &[]));
    let calls = [call(Rule::Join), call(Rule::Join)];

    assert_eq!(decisions(&calls, &bytes), Err(Error::Reply));
}

#[test]
fn given_a_refusal_with_values_when_decoding_then_the_whole_response_is_invalid() {
    let bytes = row(Rule::Draw, Refusal::Rejected as u32, &[1]);
    assert_eq!(decisions(&[call(Rule::Draw)], &bytes), Err(Error::Reply));
}

#[test]
fn given_a_count_beyond_the_guard_when_decoding_then_the_row_is_refused() {
    let mut bytes = row(Rule::Counter, 0, &[1, 2, 3, 4]);
    let at = 4 * (Mode::History.status() + 1);
    bytes[at..at + 4].fill(0xff);
    assert_eq!(decisions(&[call(Rule::Counter)], &bytes), Err(Error::Reply));
}

#[test]
fn given_a_short_counter_when_decoding_then_even_a_bounded_count_is_refused() {
    let bytes = row(Rule::Counter, 0, &[1, 2, 3]);
    assert_eq!(decisions(&[call(Rule::Counter)], &bytes), Err(Error::Reply));
}

#[test]
fn given_a_different_rule_with_the_same_width_when_decoding_then_the_echo_must_match() {
    let bytes = row(Rule::Reflection, 0, &[1, 2, 3, 4]);
    assert_eq!(decisions(&[call(Rule::Counter)], &bytes), Err(Error::Reply));
}

#[test]
fn given_a_truncated_or_extended_frame_when_decoding_then_the_exact_size_is_required() {
    let mut bytes = row(Rule::Join, 0, &[0]);
    let calls = [call(Rule::Join)];
    assert_eq!(
        decisions(&calls, &bytes[..bytes.len() - 1]),
        Err(Error::Reply)
    );
    bytes.push(0);
    assert_eq!(decisions(&calls, &bytes), Err(Error::Reply));
}

#[test]
fn given_portable_call_layouts_when_decoding_then_each_supported_length_is_preserved() {
    let calls = [
        call(Rule::Reconstruct),
        call(Rule::Reconstruct),
        call(Rule::Reconstruct),
        call(Rule::Reflection),
        call(Rule::Draw),
    ];
    let mut bytes = row(Rule::Reconstruct, 0, &[2]);
    bytes.extend(row(Rule::Reconstruct, 0, &[1, 0]));
    bytes.extend(row(Rule::Reconstruct, 0, &[0; 11]));
    bytes.extend(row(Rule::Reflection, 0, &[0; 4]));
    bytes.extend(row(Rule::Draw, 0, &[7; 11]));

    let rows = decisions(&calls, &bytes).unwrap();
    assert_eq!(rows[0].values, [2]);
    assert_eq!(rows[1].values, [1, 0]);
    assert_eq!(rows[2].values, [0; 11]);
    assert_eq!(rows[3].values, [0; 4]);
    assert_eq!(rows[4].values, [7; 11]);
}

#[test]
fn given_two_metal_calls_when_packed_then_they_use_the_same_fixed_little_endian_rows_as_cuda() {
    let calls = [
        Call::new(Rule::Join, &[0x12345678]).unwrap(),
        call(Rule::Draw),
    ];
    let bytes = crate::runner::history_input(&calls, 64).unwrap();
    let step = 4 * Mode::History.inputs();

    assert_eq!(bytes.len(), 2 * step);
    assert_eq!(&bytes[..12], &[10, 0, 0, 0, 1, 0, 0, 0, 120, 86, 52, 18]);
    assert!(bytes[12..step].iter().all(|&x| x == 0));
    assert_eq!(&bytes[step..step + 8], &[2, 0, 0, 0, 0, 0, 0, 0]);
}

#[test]
fn given_branch_rows_when_decoding_then_six_words_and_a_conflict_are_distinct() {
    let calls = [call(Rule::Branch), call(Rule::Branch), call(Rule::Branch)];
    let mut frame = row(Rule::Branch, 0, &[1, 2, 1, 2, 12, 13]);
    frame.extend(row(Rule::Branch, 0, &[2, u32::MAX, 3, 4, 10, 11]));
    frame.extend(row(Rule::Branch, Refusal::Conflict as u32, &[]));

    let rows = decisions(&calls, &frame).unwrap();
    assert_eq!(rows[0].values, [1, 2, 1, 2, 12, 13]);
    assert_eq!(rows[1].values, [2, u32::MAX, 3, 4, 10, 11]);
    assert_eq!(rows[2].refusal, Some(Refusal::Conflict));
    assert!(rows[2].values.is_empty());
}

#[test]
fn given_a_short_or_long_branch_when_decoding_then_the_whole_batch_is_refused() {
    let calls = [call(Rule::Counter), call(Rule::Branch)];
    let mut frame = row(Rule::Counter, 0, &[0; 4]);
    frame.extend(row(Rule::Branch, 0, &[0; 5]));
    assert_eq!(decisions(&calls, &frame), Err(Error::Reply));
    let mut frame = row(Rule::Counter, 0, &[0; 4]);
    frame.extend(row(Rule::Branch, 0, &[0; 7]));
    assert_eq!(decisions(&calls, &frame), Err(Error::Reply));
}

#[test]
fn given_interleaved_libraries_when_submitting_then_restore_order_after_two_frames() {
    let first = Call::new(Rule::Resident, &[1]).unwrap();
    let last = Call::new(Rule::Resident, &[2]).unwrap();
    let input = [
        first.clone(),
        call(Rule::Join),
        last.clone(),
        call(Rule::Counter),
    ];
    let history = [
        row(Rule::Join, 0, &[0]),
        row(Rule::Counter, 0, &[1, 2, 3, 4]),
    ]
    .concat();
    let people = [
        row(Rule::Resident, Refusal::Time as u32, &[]),
        row(Rule::Resident, Refusal::Range as u32, &[]),
    ]
    .concat();
    let mut replies = [Ok(history), Ok(people)].into_iter();
    let mut submitted = Vec::new();
    let result = split::dispatch(&input, |group| {
        submitted.push(group.to_vec());
        replies.next().unwrap()
    })
    .unwrap();
    assert_eq!(
        submitted,
        [
            vec![call(Rule::Join), call(Rule::Counter)],
            vec![first, last]
        ]
    );
    assert_eq!(result.len(), 4);
    assert_eq!(result[0].refusal, Some(Refusal::Time));
    assert_eq!(result[1].values, [0]);
    assert_eq!(result[2].refusal, Some(Refusal::Range));
    assert_eq!(result[3].values, [1, 2, 3, 4]);
}

#[test]
fn given_one_library_when_submitting_then_keep_the_single_dispatch() {
    let pure = [call(Rule::Resident)];
    let mut count = 0;
    let result = split::dispatch(&pure, |_| {
        count += 1;
        Ok(row(Rule::Resident, Refusal::Invalid as u32, &[]))
    })
    .unwrap();
    assert_eq!(count, 1);
    assert_eq!(result[0].refusal, Some(Refusal::Invalid));
    let shared = [call(Rule::Join), call(Rule::Counter)];
    let result = split::dispatch(&shared, |_| {
        count += 1;
        Ok([
            row(Rule::Join, 0, &[0]),
            row(Rule::Counter, 0, &[1, 2, 3, 4]),
        ]
        .concat())
    })
    .unwrap();
    assert_eq!(count, 2);
    assert_eq!(result.len(), 2);
}

#[test]
fn given_a_failed_first_dispatch_when_submitting_then_stop_immediately() {
    let calls = [call(Rule::Resident), call(Rule::Counter)];
    let mut count = 0;
    let result = split::dispatch(&calls, |_| {
        count += 1;
        Err(Error::Worker)
    });
    assert_eq!(result, Err(Error::Worker));
    assert_eq!(count, 1);
}

#[test]
fn given_a_damaged_second_frame_when_reassembling_then_publish_nothing() {
    let calls = [call(Rule::Join), call(Rule::Resident)];
    let mut replies = [Ok(row(Rule::Join, 0, &[0])), Ok(vec![0; 12])].into_iter();
    let result = split::dispatch(&calls, |_| replies.next().unwrap());
    assert_eq!(result, Err(Error::Reply));
    assert!(replies.next().is_none());
}

#[test]
fn given_a_lost_second_worker_when_reassembling_then_publish_nothing() {
    let calls = [call(Rule::Resident), call(Rule::Join)];
    let mut replies = [Ok(row(Rule::Join, 0, &[0])), Err(Error::Worker)].into_iter();
    let result = split::dispatch(&calls, |_| replies.next().unwrap());
    assert_eq!(result, Err(Error::Worker));
    assert!(replies.next().is_none());
}

// The selected path is empty because the origin and destination coincide.
fn local_trip() -> Call {
    Call::new(Rule::Geography, &[1, 0, 0, 4, 0, 1, 0]).unwrap()
}

fn trip_frame() -> Vec<u8> {
    row(Rule::Geography, 0, &[1, 4, 0, 4, 0])
}

#[test]
fn given_three_libraries_when_submitting_then_group_stably_and_restore_order() {
    let home = local_trip();
    let person = call(Rule::Resident);
    let query = call(Rule::Join);
    let away = Call::new(Rule::Geography, &[1, 0, 1, 4, 0, 2, 0]).unwrap();
    let input = [person.clone(), home.clone(), query.clone(), away.clone()];
    let mut paths = trip_frame();
    paths.extend(row(Rule::Geography, Refusal::Missing as u32, &[]));
    let mut replies = [
        Ok(row(Rule::Join, 0, &[0])),
        Ok(paths),
        Ok(row(Rule::Resident, Refusal::Invalid as u32, &[])),
    ]
    .into_iter();
    let mut sent = Vec::new();
    let result = split::dispatch(&input, |group| {
        sent.push(group.to_vec());
        replies.next().unwrap()
    })
    .unwrap();
    assert_eq!(sent, [vec![query], vec![home, away], vec![person]]);
    assert_eq!(result.len(), 4);
    assert_eq!(result[0].refusal, Some(Refusal::Invalid));
    assert_eq!(result[1].values, [1, 4, 0, 4, 0]);
    assert_eq!(result[2].values, [0]);
    assert_eq!(result[3].refusal, Some(Refusal::Missing));
}

#[test]
fn given_no_history_when_submitting_then_skip_it_and_keep_geography_first() {
    let input = [call(Rule::Resident), local_trip()];
    let mut replies = [
        Ok(trip_frame()),
        Ok(row(Rule::Resident, Refusal::Invalid as u32, &[])),
    ]
    .into_iter();
    let result = split::dispatch(&input, |_| replies.next().unwrap()).unwrap();
    assert_eq!(result[1].rule, Rule::Geography);
    assert!(replies.next().is_none());
}

#[test]
fn given_only_geography_when_submitting_then_use_one_frame() {
    let input = [local_trip(), local_trip()];
    let mut submitted = Vec::new();
    let result = split::dispatch(&input, |rows| {
        submitted.push(rows.to_vec());
        Ok([trip_frame(), trip_frame()].concat())
    })
    .unwrap();
    assert_eq!(submitted, [input.to_vec()]);
    assert_eq!(result.len(), 2);
}

#[test]
fn given_a_failed_geography_frame_when_submitting_then_never_send_residents() {
    let calls = [call(Rule::Resident), call(Rule::Join), local_trip()];
    let mut replies = [Ok(row(Rule::Join, 0, &[0])), Err(Error::Worker)].into_iter();
    let result = split::dispatch(&calls, |_| replies.next().unwrap());
    assert_eq!(result, Err(Error::Worker));
    assert!(replies.next().is_none());
}

#[test]
fn given_a_truncated_third_frame_when_decoding_then_discard_the_whole_batch() {
    let calls = [call(Rule::Resident), call(Rule::Join), local_trip()];
    let mut replies = [
        Ok(row(Rule::Join, 0, &[0])),
        Ok(trip_frame()),
        Ok(vec![0; 12]),
    ]
    .into_iter();
    let result = split::dispatch(&calls, |_| replies.next().unwrap());
    assert_eq!(result, Err(Error::Reply));
    assert!(replies.next().is_none());
}

#[test]
fn given_planning_and_other_rules_when_splitting_then_preserve_the_caller_order() {
    let input = [call(Rule::Planning), call(Rule::Join), call(Rule::Resident)];
    let mut replies = [
        Ok(row(Rule::Join, 0, &[0])),
        Ok(row(Rule::Resident, Refusal::Time as u32, &[])),
        Ok(row(Rule::Planning, Refusal::Range as u32, &[])),
    ]
    .into_iter();
    let results = split::dispatch(&input, |_| replies.next().unwrap()).unwrap();
    assert_eq!(results[0].refusal, Some(Refusal::Range));
    assert_eq!(results[1].values, [0]);
    assert_eq!(results[2].refusal, Some(Refusal::Time));
    assert!(replies.next().is_none());
}

#[test]
fn given_production_and_other_rules_when_splitting_then_preserve_the_caller_order() {
    let input = [
        call(Rule::Production),
        call(Rule::Join),
        call(Rule::Resident),
    ];
    let mut replies = [
        Ok(row(Rule::Join, 0, &[0])),
        Ok(row(Rule::Resident, Refusal::Time as u32, &[])),
        Ok(row(Rule::Production, Refusal::Range as u32, &[])),
    ]
    .into_iter();
    let results = split::dispatch(&input, |_| replies.next().unwrap()).unwrap();
    assert_eq!(results[0].refusal, Some(Refusal::Range));
    assert_eq!(results[1].values, [0]);
    assert_eq!(results[2].refusal, Some(Refusal::Time));
    assert!(replies.next().is_none());
}

#[test]
fn given_all_seven_images_when_splitting_then_restore_the_input_order() {
    let input = [
        call(Rule::Production),
        local_trip(),
        call(Rule::Planning),
        call(Rule::Join),
        call(Rule::Resident),
        call(Rule::Trade),
        call(Rule::Encounter),
    ];
    let mut replies = [
        Ok(row(Rule::Join, 0, &[0])),
        Ok(trip_frame()),
        Ok(row(Rule::Resident, Refusal::Time as u32, &[])),
        Ok(row(Rule::Planning, Refusal::Denied as u32, &[])),
        Ok(row(Rule::Production, Refusal::Missing as u32, &[])),
        Ok(row(Rule::Encounter, Refusal::Duplicate as u32, &[])),
        Ok(row(Rule::Trade, Refusal::Range as u32, &[])),
    ]
    .into_iter();
    let results = split::dispatch(&input, |_| replies.next().unwrap()).unwrap();
    assert_eq!(results[0].refusal, Some(Refusal::Missing));
    assert_eq!(results[1].values, [1, 4, 0, 4, 0]);
    assert_eq!(results[2].refusal, Some(Refusal::Denied));
    assert_eq!(results[3].values, [0]);
    assert_eq!(results[4].refusal, Some(Refusal::Time));
    assert_eq!(results[5].refusal, Some(Refusal::Range));
    assert_eq!(results[6].refusal, Some(Refusal::Duplicate));
    assert!(replies.next().is_none());
}

#[test]
fn given_encounter_and_other_rules_when_splitting_then_preserve_the_caller_order() {
    let input = [
        call(Rule::Encounter),
        call(Rule::Join),
        call(Rule::Resident),
    ];
    let mut replies = [
        Ok(row(Rule::Join, 0, &[0])),
        Ok(row(Rule::Resident, Refusal::Time as u32, &[])),
        Ok(row(Rule::Encounter, Refusal::Range as u32, &[])),
    ]
    .into_iter();
    let results = split::dispatch(&input, |_| replies.next().unwrap()).unwrap();
    assert_eq!(results[0].refusal, Some(Refusal::Range));
    assert_eq!(results[1].values, [0]);
    assert_eq!(results[2].refusal, Some(Refusal::Time));
    assert!(replies.next().is_none());
}

#[test]
fn given_trade_and_other_rules_when_splitting_then_preserve_the_caller_order() {
    let input = [call(Rule::Trade), call(Rule::Join), call(Rule::Resident)];
    let mut replies = [
        Ok(row(Rule::Join, 0, &[0])),
        Ok(row(Rule::Resident, Refusal::Time as u32, &[])),
        Ok(row(Rule::Trade, Refusal::Range as u32, &[])),
    ]
    .into_iter();
    let results = split::dispatch(&input, |_| replies.next().unwrap()).unwrap();
    assert_eq!(results[0].refusal, Some(Refusal::Range));
    assert_eq!(results[1].values, [0]);
    assert_eq!(results[2].refusal, Some(Refusal::Time));
    assert!(replies.next().is_none());
}
