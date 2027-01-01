//! Transport fixtures for consecutive HCB1 sections on the same HCJ1 cuts.
use super::*;

fn technical(id: u32) -> [u32; 14] {
    let at = 10 + id;
    [id, 1, id, at, 5, 2, 42, at + 1, 4, 8, 55, 240, NONE, 0]
}

fn section(first: u32, last: u32) -> Book {
    let base = sample();
    let cuts = (1_u32..=66)
        .map(|id| {
            let mut cut = base.journal.records()[0].clone();
            let mut request = cut.command.events[0];
            request.id = id.into();
            request.due = u64::from(10 + id);
            cut.command.until = request.due;
            cut.command.events = vec![request];
            cut.tick.resolved[0].event = request;
            cut.tick.clock.now = request.due;
            cut
        })
        .collect();
    let journal = with_records(base.journal.latest().clock.clone(), cuts);
    let mut words = vec![last - first + 1, 0];
    words.extend((first..=last).flat_map(technical));
    let data = Data::decode(&words).unwrap();
    data.bind(&journal).unwrap();
    Book {
        branch: 1,
        journal,
        root: Arc::new(data),
    }
}

fn page(
    session: &Session<'_>,
    q: Query,
    ids: std::ops::RangeInclusive<u32>,
    more: u32,
    skip: u32,
) -> HistoryPage {
    let mut words = vec![more];
    words.extend(ids.flat_map(technical));
    session.decode(&words, q, skip).unwrap()
}

fn full() -> Query {
    Query {
        from: 0,
        until: 77,
        as_of: 76,
        limit: 63,
        filter: Filter::All,
    }
}

#[test]
fn given_consecutive_sections_when_paging_then_the_boundary_does_not_split_a_page() {
    let gpu = offline();
    let first = section(1, 64);
    let second = section(65, 66);
    let a = first.diagnostics(&gpu, 64);
    let b = second.diagnostics(&gpu, 64);
    let q = full();
    let pages = [
        page(&a, q, 1..=63, 1, 0),
        page(&a, q, 64..=64, 0, 63),
        page(&b, q, 65..=66, 0, 0),
    ];
    let mut frames = pages.into_iter();
    let audit = DiagnosticPages::assemble(&[first, second], q, |book, after| {
        let session = book.diagnostics(&gpu, 64);
        session.offset(q, after)?;
        Ok(frames.next().unwrap())
    })
    .unwrap();
    let sizes = audit.pages().map(<[Row]>::len).collect::<Vec<_>>();
    assert_eq!(sizes, [63, 3]);
    let events: Vec<_> = audit
        .pages()
        .flatten()
        .map(|row| row.origin.unwrap().event)
        .collect();
    assert_eq!(events, (1..=66).collect::<Vec<_>>());
    assert_eq!(
        audit.pages().next_back().unwrap()[1].origin.unwrap().event,
        65
    );
}

#[test]
fn given_two_sections_when_the_later_query_fails_then_discard_the_earlier_rows() {
    let gpu = offline();
    let first = section(1, 63);
    let answer = page(&first.diagnostics(&gpu, 64), full(), 1..=63, 0, 0);
    let mut frames = [Ok(answer), Err(Error::Capacity)].into_iter();
    let result = DiagnosticPages::assemble(&[first, section(64, 66)], full(), |_, _| {
        frames.next().unwrap()
    });
    assert!(matches!(result, Err(Error::Capacity)));
}

#[test]
fn given_a_shared_grant_when_combining_sections_then_reject_even_before_filtering() {
    let books = [section(1, 64), section(64, 66)];
    assert!(matches!(
        DiagnosticPages::read(&offline(), &books, full(), 64),
        Err(Error::Scope)
    ));
}

#[test]
fn given_reversed_sections_when_requesting_an_audit_then_never_sort_them_on_the_host() {
    let books = [section(65, 66), section(1, 64)];
    assert!(matches!(
        DiagnosticPages::read(&offline(), &books, full(), 64),
        Err(Error::Scope)
    ));
}

#[test]
fn given_a_different_branch_when_reading_then_reject_the_scope() {
    let mut other = section(65, 66);
    other.branch = 2;
    let books = [section(1, 64), other];
    assert!(matches!(
        DiagnosticPages::read(&offline(), &books, full(), 64),
        Err(Error::Scope)
    ));
}

#[test]
fn given_a_different_journal_when_reading_then_reject_the_scope() {
    let books = [sample(), section(65, 66)];
    assert!(matches!(
        DiagnosticPages::read(&offline(), &books, full(), 64),
        Err(Error::Scope)
    ));
}

#[test]
fn given_an_invalid_page_size_when_reading_then_never_submit() {
    let books = [section(1, 64)];
    let gpu = offline();
    let empty = Query { limit: 0, ..full() };
    let excess = Query {
        limit: 65,
        ..full()
    };
    assert!(matches!(
        DiagnosticPages::read(&gpu, &books, empty, 64),
        Err(Error::Format)
    ));
    assert!(matches!(
        DiagnosticPages::read(&gpu, &books, excess, 64),
        Err(Error::Format)
    ));
    assert!(matches!(
        DiagnosticPages::read(&gpu, &[], full(), 64),
        Err(Error::Scope)
    ));
}

#[test]
fn given_a_reader_projection_when_joining_diagnostics_then_refuse_to_invent_an_origin() {
    let gpu = offline();
    let source = sample();
    let data = source
        .reader(&gpu, 9, 64)
        .unwrap()
        .decode(&VISIBLE, query(), 0)
        .unwrap();
    let mut frames = [data].into_iter();
    let result = DiagnosticPages::assemble(&[source], query(), |_, _| Ok(frames.next().unwrap()));
    assert!(matches!(result, Err(Error::Device(SocietyError::Reply))));
}

#[test]
fn given_a_foreign_receipt_when_reading_then_reject_an_origin_outside_its_section() {
    let gpu = offline();
    let source = section(1, 64);
    let result = DiagnosticPages::assemble(&[source], full(), |book, _| {
        Ok(page(&book.diagnostics(&gpu, 64), full(), 65..=65, 0, 0))
    });
    assert!(matches!(result, Err(Error::Device(SocietyError::Reply))));
}

#[test]
fn given_a_cursor_beyond_the_last_grant_when_joining_then_refuse_the_corrupt_frame() {
    let gpu = offline();
    let source = section(1, 63);
    let result = DiagnosticPages::assemble(&[source], full(), |book, _| {
        Ok(page(&book.diagnostics(&gpu, 64), full(), 1..=63, 1, 0))
    });
    assert!(matches!(result, Err(Error::Device(SocietyError::Reply))));
}

#[test]
fn given_a_narrow_window_when_joining_sparse_rows_then_keep_both_sections_immutable() {
    let gpu = offline();
    let books = [section(1, 64), section(65, 66)];
    let before = books.each_ref().map(|book| book.save().unwrap());
    let q = Query {
        from: 74,
        until: 76,
        ..full()
    };
    let mut frames = [
        page(&books[0].diagnostics(&gpu, 64), q, 64..=64, 0, 0),
        page(&books[1].diagnostics(&gpu, 64), q, 65..=65, 0, 0),
    ]
    .into_iter();
    let audit = DiagnosticPages::assemble(&books, q, |_, _| Ok(frames.next().unwrap())).unwrap();
    assert_eq!(audit.pages().len(), 1);
    let rows = audit.pages().next().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].origin.unwrap().event, 64);
    assert_eq!(rows[1].origin.unwrap().event, 65);
    assert_eq!(books.each_ref().map(|book| book.save().unwrap()), before);
}
