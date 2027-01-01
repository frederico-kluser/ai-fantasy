//! Every valid row has a different high word of the original sale event.
use hermeneutic_core::{Call, Error, LocalGpu, Refusal, Rule};

const REVIEW: [u32; 22] = [
    4, 12, 0, 7, 42, 21600, 0, 22000, 0, 0, 0, 21600, 0, 7, 42, 1, 8, 42, 22001, 0, 0, 1,
];
const BROKEN: [u32; 9] = [4, 12, 0, 8, 7, 3, (-3000i32) as u32, 12, 1];

fn request(i: u32) -> Call {
    let mut words = REVIEW;
    words[2] = i;
    if i % 3 == 1 {
        words[16] = words[3];
    }
    Call::new(Rule::Trade, &words).unwrap()
}

pub(super) fn check(gpu: &LocalGpu, width: u32) {
    let excess = vec![request(0); 1026];
    assert_eq!(gpu.evaluate(&[], width), Err(Error::Shape));
    assert_eq!(gpu.evaluate(&excess, width), Err(Error::Shape));
    assert_eq!(gpu.evaluate(&excess[..1], width - 1), Err(Error::Shape));
    println!("geometry width={width} rejected=0,1026,bad_width reason=Shape");
    for n in [1, 31, 32, 33, 1025] {
        let calls: Vec<_> = (0..n).map(request).collect();
        let batch = gpu.evaluate(&calls, width).unwrap();
        assert_eq!(batch.len(), n as usize);
        let mut refused = 0;
        for (i, reply) in (0..n).zip(batch) {
            assert_eq!(reply.rule, Rule::Trade);
            if i % 3 == 1 {
                assert_eq!(reply.refusal, Some(Refusal::Conflict));
                assert!(reply.values.is_empty());
                refused += 1;
            } else {
                let mut expected = BROKEN;
                expected[2] = i;
                assert_eq!(reply.refusal, None);
                assert_eq!(reply.values, expected, "row {i}");
            }
        }
        println!(
            "batch width={width} rows={n} verified={} refused={refused}",
            n - refused
        );
    }
}
