//! Recorded private frames. No host-side skill calculation.
use super::*;
use crate::world_map::FoodSupply;

const WRONG: [u32; 18] = [
    7, 1, 42, 4000, 1, 85601, 1, 4, 7, 0, 0, 0, 0, 2000, 0, 0, 0, 0,
];
const TRIED: [u32; 18] = [
    7, 1, 42, 4000, 1, 85640, 1, 4, 7, 0, 0, 3, 85640, 2600, 1, 0, 1, 20,
];
const REVIEW: [u32; 11] = [7, 1, 42, 85620, 0, 0, 1, 0, 2000, 2500, 20];
const FIRST: Action = Action {
    id: 3,
    feedback: 8000,
    offer: Offer {
        activity: Activity::Train,
        window: Window {
            from: 85620,
            until: 85640,
            free_at: 0,
            access: true,
        },
    },
};

fn station() -> Workshop {
    Workshop {
        revision: 0,
        closed_at: 0,
        food: FoodSupply {
            place: 42,
            portions: 20,
        },
        cash: 28800,
        inputs: 48,
    }
}

fn attempt() -> Vec<u32> {
    let mut reply = REVIEW.to_vec();
    reply.extend(TRIED);
    reply.extend([47, 0]);
    reply
}

#[test]
fn given_a_costly_mistake_when_received_then_preserve_theory_without_authorizing_repair() {
    let mut resident = Practice(WRONG);
    let mut shop = station();
    let receipt = resident.accept(&mut shop, FIRST, &attempt()).unwrap();
    assert!(!receipt.correct);
    assert_eq!((receipt.before, receipt.after), (2000, 2600));
    assert_eq!(resident, Practice(TRIED));
    assert_eq!(resident.credential(), None);
    assert_eq!((shop.inputs, shop.revision, shop.closed_at), (47, 1, 85640));
}

#[test]
fn given_a_false_certificate_when_the_attempt_failed_then_preserve_both_books() {
    let mut resident = Practice(WRONG);
    let mut shop = station();
    let mut reply = attempt();
    reply[20] = 3;
    reply[21] = 85640;
    assert_eq!(resident.accept(&mut shop, FIRST, &reply).err(), Some(BAD));
    assert_eq!(resident, Practice(WRONG));
    assert_eq!(shop, station());
}

#[test]
fn given_a_hidden_profile_when_debugging_then_do_not_print_gestures_or_proficiency() {
    let resident = Practice(WRONG);
    let review = resident.read(station(), FIRST.offer, &REVIEW).unwrap();
    assert_eq!(format!("{resident:?}"), "Practice { .. }");
    assert_eq!(format!("{review:?}"), "Review { .. }");
}

