use super::{Error, Frame, Program};
use hermeneutic_schema::rule::Refusal;

fn request() -> Frame {
    Frame::new(1, &[vec![0, 7, u32::MAX], vec![]], 128).unwrap()
}

fn write(bytes: &mut [u8], offset: usize, word: u32) {
    bytes[4 * offset..4 * offset + 4].copy_from_slice(&word.to_le_bytes());
}

fn reply() -> Vec<u8> {
    let mut output = request().bytes;
    write(&mut output, 1536, 0x8000_0080);
    write(&mut output, 1538, 2);
    write(&mut output, 1539, 0x1234_5678);
    write(&mut output, 1540, u32::MAX);
    write(&mut output, 3072 + 1536, 0x8001_0080);
    write(&mut output, 3072 + 1537, 4);
    output
}

fn changed_input(word: usize, value: u32) -> Result<(), Error> {
    let frame = request();
    let mut input = frame.bytes;
    write(&mut input, word, value);
    Frame::admit(frame.command, input).map(drop)
}

fn changed_output(word: usize, value: u32) -> Result<(), Error> {
    let mut bytes = reply();
    write(&mut bytes, word, value);
    request().verify(&bytes).map(drop)
}

#[test]
fn given_two_pages_when_packed_then_the_device_alone_can_publish_a_receipt() {
    let frame = request();
    assert_eq!(frame.program, Program::Agenda);
    assert_eq!(frame.command, [14, 2, 128]);
    assert_eq!(frame.bytes.len(), 2 * 12_288);
    let row = &frame.bytes[..12_288];
    assert_eq!(row[..64], [0xac; 64]);
    let header = [0x3153_4348, 1, 3, 0, 7, u32::MAX].map(u32::to_le_bytes);
    assert_eq!(&row[64..88], header.as_flattened());
    assert!(row[88..12_224].iter().all(|&byte| byte == 0));
    assert_eq!(row[12_224..], [0xac; 64]);
}

#[test]
fn given_invalid_program_or_size_when_packing_then_never_submit_a_partial_batch() {
    assert_eq!(Frame::new(0, &[vec![]], 64).map(drop), Err(Error::Input));
    assert_eq!(Frame::new(1, &[], 256).map(drop), Err(Error::Input));
    assert_eq!(Frame::new(1, &[vec![]], 63).map(drop), Err(Error::Input));
    assert_eq!(
        Frame::new(1, &[vec![], vec![0; 1518]], 64).map(drop),
        Err(Error::Input)
    );
}

#[test]
fn given_an_untrusted_frame_when_admitted_then_check_each_header_and_padding() {
    assert_eq!(changed_input(16, 1), Err(Error::Input));
    assert_eq!(changed_input(3072 + 17, 0), Err(Error::Input));
    assert_eq!(changed_input(3072 + 18, u32::MAX), Err(Error::Input));
    assert_eq!(changed_input(1535, 1), Err(Error::Input));
    assert_eq!(changed_input(1536, 0x8000_0080), Err(Error::Input));
    assert_eq!(changed_input(3055, 1), Err(Error::Input));
    assert_eq!(changed_input(3072, 0), Err(Error::Input));
    assert_eq!(changed_input(6143, 0), Err(Error::Input));
}

#[test]
fn given_inconsistent_commands_when_admitting_then_bind_the_frame_to_the_job_and_shape() {
    let input = request().bytes;
    let admit = |cmd| Frame::admit(cmd, input.clone()).map(drop);
    assert_eq!(admit([4, 2, 128]), Err(Error::Input));
    assert_eq!(admit([14, 1, 128]), Err(Error::Input));
    assert_eq!(admit([14, 3, 128]), Err(Error::Input));
    assert_eq!(admit([14, 2, 0]), Err(Error::Input));
}

#[test]
fn given_complete_owners_when_reading_then_preserve_order_and_typed_refusals() {
    assert_eq!(
        request().read(&reply()),
        Ok(vec![
            Ok(vec![0x1234_5678, u32::MAX]),
            Err(Refusal::Conflict)
        ])
    );
}

#[test]
fn given_a_full_page_when_reading_then_both_payloads_can_reach_the_guards() {
    let input = vec![17; 1517];
    let frame = Frame::new(1, &[input], 256).unwrap();
    let mut output = frame.bytes.clone();
    write(&mut output, 1536, 0x8000_0100);
    write(&mut output, 1538, 1517);
    output[4 * 1539..4 * 3056].fill(0xff);
    assert_eq!(frame.read(&output), Ok(vec![Ok(vec![u32::MAX; 1517])]));
}

