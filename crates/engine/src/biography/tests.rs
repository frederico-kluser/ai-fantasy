//! Static transport fixtures. No device call is needed to check these frames.
use super::*;
use crate::journal::tests::{fixture, with_records};

fn offline() -> LocalGpu {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    LocalGpu::open("/no-such-worker", root).unwrap()
}

fn hire() -> Fact {
    Fact {
        event: 8,
        kind: Kind::Hire,
        place: 42,
        until: 11,
        actor: 4,
        target: Some(8),
        organization: Some(55),
        amount: Some(240),
        cause: None,
    }
}

fn sample() -> Book {
    let mut records = fixture().records().to_vec();
    let record = &mut records[0];
    record.command.events[0].due = 10;
    record.tick.resolved[0].granted = true;
    record.tick.resolved[0].event.due = 10;
    let origin = Clock {
        now: 2,
        seed: record.tick.clock.seed,
        cursor: u32::MAX.into(),
        events: vec![],
    };
    let journal = with_records(origin, records);
    let viewed = Notice {
        event: 8,
        reader: 9,
        fields: Notice::ACTOR,
        direct: true,
        fidelity: 10000,
    };
    let mut data = Data::default();
    data.append(&journal, 1, vec![hire()], vec![viewed])
        .unwrap();
    Book {
        branch: 1,
        journal,
        root: Arc::new(data),
    }
}

fn query() -> Query {
    Query {
        filter: Filter::Role(Role::Actor, 4),
        from: 8,
        until: 11,
        as_of: 10,
        limit: 1,
    }
}

const FACT: [u32; 14] = [8, 1, 1, 10, 5, 2, 42, 11, 4, 8, 55, 240, NONE, 0];
const VISIBLE: [u32; 15] = [
    0, NONE, NONE, NONE, 10, NONE, 2, 42, 11, 4, NONE, NONE, NONE, NONE, NONE,
];

#[test]
fn given_a_hiring_when_packing_a_page_then_bind_one_fact_and_one_receipt() {
    let gpu = offline();
    let book = sample();
    let session = book.reader(&gpu, 9, 64).unwrap();
    let words = session.request(query(), 0);
    assert_eq!(
        words[..15],
        [1, 1, 10, 1, 9, 8, 11, 10, 2, 4, 0, 0, 1, 1, 1]
    );
    assert_eq!(words[15..29], FACT);
    assert_eq!(words[29..], [8, 1, 10, 9, Notice::ACTOR, 1, 10000]);
    assert_eq!(book.journal().latest().clock.now, 10);
}

#[test]
fn given_an_admin_reply_when_decoded_then_retain_private_provenance() {
    let gpu = offline();
    let book = sample();
    let session = book.diagnostics(&gpu, 64);
    let mut output = vec![0];
    output.extend(FACT);
    let reply = session.decode(&output, query(), 0).unwrap();
    assert_eq!(reply.rows[0].origin.unwrap().event, 8);
    assert_eq!(reply.rows[0].amount, Some(240));
    assert!(reply.next.is_none());
}

#[test]
fn given_a_private_id_when_reading_as_a_resident_then_reject_the_whole_page() {
    let gpu = offline();
    let book = sample();
    let session = book.reader(&gpu, 9, 64).unwrap();
    let reply = session.decode(&VISIBLE, query(), 0).unwrap();
    assert_eq!(reply.rows[0].origin, None);
    assert_eq!(reply.rows[0].actor, Some(4));
    assert_eq!(reply.rows[0].amount, None);
    let mut corrupt = VISIBLE;
    corrupt[1] = 8;
    assert!(matches!(
        session.decode(&corrupt, query(), 0),
        Err(Error::Device(SocietyError::Reply))
    ));
}

#[test]
fn given_an_invalid_next_flag_when_reading_a_page_then_reject_inconsistent_lengths() {
    let gpu = offline();
    let book = sample();
    let session = book.reader(&gpu, 9, 64).unwrap();
    assert!(session.decode(&[1], query(), 0).is_err());
    assert!(session.decode(&[2], query(), 0).is_err());
    assert!(session.decode(&VISIBLE[..14], query(), 0).is_err());
}

#[test]
fn given_a_cursor_when_changing_reader_query_or_root_then_reject_before_dispatch() {
    let gpu = offline();
    let book = sample();
    let reader = book.reader(&gpu, 9, 64).unwrap();
    let mut bytes = VISIBLE;
    bytes[0] = 1;
    let reply = reader.decode(&bytes, query(), 0).unwrap();
    let cursor = reply.next.as_ref();
    let other = Query {
        filter: Filter::Pair(4, 8),
        ..query()
    };
    let copy = sample();
    let separate = copy.reader(&gpu, 9, 64).unwrap();
    assert_eq!(reader.offset(query(), None), Ok(0));
    assert_eq!(reader.offset(query(), cursor), Ok(1));
    assert_eq!(separate.offset(query(), cursor), Err(Error::Scope));
    assert!(matches!(reader.page(other, cursor), Err(Error::Scope)));
    assert_eq!(
        book.diagnostics(&gpu, 64).offset(query(), cursor),
        Err(Error::Scope)
    );
    assert!(matches!(book.reader(&gpu, NONE, 64), Err(Error::Scope)));
}

#[test]
fn given_a_frame_when_saved_then_preserve_the_clock_and_its_private_references() {
    let book = sample();
    let bytes = book.save().unwrap();
    let (branch, root, saved) = storage::parse(&bytes).unwrap();
    let mut journal = Vec::new();
    book.journal.save(&mut journal).unwrap();
    assert_eq!(branch, 1);
    assert!(root == *book.root);
    assert_eq!(root.bind(book.journal()), Ok(()));
    assert_eq!(saved, journal);
}

