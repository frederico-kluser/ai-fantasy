//! Transport tests use fixed records. No evolution takes place on the host.
use super::*;

fn person() -> Resident {
    Resident::new(
        7,
        0x1_0000_0002,
        Traits {
            courage: -100,
            ..Traits::default()
        },
    )
}

fn news() -> Perception {
    Perception {
        id: 11,
        recipient: 7,
        source: None,
        subject: 9,
        signal: Signal::Threat,
        importance: 4000,
        fidelity: 7500,
        at: 0x1_0000_0003,
    }
}

#[test]
fn given_an_opening_when_packed_then_keep_clock_traits_and_unknown_source() {
    let p = person();
    let q = p.during(Activity::Wait);
    let r = q.request(news().at, &[news()]).unwrap();
    assert_eq!(r.rule(), Rule::Resident);
    assert_eq!(&r.fields[2..10], &[7, 2, 1, 3, 1, 0, 1, (-100_i32) as u32]);
    assert_eq!(
        &r.fields[29..],
        &[0, 1, 11, 0, 7, 0, 0, 9, 0, 4000, 7500, 3, 1]
    );
}

#[test]
fn given_too_many_perceptions_when_packed_then_reject_before_transport() {
    assert_eq!(
        person().during(Activity::Wait).request(0, &[news(); 9]),
        Err(Error::Shape)
    );
}

#[test]
fn given_an_unopened_person_when_observed_then_no_invented_levels() {
    assert_eq!(person().feeling(Emotion::Fear), None);
    assert_eq!(person().tension(), None);
    assert!(person().memories().is_empty());
}

fn receipt() -> Vec<u32> {
    let mut values = vec![7, 3, 1];
    values.extend([0; 8]);
    values.extend([500, 42, 777, 510]);
    values.extend([0; 40]);
    values.extend([1, 1]);
    values.extend([11, 0, 7, 0, 0, 9, 0, 4000, 7500, 3, 1]);
    values
}

#[test]
fn given_a_foreign_memory_when_decoding_then_refuse_the_entire_reply() {
    let r = person()
        .during(Activity::Wait)
        .request(news().at, &[news()])
        .unwrap();
    let mut values = receipt();
    values[59] = 8;
    assert!(!wire::valid_reply(&r, &values));
}

#[test]
fn given_an_invented_cause_when_decoding_then_reject_it() {
    let r = person()
        .during(Activity::Wait)
        .request(news().at, &[news()])
        .unwrap();
    let mut values = receipt();
    values[62] = 20;
    assert!(!wire::valid_reply(&r, &values));
}

#[test]
fn given_a_recorded_response_when_unpacking_then_keep_the_exact_gpu_projection() {
    let p = person();
    let q = p.during(Activity::Wait);
    let r = q.request(news().at, &[news()]).unwrap();
    let d = Decision {
        rule: Rule::Resident,
        refusal: None,
        values: receipt(),
    };
    assert!(wire::valid_reply(&r, &d.values));
    let result = wire::unpack(&[q], &[d], &[news()]).unwrap();
    let first = &result[0];
    assert_eq!(first.id(), 7);
    assert_eq!(first.at(), news().at);
    assert_eq!(first.tension(), Some(Tension::Tense));
    assert_eq!(first.pressure().unwrap().level, 0);
    assert_eq!(first.feeling(Emotion::Joy).unwrap().level, 777);
    assert_eq!(first.memories(), [news()]);
    assert_eq!(first.traits(), p.traits());
    assert_eq!(first.body(), Body::default());
    let next = first
        .during(Activity::Sleep)
        .request(0x1_0000_0004, &[])
        .unwrap();
    assert_eq!(&next.fields[28..31], &[11, 500, 42]);
    assert_eq!(&next.fields[51..54], &[1, 11, 0]);
}

#[test]
fn given_a_refused_second_row_when_unpacking_then_publish_nothing() {
    let d = Decision {
        rule: Rule::Resident,
        refusal: None,
        values: receipt(),
    };
    let e = Decision {
        rule: Rule::Resident,
        refusal: Some(Refusal::Time),
        values: vec![],
    };
    assert_eq!(
        wire::unpack(&[person().during(Activity::Work); 2], &[d, e], &[news()]),
        Err(ResidentError::Refused(1, Refusal::Time))
    );
}

#[test]
fn given_a_lost_impression_when_decoding_then_reject_the_shortened_window() {
    let r = person()
        .during(Activity::Wait)
        .request(news().at, &[news()])
        .unwrap();
    let mut bad = receipt();
    bad[56] = 0;
    bad.truncate(57);
    assert!(!wire::valid_reply(&r, &bad));
}

#[test]
fn given_a_surprise_beyond_its_last_segment_when_validating_then_prevent_an_invalid_resume() {
    let r = person()
        .during(Activity::Wait)
        .request(news().at, &[news()])
        .unwrap();
    let mut bad = receipt();
    bad[32] = 25_201;
    assert!(!wire::valid_reply(&r, &bad));
}

#[test]
fn given_a_mixed_audience_when_checking_then_only_expect_the_recipient_copy() {
    let other = Perception {
        recipient: 8,
        ..news()
    };
    let r = person()
        .during(Activity::Wait)
        .request(news().at, &[news(), other])
        .unwrap();
    let mut values = receipt();
    values[32] = 25_200;
    values[48] = 201_600;
    values[52] = 2_419_200;
    assert!(wire::valid_reply(&r, &values));
}

// Frozen private frame paired with the journal fixture at second ten.
pub(crate) fn walk_fixture() -> Resident {
    let actor = Resident::new(7, 10, Traits::default());
    let mut words = vec![7, 10, 0, 1800, 0, 1500, 0, 2160, 0, 750, 0];
    words.extend([0; 46]);
    let row = Decision {
        rule: Rule::Resident,
        refusal: None,
        values: words,
    };
    wire::unpack(&[actor.during(Activity::Wait)], &[row], &[])
        .unwrap()
        .pop()
        .unwrap()
}
