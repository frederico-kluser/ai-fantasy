use super::*;
use crate::scene::dialogue::{Hearing, Speech};

fn request() -> [u32; 18] {
    // Fact and author, eleven label words, result band, audience and memory lengths.
    [
        44,
        3,
        Act::Request as u32,
        Tone::Warm as u32,
        2,
        Subject::Person as u32,
        1,
        10_000,
        Volume::Whisper as u32,
        0,
        Object::Money as u32,
        NONE,
        NONE,
        NONE,
        1,
        1,
        0,
        0,
    ]
}

fn render(fields: &[u32]) -> Event<'_> {
    Event {
        kind: EventKind::Render,
        tick: 75,
        fields,
    }
}

#[test]
fn given_a_recorded_greeting_when_rendered_then_the_scene_fields_survive() {
    let session = recorded(2, &script());
    let step = session.step(4).unwrap();
    let event = step.events().find(|e| e.kind == EventKind::Render).unwrap();
    assert_eq!(
        Speech::try_from(event).unwrap(),
        Speech {
            tick: 0,
            fact: 1,
            author: 0,
            targets: None,
            act: Act::Greet,
            tone: Tone::Warm,
            topic: Topic::SmallTalk,
            intensity: 5000,
            volume: Volume::Normal,
            object: None,
        }
    );
}

#[test]
fn given_a_private_request_when_decoded_then_the_mask_and_topic_stay_distinct() {
    assert_eq!(
        Speech::try_from(render(&request())).unwrap(),
        Speech {
            tick: 75,
            fact: 44,
            author: 3,
            targets: Some(2),
            act: Act::Request,
            tone: Tone::Warm,
            topic: Topic::Person(1),
            intensity: 10_000,
            volume: Volume::Whisper,
            object: Some(Object::Money),
        }
    );
}

fn listener() -> Observation {
    let packet = perspective::view(2, 1);
    Perspective::read(2, 1, &packet[1..])
        .unwrap()
        .steps
        .remove(0)
}

#[test]
fn given_a_direct_report_when_heard_then_only_its_perceived_tone_is_delivered() {
    assert_eq!(
        listener().hearing(),
        Ok(Hearing::Direct {
            fact: 2,
            tick: 0,
            tone: Some(Tone::Neutral),
        })
    );
}

#[test]
fn given_a_missing_tone_when_heard_then_no_intention_supplies_it() {
    let mut step = listener();
    step.perceived.as_mut().unwrap().tone = None;
    assert_eq!(
        step.hearing(),
        Ok(Hearing::Direct {
            fact: 2,
            tick: 0,
            tone: None
        })
    );
}

#[test]
fn given_a_fragment_when_heard_then_no_tone_or_memory_is_supplied() {
    let mut step = listener();
    let detail = step.perceived.as_mut().unwrap();
    detail.channel = 1;
    detail.tone = None;
    detail.report = None;
    assert_eq!(step.hearing(), Ok(Hearing::Fragment { fact: 2, tick: 0 }));
}

#[test]
fn given_no_perception_when_read_then_no_speech_is_inferred() {
    let mut step = listener();
    step.perceived = None;
    step.choice = Some(vec![42; 39].into());
    assert_eq!(step.hearing(), Ok(Hearing::Absent));
}

#[test]
fn given_an_unknown_channel_or_a_tone_in_a_fragment_when_read_then_fail_closed() {
    let mut step = listener();
    step.perceived.as_mut().unwrap().channel = 1;
    assert_eq!(step.hearing(), Err(Failure::Format));
    step.perceived.as_mut().unwrap().channel = 4;
    assert_eq!(step.hearing(), Err(Failure::Format));
}

fn corrupt(index: usize, value: u32) -> Check<Speech> {
    let mut fields = request();
    fields[index] = value;
    Speech::try_from(render(&fields))
}

#[test]
fn given_bad_speech_fields_when_decoded_then_reject_the_record() {
    assert_eq!(corrupt(1, 8), Err(Failure::Format));
    assert_eq!(corrupt(2, Act::Move as u32), Err(Failure::Format));
    assert_eq!(corrupt(3, NONE), Err(Failure::Format));
    assert_eq!(corrupt(4, 256), Err(Failure::Format));
    assert_eq!(corrupt(5, 40), Err(Failure::Format));
    assert_eq!(corrupt(6, 8), Err(Failure::Format));
    assert_eq!(corrupt(7, 10_001), Err(Failure::Format));
    assert_eq!(corrupt(8, 3), Err(Failure::Format));
    assert_eq!(corrupt(10, NONE), Err(Failure::Format));
}

#[test]
fn given_an_incomplete_event_when_decoded_then_no_partial_speech_escapes() {
    assert_eq!(
        Speech::try_from(render(&request()[..15])),
        Err(Failure::Format)
    );
    assert_eq!(corrupt(14, 2), Err(Failure::Format));
    assert_eq!(corrupt(17, 1), Err(Failure::Format));
}

#[test]
fn given_a_permitted_signal_when_named_then_the_private_cause_is_absent() {
    assert_eq!(ApparentSignal::from_id(1), Some(ApparentSignal::ShakyVoice));
    assert_eq!(ApparentSignal::ShakyVoice.name(), "shakyVoice");
    assert_eq!(ApparentSignal::from_id(18), None);
}

#[test]
fn given_an_invalid_listener_when_decoded_then_the_event_is_rejected() {
    assert_eq!(corrupt(15, 8), Err(Failure::Format));
    assert_eq!(corrupt(16, 3), Err(Failure::Format));
}

#[test]
fn given_extra_author_history_when_decoded_then_the_speech_is_unchanged() {
    let mut with_history = request().to_vec();
    with_history[17] = 1;
    with_history.extend([24, 0, 1, 4]);
    let speech = Speech::try_from(render(&request())).unwrap();
    assert_eq!(Speech::try_from(render(&with_history)), Ok(speech));
}

#[test]
fn given_a_non_render_event_when_decoded_then_the_kind_is_rejected() {
    let packet = request();
    let mut event = render(&packet);
    event.kind = EventKind::Act;
    assert_eq!(Speech::try_from(event), Err(Failure::Format));
}
