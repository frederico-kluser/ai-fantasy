//! Isolated malformed rows surrounded by independently identified valid rows.
use super::{Clock, Probe, Refusal, SIX_HOURS};
use hermeneutic_core::{Call, Decision, Rule};

// Six awake hours starting at second 0xffff_ffff, neutral traits.
// The first word is the immutable resident identity.
const REPLY: [u32; 57] = [
    0, 21599, 1, 1800, 0, 1500, 0, 2160, 0, 750, 0, 1000, 43200, 1000, 1000, 500, 43200, 500, 500,
    500, 43200, 500, 500, 500, 43200, 500, 500, 0, 43200, 0, 0, 0, 25200, 0, 0, 0, 43200, 0, 0, 0,
    43200, 0, 0, 0, 43200, 0, 0, 0, 43200, 0, 0, 0, 43200, 0, 0, 0, 0,
];

fn request(index: usize, n: usize, cut: &Clock) -> Call {
    let mut fields = vec![0; 29];
    fields[..7].copy_from_slice(&[
        0x8000_0000 + index as u32,
        u32::MAX,
        0,
        cut.now as u32,
        (cut.now >> 32) as u32,
        0,
        1,
    ]);
    fields[17] = 4;
    if index == 1 {
        fields[7] = 10001;
    }
    if index + 2 == n {
        fields[28] = 9;
        fields.resize(128, 0);
    }
    Call::new(Rule::Resident, &fields).unwrap()
}

fn verify(row: &Decision, index: usize, n: usize) {
    assert_eq!(row.rule, Rule::Resident);
    let reason = match index {
        1 => Some(Refusal::Range),
        i if i + 2 == n => Some(Refusal::Capacity),
        _ => None,
    };
    assert_eq!(row.refusal, reason, "lane {index}");
    if reason.is_some() {
        assert!(row.values.is_empty());
    } else {
        let mut expected = REPLY;
        expected[0] = 0x8000_0000 + index as u32;
        assert_eq!(row.values, expected, "lane {index}");
    }
}

pub(super) fn check(probe: &Probe<'_>, cut: &Clock) {
    assert_eq!(cut.now, SIX_HOURS);
    for n in [1, 31, 32, 33, 1025] {
        let inputs: Vec<_> = (0..n).map(|i| request(i, n, cut)).collect();
        let replies = probe.gpu.evaluate(&inputs, probe.width).unwrap();
        assert_eq!(replies.len(), n);
        for (i, reply) in replies.iter().enumerate() {
            verify(reply, i, n);
        }
        let verified = replies.iter().filter(|d| d.refusal.is_none()).count();
        println!(
            "batch width={} rows={n} verified={verified} refused={}",
            probe.width,
            n - verified
        );
    }
}
