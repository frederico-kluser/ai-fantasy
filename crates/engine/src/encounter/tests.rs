//! Frozen receipts only. The GPU makes every choice.
use super::*;

const INPUT: &[u32] = &[
    0, 130, 0, 100, 0, 91, 42, 3, 7, 8, 3, 17, 42, 0, 3, 0, 1500, 0, 0, 0, 0, 42, 1, 0, 0, 0, 0, 0,
    0, 99, 42, 2, 0, 0, 0, 0, 0, 0, 1, 66, 0, 17, 7, 1, 1, 130, 0,
];
const OUTPUT: &[u32] = &[
    0, 130, 0, 30, 91, 1, 66, 0, 0, 2, 7, 0, 3, 5000, 0, 0, 3, 17, 0, 0, 0, 0, 0, 0, 0, 5, 0, 0, 1,
    0, 10, 17, 3, 3000, 10000, 5, 0, 99, 2, 0, 0, 0, 0, 0, 0, 5, 0,
];

#[test]
fn given_a_whisper_when_read_then_keep_local_and_global_ids_separate() {
    let call = Call::new(Rule::Encounter, INPUT).unwrap();
    assert!(valid_reply(&call, OUTPUT));
    let turn = Encounter::decode(42, OUTPUT).unwrap();
    let Outcome::Spoken { event, speech } = turn.outcome() else {
        panic!("expected speech")
    };
    assert_eq!((event, speech.author, speech.targets), (66, 0, Some(2)));
    assert_eq!(turn.person(0), Some(17));
    assert_eq!(turn.person(1), Some(0));
    assert_eq!(
        turn.witness(0).unwrap().perception.unwrap().source,
        Some(17)
    );
}

#[test]
fn given_a_fragment_when_read_then_never_publish_an_impression() {
    let turn = Encounter::decode(42, OUTPUT).unwrap();
    assert_eq!(
        turn.witness(99),
        Some(Witness {
            hearing: Hearing::Fragment { fact: 91, tick: 30 },
            perception: None,
        })
    );
    assert_eq!(turn.witness(123), None);
}

#[test]
fn given_content_in_a_fragment_when_reviewed_then_reject_the_row() {
    let call = Call::new(Rule::Encounter, INPUT).unwrap();
    for index in 39..45 {
        let mut bad = OUTPUT.to_vec();
        bad[index] = 1;
        assert!(!valid_reply(&call, &bad), "field {index}");
    }
}

#[test]
fn given_a_private_target_when_omitted_then_reject_the_incomplete_occurrence() {
    let call = Call::new(Rule::Encounter, INPUT).unwrap();
    let mut erased = OUTPUT.to_vec();
    erased[28..37].fill(0);
    assert!(!valid_reply(&call, &erased));
}

#[test]
fn given_a_visitor_in_another_place_when_disclosed_then_reject_even_a_fragment() {
    let mut remote = INPUT.to_vec();
    remote[30] = 77;
    let call = Call::new(Rule::Encounter, &remote).unwrap();
    assert!(!valid_reply(&call, OUTPUT));
    let mut absent = OUTPUT.to_vec();
    absent[38..47].fill(0);
    assert!(valid_reply(&call, &absent));
    let turn = Encounter::decode(42, &absent).unwrap();
    assert_eq!(
        turn.witness(99),
        Some(Witness {
            hearing: Hearing::Absent,
            perception: None
        })
    );
    absent[42] = 3;
    assert!(!valid_reply(&call, &absent));
}

#[test]
fn given_a_fragment_when_forged_as_direct_then_reject_the_disclosure() {
    let call = Call::new(Rule::Encounter, INPUT).unwrap();
    let mut forged = OUTPUT.to_vec();
    forged.copy_within(28..37, 38);
    assert!(!valid_reply(&call, &forged));
}

#[test]
fn given_a_receipt_when_identities_change_then_reject_the_turn() {
    let call = Call::new(Rule::Encounter, INPUT).unwrap();
    for index in [2, 3, 4, 6, 7, 8, 9, 12, 16, 17, 27, 31, 32, 37] {
        let mut altered = OUTPUT.to_vec();
        altered[index] ^= 1;
        assert!(!valid_reply(&call, &altered), "field {index}");
    }
    for end in 0..OUTPUT.len() {
        assert!(!valid_reply(&call, &OUTPUT[..end]));
    }
}

#[test]
fn given_an_interrupt_when_received_then_keep_the_original_routine() {
    let call = Call::new(
        Rule::Encounter,
        &[
            0, 130, 0, 100, 0, 91, 42, 3, 7, 8, 1, 17, 42, 0, 3, 0, 1500, 0, 0, 0, 1, 67, 0, 17, 8,
            1, 1, 130, 0,
        ],
    )
    .unwrap();
    let mut receipt = [
        0, 130, 0, 30, 91, 2, 67, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 17, 0, 0, 0, 0, 0, 0, 0, 3, 0,
    ];
    assert!(valid_reply(&call, &receipt));
    let turn = Encounter::decode(42, &receipt).unwrap();
    assert_eq!(turn.outcome(), Outcome::Interrupted { event: 67 });
    assert_eq!(turn.resume(17), Some(Intent::AskForFood { person: 0 }));
    receipt[26] = 1;
    assert!(!valid_reply(&call, &receipt));
}

fn pack(person: &Resident, plan: &MealPlan) -> Result<Call, Error> {
    let meeting = Meeting {
        origin: plan.at(),
        fact: 91,
        place: 42,
        food: 3,
        speech_phase: 7,
        interrupt_phase: 8,
    };
    let tick = Tick {
        clock: crate::clock::Clock {
            now: plan.at(),
            seed: 0,
            cursor: 0,
            events: vec![],
        },
        resolved: vec![],
        active: vec![],
        next: [0; 4],
    };
    meeting.request(
        &tick,
        &[Participant {
            person,
            plan,
            position: 0,
        }],
    )
}

#[test]
fn given_a_plan_from_another_branch_when_contact_is_unknown_then_reject_before_submission() {
    let (person, plan) = crate::planning::tests::ask_fixture();
    assert!(pack(&person, &plan).is_ok());
    let stranger =
        crate::resident::wire::sample(person.id(), person.at(), person.body().hunger, &[]);
    assert_eq!(pack(&stranger, &plan), Err(Error::Shape));
}

#[test]
fn given_a_plan_from_another_branch_when_hunger_changed_then_reject_before_submission() {
    let (person, plan) = crate::planning::tests::ask_fixture();
    let full = crate::resident::wire::sample(
        person.id(),
        person.at(),
        Default::default(),
        person.memories(),
    );
    assert_eq!(pack(&full, &plan), Err(Error::Shape));
}

#[test]
fn given_private_state_when_formatting_then_redact_the_cast_and_their_views() {
    let (person, plan) = crate::planning::tests::ask_fixture();
    let role = Participant {
        person: &person,
        plan: &plan,
        position: 0,
    };
    let turn = Encounter::decode(42, OUTPUT).unwrap();
    let text = format!("{plan:?} {role:?} {turn:?}");
    for secret in ["AskForFood", "Perception", "Resident", "Warm", "Some(17)"] {
        assert!(!text.contains(secret), "{secret}");
    }
}

pub(crate) fn market_fixture() -> Encounter {
    let mut question = OUTPUT.to_vec();
    question[1] = 21600;
    question[9] = 0;
    question[10] = Act::Ask as u32;
    question[14] = Volume::Normal as u32;
    question[15] = u32::MAX;
    question[17] = 7;
    question[27] = 8;
    question[31] = 7;
    Encounter::decode(42, &question).unwrap()
}