#[test]
fn given_incomplete_or_misrouted_receipts_when_reading_then_discard_all_rows() {
    assert_eq!(request().read(&reply()[..24_575]), Err(Error::Verification));
    assert_eq!(changed_output(1536, 0), Err(Error::Verification));
    assert_eq!(changed_output(1536, 0x8000_0040), Err(Error::Verification));
    assert_eq!(changed_output(4608, 0x8000_0080), Err(Error::Verification));
}

#[test]
fn given_a_changed_input_or_guard_when_reading_then_discard_all_rows() {
    assert_eq!(changed_output(0, 0), Err(Error::Verification));
    assert_eq!(changed_output(20, 1), Err(Error::Verification));
    assert_eq!(changed_output(1535, 1), Err(Error::Verification));
    assert_eq!(changed_output(6143, 0), Err(Error::Verification));
}

#[test]
fn given_bad_lengths_or_padding_when_reading_then_discard_all_rows() {
    assert_eq!(changed_output(1538, 1518), Err(Error::Verification));
    assert_eq!(changed_output(1541, 1), Err(Error::Verification));
    assert_eq!(changed_output(3055, 1), Err(Error::Verification));
}

#[test]
fn given_a_refusal_when_reading_then_require_a_known_code_and_no_data() {
    assert_eq!(changed_output(4609, u32::MAX), Err(Error::Verification));
    assert_eq!(changed_output(4610, 1), Err(Error::Verification));
    assert_eq!(changed_output(4611, 1), Err(Error::Verification));
}

#[test]
fn given_biography_when_admitting_then_bind_the_entire_batch() {
    let frame = Frame::new(2, &[vec![], vec![]], 64).unwrap();
    assert_eq!(frame.program, Program::Biography);
    assert_eq!(changed_input(3072 + 17, 2), Err(Error::Input));
}

#[test]
fn given_listeners_when_admitting_then_bind_the_entire_batch() {
    let frame = Frame::new(3, &[vec![], vec![]], 64).unwrap();
    assert_eq!(frame.program, Program::Listeners);
    assert_eq!(changed_input(3072 + 17, 3), Err(Error::Input));
}

#[test]
fn given_routines_when_admitting_then_bind_the_entire_batch() {
    let frame = Frame::new(4, &[vec![], vec![]], 64).unwrap();
    assert_eq!(frame.program, Program::Routines);
    assert_eq!(changed_input(3072 + 17, 4), Err(Error::Input));
}

#[test]
fn given_recall_when_admitting_then_bind_the_entire_batch() {
    let frame = Frame::new(5, &[vec![], vec![]], 64).unwrap();
    assert_eq!(frame.program, Program::Recall);
    assert_eq!(changed_input(3072 + 17, 5), Err(Error::Input));
}

#[test]
fn given_appraisal_when_admitting_then_bind_the_entire_batch() {
    let frame = Frame::new(6, &[vec![], vec![]], 64).unwrap();
    assert_eq!(frame.program, Program::Appraisal);
    assert_eq!(changed_input(3072 + 17, 6), Err(Error::Input));
}

#[test]
fn given_goals_when_admitting_then_bind_the_entire_batch() {
    let frame = Frame::new(7, &[vec![], vec![]], 64).unwrap();
    assert_eq!(frame.program, Program::Goals);
    assert_eq!(changed_input(3072 + 17, 7), Err(Error::Input));
}

#[test]
fn given_turns_when_admitting_then_bind_the_entire_batch() {
    let frame = Frame::new(10, &[vec![], vec![]], 64).unwrap();
    assert_eq!(frame.program, Program::Turns);
    assert_eq!(changed_input(3072 + 17, 10), Err(Error::Input));
}

#[test]
fn given_pickup_when_admitting_then_bind_the_entire_batch() {
    let frame = Frame::new(8, &[vec![], vec![]], 64).unwrap();
    assert_eq!(frame.program, Program::Pickup);
    assert_eq!(changed_input(3072 + 17, 8), Err(Error::Input));
}

#[test]
fn given_staging_when_admitting_then_bind_the_entire_batch() {
    let frame = Frame::new(15, &[vec![], vec![]], 64).unwrap();
    assert_eq!(frame.program, Program::Staging);
    assert_eq!(changed_input(3072 + 17, 15), Err(Error::Input));
}

#[test]
fn given_loans_when_admitting_then_bind_the_entire_batch() {
    let frame = Frame::new(11, &[vec![], vec![]], 64).unwrap();
    assert_eq!(frame.program, Program::Loans);
    assert_eq!(changed_input(3072 + 17, 11), Err(Error::Input));
}