const START: [u32; 18] = [7, 1, 42, 4000, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
const CORRECTED: [u32; 18] = [
    7, 1, 42, 4000, 1, 85641, 2, 4, 9, 0, 0, 3, 85640, 2600, 1, 0, 1, 20,
];
const QUALIFIED: [u32; 18] = [
    7, 1, 42, 4000, 1, 85670, 2, 4, 9, 4, 85670, 4, 85670, 3140, 2, 0, 2, 40,
];

fn episode() -> Remembered {
    Remembered {
        episode: 1,
        received: 85601,
        source: Some(90),
        topic: Topic::Work,
        commitment: Some(REPAIR),
        place: Some(42),
        amount: None,
        impact: 0,
        fidelity: 8000,
        recency: 10000,
        relevance: 10000,
        score: 7000,
        reinforcements: 0,
        direct: true,
    }
}

fn action(id: u32, activity: Activity, from: u32, until: u32) -> Action {
    Action {
        id,
        feedback: 8000,
        offer: Offer {
            activity,
            window: Window {
                from,
                until,
                free_at: 0,
                access: true,
            },
        },
    }
}

fn posted() -> Workshop {
    Workshop {
        revision: 1,
        closed_at: 85640,
        inputs: 47,
        ..station()
    }
}

fn correct() -> Vec<u32> {
    let mut reply = vec![7, 1, 42, 85650, 0, 1, 1, 0, 2600, 2950, 20];
    reply.extend(QUALIFIED);
    reply.extend([46, 1]);
    reply
}

fn offline() -> LocalGpu {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    LocalGpu::open("/missing-practice-worker", root).unwrap()
}

#[test]
fn given_a_new_resident_when_enrolling_then_keep_only_the_starting_profile() {
    let request = [0, 7, 1, 42, 4000, 1, 0, 0];
    assert_eq!(Practice::enrolled(request, &START), Ok(Practice(START)));
    assert_eq!(Practice::enrolled(request, &WRONG), Err(BAD));
    assert_eq!(Practice::enrolled(request, &START[..17]), Err(BAD));
}

#[test]
fn given_a_lesson_when_received_then_retain_the_personal_interpretation_only() {
    let mut resident = Practice(START);
    let request = resident.evidence([85601, 1, 7], &episode(), [4, 7]);
    assert_eq!(
        &request[19..],
        &[85601, 1, 7, 1, 85601, 3, 22, 42, 1, 90, 4, 7]
    );
    resident.confirm(&request, &WRONG).unwrap();
    assert_eq!(resident, Practice(WRONG));
    assert_eq!(resident.confirm(&request, &WRONG), Err(BAD));
}

#[test]
fn given_a_forgotten_name_when_packing_then_do_not_reconstruct_it_from_history() {
    let mut resident = Practice(START);
    let projection = Remembered {
        source: None,
        fidelity: 4000,
        ..episode()
    };
    let request = resident.evidence([172001, 1, 7], &projection, [4, 7]);
    assert_eq!(request[28], u32::MAX);
    let mut false_note = WRONG;
    false_note[5] = 172001;
    assert_eq!(resident.confirm(&request, &false_note), Err(BAD));
    assert_eq!(resident, Practice(START));
}

#[test]
fn given_a_correction_when_learning_then_revoke_the_obsolete_certificate() {
    let mut resident = Practice(QUALIFIED);
    let row = Remembered {
        episode: 3,
        received: 85700,
        ..episode()
    };
    let request = resident.evidence([85700, 1, 7], &row, [4, 7]);
    let mut next = QUALIFIED;
    next[5..9].copy_from_slice(&[85700, 3, 4, 7]);
    assert_eq!(resident.confirm(&request, &next), Err(BAD));
    next[9] = 0;
    resident.confirm(&request, &next).unwrap();
    assert_eq!(resident.credential(), None);
    assert_eq!(resident.totals(), (2, 0, 40));
}

#[test]
fn given_an_opportunity_when_requesting_then_keep_the_station_cut_and_access() {
    let resident = Practice(WRONG);
    let words = resident.request(station(), FIRST.offer, None).unwrap();
    assert_eq!(words[0], 2);
    assert_eq!(words[1..19], WRONG);
    assert_eq!(words[19..], [0, 85620, 85640, 0, 1, 0, 0, 42, 48, 0, 0]);
    let attempt = resident
        .request(station(), FIRST.offer, Some(FIRST))
        .unwrap();
    assert_eq!(attempt[0], 3);
    assert_eq!(attempt[1..28], words[1..28]);
    assert_eq!(attempt[28..], [3, 8000]);
}

#[test]
fn given_a_correct_attempt_when_posting_then_bind_the_certificate_to_the_exercise() {
    let mut resident = Practice(CORRECTED);
    let mut shop = posted();
    let exercise = action(4, Activity::Train, 85650, 85670);
    let receipt = resident.accept(&mut shop, exercise, &correct()).unwrap();
    assert_eq!(format!("{receipt:?}"), "Receipt { .. }");
    assert_eq!(
        (receipt.id, receipt.correct, receipt.after),
        (4, true, 3140)
    );
    assert_eq!(resident.credential(), Some((4, 85670)));
    assert_eq!(resident.totals(), (2, 0, 40));
    assert_eq!((shop.inputs, shop.closed_at, shop.revision), (46, 85670, 2));
}

#[test]
fn given_a_complete_repair_when_posting_then_keep_the_training_cause_and_preserve_cash() {
    let mut resident = Practice(QUALIFIED);
    let mut shop = Workshop {
        revision: 2,
        closed_at: 85670,
        inputs: 46,
        ..station()
    };
    let service = action(5, Activity::Repair, 85670, 85970);
    let reply = [
        7, 1, 42, 85670, 1, 2, 2, 0, 3140, 3355, 300, 7, 1, 42, 4000, 1, 85970, 2, 4, 9, 4, 85670,
        5, 85970, 3626, 2, 1, 3, 340, 45, 1,
    ];
    let receipt = resident.accept(&mut shop, service, &reply).unwrap();
    assert_eq!(
        (receipt.before, receipt.after, receipt.end),
        (3140, 3626, 85970)
    );
    assert_eq!(resident.credential(), Some((4, 85670)));
    assert_eq!(resident.totals(), (2, 1, 340));
    assert_eq!(
        shop,
        Workshop {
            revision: 3,
            closed_at: 85970,
            inputs: 45,
            ..station()
        }
    );
    assert_eq!(resident.accept(&mut shop, service, &reply), Err(BAD));
}

fn damaged(index: usize, value: u32) {
    let mut resident = Practice(CORRECTED);
    let mut shop = posted();
    let mut reply = correct();
    reply[index] = value;
    let exercise = action(4, Activity::Train, 85650, 85670);
    assert_eq!(resident.accept(&mut shop, exercise, &reply), Err(BAD));
    assert_eq!(resident, Practice(CORRECTED));
    assert_eq!(shop, posted());
}

#[test]
fn given_a_damage_to_either_ledger_when_posting_then_publish_neither() {
    damaged(0, 8);
    damaged(1, 2);
    damaged(3, 85651);
    damaged(5, 0);
    damaged(6, 2);
    damaged(7, 1);
    damaged(9, 10001);
    damaged(10, 19);
    damaged(16, 85669);
    damaged(20, 5);
    damaged(22, 3);
    damaged(24, 10001);
    damaged(25, 3);
    damaged(26, 1);
    damaged(27, 1);
    damaged(28, 20);
    damaged(29, 47);
    damaged(30, 2);
}

#[test]
fn given_an_impossible_close_when_inspecting_then_refuse_before_narrowing() {
    let shop = Workshop {
        closed_at: u64::MAX,
        ..station()
    };
    assert_eq!(
        Practice(WRONG).inspect(&offline(), shop, FIRST.offer, 1),
        Err(SocietyError::Refused(Refusal::Range))
    );
}

#[test]
fn given_a_transport_failure_when_reading_or_acting_then_preserve_both_books() {
    let mut resident = Practice(WRONG);
    let mut shop = station();
    let gpu = offline();
    let failure = SocietyError::Transport(crate::Error::Shape);
    assert_eq!(resident.inspect(&gpu, shop, FIRST.offer, 1), Err(failure));
    assert_eq!(resident.execute(&gpu, &mut shop, FIRST, 1), Err(failure));
    assert_eq!(resident, Practice(WRONG));
    assert_eq!(shop, station());
}

#[test]
fn given_a_failed_recall_when_studying_then_never_bypass_the_device() {
    let book = crate::biography::recall_sample();
    let memory = Memory::new(&book, 7);
    let lesson = Lesson {
        book: &book,
        memory: &memory,
        episode: 1,
        understood: [4, 9],
    };
    let mut resident = Practice(START);
    assert_eq!(
        resident.study(&offline(), lesson, 1),
        Err(SocietyError::Transport(crate::Error::Shape))
    );
    assert_eq!(resident, Practice(START));
}

#[test]
fn given_a_broken_grant_when_two_commitments_overlap_then_never_double_book() {
    let mut resident = Practice(WRONG);
    let mut shop = station();
    let mut busy = FIRST;
    busy.offer.window.free_at = 85621;
    assert_eq!(resident.accept(&mut shop, busy, &attempt()), Err(BAD));
    assert_eq!(resident, Practice(WRONG));
    assert_eq!(shop, station());
}

#[test]
fn given_a_broken_grant_when_the_tool_is_not_accessible_then_preserve_the_stock() {
    let mut resident = Practice(WRONG);
    let mut shop = station();
    let mut blocked = FIRST;
    blocked.offer.window.access = false;
    assert_eq!(resident.accept(&mut shop, blocked, &attempt()), Err(BAD));
    assert_eq!(resident, Practice(WRONG));
    assert_eq!(shop, station());
}

#[test]
fn given_a_broken_grant_when_the_procedure_is_unknown_then_preserve_the_note() {
    let mut resident = Practice(START);
    let mut shop = station();
    let mut reply = attempt();
    reply[6] = 0;
    reply[8] = 0;
    reply[17..20].fill(0);
    assert_eq!(resident.accept(&mut shop, FIRST, &reply), Err(BAD));
    assert_eq!(resident, Practice(START));
    assert_eq!(shop, station());
}

#[test]
fn given_another_station_when_a_lesson_reply_claims_this_station_then_preserve_the_note() {
    let mut resident = Practice(START);
    let row = Remembered {
        place: Some(43),
        ..episode()
    };
    let request = resident.evidence([85601, 1, 7], &row, [4, 7]);
    assert_eq!(resident.confirm(&request, &WRONG), Err(BAD));
    assert_eq!(resident, Practice(START));
}

#[test]
fn given_an_extended_biography_when_receiving_episode_65_then_keep_the_lesson() {
    let mut resident = Practice(START);
    let row = Remembered {
        episode: 65,
        ..episode()
    };
    let request = resident.evidence([85601, 1, 7], &row, [4, 7]);
    let mut next = WRONG;
    next[6] = 65;
    resident.confirm(&request, &next).unwrap();
    assert_eq!(resident.0[6], 65);
    assert_eq!(resident.credential(), None);
}

#[test]
fn given_an_episode_outside_the_expanded_profile_when_decoding_then_reject_the_note() {
    let mut resident = Practice(START);
    let row = Remembered {
        episode: 69,
        ..episode()
    };
    let request = resident.evidence([85601, 1, 7], &row, [4, 7]);
    let mut next = WRONG;
    next[6] = 69;
    assert_eq!(resident.confirm(&request, &next), Err(BAD));
    assert_eq!(resident, Practice(START));
}

#[test]
fn given_a_delivery_when_theory_changes_then_keep_the_historical_practice_time() {
    let delivered = [
        7, 1, 42, 4000, 1, 85970, 2, 4, 9, 4, 85670, 5, 85970, 3626, 2, 1, 3, 340,
    ];
    let mut resident = Practice(delivered);
    let row = Remembered {
        episode: 3,
        received: 86000,
        ..episode()
    };
    let request = resident.evidence([86000, 1, 7], &row, [4, 7]);
    let mut next = delivered;
    next[5..10].copy_from_slice(&[86000, 3, 4, 7, 0]);
    resident.confirm(&request, &next).unwrap();
    assert_eq!(resident.credential(), None);
    assert_eq!(resident.0[10], 85670);
    assert_eq!(resident.totals(), (2, 1, 340));
}

#[test]
fn given_a_short_window_when_inspection_claims_ready_then_refuse_the_receipt() {
    let mut offer = FIRST.offer;
    offer.window.until -= 1;
    assert_eq!(Practice(WRONG).read(station(), offer, &REVIEW), Err(BAD));
}

#[test]
fn given_an_occupied_station_when_inspection_claims_ready_then_refuse_the_receipt() {
    let mut busy = station();
    busy.closed_at = 85621;
    assert_eq!(Practice(WRONG).read(busy, FIRST.offer, &REVIEW), Err(BAD));
}

#[test]
fn given_empty_stock_when_inspection_claims_ready_then_refuse_the_receipt() {
    let mut empty = station();
    empty.inputs = 0;
    assert_eq!(Practice(WRONG).read(empty, FIRST.offer, &REVIEW), Err(BAD));
}

#[test]
fn given_no_access_when_inspection_claims_ready_then_refuse_the_receipt() {
    let mut offer = FIRST.offer;
    offer.window.access = false;
    assert_eq!(Practice(WRONG).read(station(), offer, &REVIEW), Err(BAD));
}

#[test]
fn given_no_credential_when_inspection_claims_repair_ready_then_refuse_the_receipt() {
    let offer = action(3, Activity::Repair, 85620, 85920).offer;
    let reply = [7, 1, 42, 85620, 1, 0, 1, 0, 2000, 2500, 300];
    assert_eq!(Practice(WRONG).read(station(), offer, &reply), Err(BAD));
}

#[test]
fn given_a_short_window_when_inspection_reports_it_then_preserve_the_refusal() {
    let mut offer = FIRST.offer;
    offer.window.until -= 1;
    let mut reply = REVIEW;
    reply[7] = 6;
    let review = Practice(WRONG).read(station(), offer, &reply).unwrap();
    assert_eq!(review.status, Status::TooShort);
}
