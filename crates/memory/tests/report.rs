//! Text that goes into a receipt. The expected lines were written by hand.

use hermeneutic_memory::probe::plan;
use hermeneutic_memory::{Limit, Refusal};

fn lines(reader: bool) -> Vec<String> {
    let price = plan(reader).price(5).unwrap();
    price.to_string().lines().map(String::from).collect()
}

#[test]
fn given_five_rows_when_reported_then_every_field_shows_its_place_in_the_buffer() {
    let report = lines(false);

    let first = report
        .iter()
        .position(|l| l.starts_with("buffer=published"));
    let published = &report[first.unwrap()..][..4];
    // Five tags, three bytes of padding, five epochs, five levels and a tail of six.
    assert_eq!(
        published,
        [
            "buffer=published purpose=Published place=Device from=upload to=step copies=1 bytes=64 slack=2097088",
            "field=published.tag offset=0 padding=0 bytes=5",
            "field=published.epoch offset=8 padding=3 bytes=40",
            "field=published.level offset=48 padding=0 bytes=10",
        ]
    );
}

#[test]
fn given_five_rows_when_reported_then_each_phase_and_the_peak_separate_ram_from_vram() {
    let report = lines(false);

    assert_eq!(
        report[report.len() - 6..],
        [
            "phase=upload device=4194304 pinned=0 pageable=4096",
            "phase=index device=6291456 pinned=0 pageable=0",
            "phase=step device=10485760 pinned=0 pageable=0",
            "phase=publish device=4194304 pinned=0 pageable=0",
            "phase=download device=4194304 pinned=0 pageable=16384",
            "peak device=10485760 pinned=0 pageable=16384",
        ]
    );
}

#[test]
fn given_no_reader_when_reported_then_a_buffer_without_copies_is_left_out() {
    let queues = |reader| {
        let report = lines(reader);
        report.iter().filter(|l| l.contains("queue")).count()
    };

    // The device queue and its reply, with one line and three fields each.
    assert_eq!((queues(false), queues(true)), (0, 8));
}

#[test]
fn given_a_refusal_when_reported_then_the_phase_the_ceiling_and_the_missing_bytes_are_named() {
    let refusal = Refusal {
        phase: "step",
        limit: Limit::Buffers,
        needed: 18,
        room: 16,
    };

    assert_eq!(
        refusal.to_string(),
        "a fase step pede 18 bytes e o teto Buffers aceita 16, faltam 2"
    );
}