#[test]
fn given_a_changed_branch_when_reopening_then_stop_before_clock_replay() {
    let gpu = offline();
    let mut bytes = sample().save().unwrap();
    bytes[8] ^= 1;
    assert!(matches!(
        Book::reopen(&gpu, &bytes[..], 64),
        Err(Error::Format)
    ));
    assert!(storage::parse(&bytes[..7]).is_err());
}

#[test]
fn given_an_unbound_fact_when_decoding_then_reject_a_denied_or_mismatched_grant() {
    let book = sample();
    assert_eq!(book.root.bind(&fixture()), Err(Error::Format));
    let mut data = Data::default();
    let invalid = Fact { actor: 5, ..hire() };
    assert_eq!(
        data.append(&book.journal, 1, vec![invalid], vec![]),
        Err(Error::Format)
    );
    let reserved = Fact {
        amount: Some(NONE),
        ..hire()
    };
    assert_eq!(
        data.append(&book.journal, 1, vec![reserved], vec![]),
        Err(Error::Format)
    );
}

#[test]
fn given_too_many_facts_when_framing_then_refuse_the_entire_candidate() {
    let mut data = Data::default();
    assert_eq!(
        data.append(&fixture(), 1, vec![hire(); 69], vec![]),
        Err(Error::Capacity)
    );
    assert!(Data::decode(&[u32::MAX, 0]).is_err());
    assert!(Data::decode(&[1, 0]).is_err());
    assert!(Data::decode(&[0, 0, 2]).is_err());
}

#[test]
fn given_an_invalid_cut_when_forking_then_preserve_the_root() {
    let gpu = offline();
    let book = sample();
    let before = book.save().unwrap();
    assert!(matches!(book.fork(&gpu, 1, 1, 64), Err(Error::Scope)));
    assert!(matches!(book.fork(&gpu, 2, 0, 64), Err(Error::Scope)));
    assert_eq!(book.save().unwrap(), before);
}

#[test]
fn given_an_oversized_command_when_advancing_then_preserve_the_previous_cut() {
    let gpu = offline();
    let mut book = sample();
    let before = book.save().unwrap();
    let event = book.journal().latest().clock.events[0];
    let change = Change {
        command: Command {
            until: 11,
            events: vec![event; 17],
        },
        facts: vec![],
        notices: vec![],
    };
    assert!(matches!(
        book.advance(&gpu, change, 64),
        Err(Error::Journal(JournalError::Clock(_)))
    ));
    assert_eq!(book.save().unwrap(), before);
}

#[test]
fn given_reserved_coordinates_when_opening_then_reject_before_clock_submission() {
    let gpu = offline();
    let mut clock = sample().journal().latest().clock.clone();
    assert!(matches!(
        Book::start(&gpu, clock.clone(), NONE, 64),
        Err(Error::Format)
    ));
    clock.now = u64::from(NONE);
    assert!(matches!(
        Book::start(&gpu, clock, 1, 64),
        Err(Error::Format)
    ));
}

#[test]
fn given_an_unbounded_reader_when_reopening_then_stop_at_the_storage_limit() {
    let gpu = offline();
    assert!(matches!(
        Book::reopen(&gpu, std::io::repeat(0), 64),
        Err(Error::Format)
    ));
}

#[test]
fn given_identical_numeric_ids_when_packing_filters_then_retain_distinct_namespaces() {
    let gpu = offline();
    let book = sample();
    let session = book.diagnostics(&gpu, 64);
    let header = |filter| {
        let request = session.request(Query { filter, ..query() }, 0);
        [request[8], request[9], request[10]]
    };
    assert_eq!(header(Filter::All), [0, 0, 0]);
    assert_eq!(header(Filter::Person(4)), [1, 4, 0]);
    assert_eq!(header(Filter::Role(Role::Actor, 4)), [2, 4, 0]);
    assert_eq!(header(Filter::Role(Role::Target, 4)), [3, 4, 0]);
    assert_eq!(header(Filter::Role(Role::Organization, 4)), [4, 4, 0]);
    assert_eq!(header(Filter::Pair(4, 8)), [5, 4, 8]);
    assert_eq!(header(Filter::Place(4)), [6, 4, 0]);
    assert_eq!(header(Filter::Cause(4)), [7, 4, 0]);
}

mod archive;

#[test]
fn given_viv02_full_root_when_storing_then_accept_68_pairs_and_reject_69() {
    let mut words = vec![68, 68];
    words.resize(2 + 68 * 21, 0);
    let data = Data::decode(&words).unwrap();
    let mut book = sample();
    book.root = Arc::new(data);
    let encoded = book.save().unwrap();
    let (_, reopened, _) = storage::parse(&encoded).unwrap();
    assert!(reopened == *book.root);
    assert_eq!(
        book.diagnostics(&offline(), 64).request(query(), 0).len(),
        1443
    );
    words[0] = 69;
    words.extend([0; 14]);
    assert!(Data::decode(&words).is_err());
}

#[test]
fn given_viv02_full_notices_when_adding_one_then_preserve_the_private_section() {
    let mut words = vec![0, 68];
    words.resize(2 + 68 * 7, 0);
    let mut data = Data::decode(&words).unwrap();
    let before = data.clone();
    let notice = Notice {
        event: 8,
        reader: 7,
        fields: Notice::ACTOR,
        fidelity: 5010,
        direct: true,
    };
    assert_eq!(
        data.append(&fixture(), 1, vec![], vec![notice]),
        Err(Error::Capacity)
    );
    assert!(data == before);
}