#[test]
fn given_prices_when_admitting_then_bind_the_entire_batch() {
    let frame = Frame::new(9, &[vec![], vec![]], 64).unwrap();
    assert_eq!(frame.program, Program::Prices);
    assert_eq!(changed_input(3072 + 17, 9), Err(Error::Input));
}

#[test]
fn given_rumors_when_admitting_then_bind_the_entire_batch() {
    let frame = Frame::new(12, &[vec![], vec![]], 64).unwrap();
    assert_eq!(frame.program, Program::Rumors);
    assert_eq!(changed_input(3072 + 17, 12), Err(Error::Input));
}

#[test]
fn given_delegation_when_admitting_then_bind_the_entire_batch() {
    let frame = Frame::new(13, &[vec![], vec![]], 64).unwrap();
    assert_eq!(frame.program, Program::Delegation);
    assert_eq!(changed_input(3072 + 17, 13), Err(Error::Input));
}

#[test]
fn given_stories_when_admitting_then_bind_the_entire_batch() {
    let frame = Frame::new(14, &[vec![], vec![]], 64).unwrap();
    assert_eq!(frame.program, Program::Stories);
    assert_eq!(changed_input(3072 + 17, 14), Err(Error::Input));
}

#[test]
fn given_futures_when_admitting_then_bind_the_entire_batch() {
    let frame = Frame::new(16, &[vec![], vec![]], 64).unwrap();
    assert_eq!(frame.program, Program::Futures);
    assert_eq!(changed_input(3072 + 17, 16), Err(Error::Input));
}

#[test]
fn given_authored_villages_when_admitting_then_require_the_same_tag_on_every_row() {
    let frame = Frame::new(17, &[vec![], vec![]], 64).unwrap();
    assert_eq!(frame.program, Program::Authored);
    assert_eq!(changed_input(3072 + 17, 17), Err(Error::Input));
}

#[test]
fn given_parameters_when_admitting_then_require_the_same_tag_on_every_row() {
    let frame = Frame::new(18, &[vec![], vec![]], 64).unwrap();
    assert_eq!(frame.program, Program::Parameters);
    assert_eq!(changed_input(3072 + 17, 18), Err(Error::Input));
}

#[test]
fn given_local_services_when_admitting_then_require_the_same_tag_on_every_row() {
    let frame = Frame::new(19, &[vec![], vec![]], 64).unwrap();
    assert_eq!(frame.program, Program::Services);
    assert_eq!(changed_input(3072 + 17, 19), Err(Error::Input));
}

#[test]
fn given_shifts_when_admitting_then_require_the_same_tag_on_every_row() {
    let frame = Frame::new(21, &[vec![], vec![]], 64).unwrap();
    assert_eq!(frame.program, Program::Shifts);
    assert_eq!(changed_input(3072 + 17, 21), Err(Error::Input));
}

#[test]
fn given_local_session_when_admitting_then_bind_every_row_to_program_twenty() {
    let frame = Frame::new(20, &[vec![], vec![]], 64).unwrap();
    assert_eq!(frame.program, Program::Session);
    assert_eq!(changed_input(3072 + 17, 20), Err(Error::Input));
}

#[test]
fn given_repair_practice_when_admitting_then_bind_all_rows_to_program_twenty_two() {
    let frame = Frame::new(22, &[vec![], vec![]], 64).unwrap();
    assert_eq!(frame.program, Program::Practice);
    assert_eq!(changed_input(3072 + 17, 22), Err(Error::Input));
}

#[test]
fn given_a_household_day_when_admitting_then_require_the_same_tag_on_every_row() {
    let frame = Frame::new(23, &[vec![], vec![]], 64).unwrap();
    assert_eq!(frame.program, Program::Households);
    assert_eq!(changed_input(3072 + 17, 23), Err(Error::Input));
}

#[test]
fn given_the_repair_counter_when_admitting_then_require_the_same_tag_for_all_rows() {
    let frame = Frame::new(24, &[vec![], vec![]], 64).unwrap();
    assert_eq!(frame.program, Program::Repair);
    assert_eq!(changed_input(3072 + 17, 24), Err(Error::Input));
}

#[test]
fn given_bulletins_when_admitting_then_bind_every_row_to_the_same_program() {
    let frame = Frame::new(25, &[vec![], vec![]], 64).unwrap();
    assert_eq!(frame.program, Program::Bulletins);
    assert_eq!(changed_input(3072 + 17, 25), Err(Error::Input));
}

#[test]
fn given_a_quality_assessment_when_admitting_then_require_the_same_tag_for_all_rows() {
    let frame = Frame::new(26, &[vec![], vec![]], 64).unwrap();
    assert_eq!(frame.program, Program::Quality);
    assert_eq!(changed_input(3072 + 17, 26), Err(Error::Input));
}
