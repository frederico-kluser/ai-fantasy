//! Play the market visit using only the public Rust library.
//! Pass the path of the supervised hc-guard worker.
use hermeneutic_core::LocalGpu;
#[path = "check_market/consumer.rs"]
mod consumer;
#[path = "check_market/market.rs"]
mod market;
#[cfg(test)]
use consumer::first_difference;

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    let gpu = LocalGpu::open(worker, root).unwrap();
    let mut reference = None;
    for width in [64, 128, 256] {
        let files = consumer::play(&gpu, width);
        assert!(reference.get_or_insert_with(|| files.clone()) == &files);
    }
}

#[test]
fn given_identical_reports_when_comparing_then_there_is_no_difference() {
    let same = [("departure", 10), ("door", 30)];
    assert_eq!(first_difference(&same, &same), None);
}

#[test]
fn given_a_changed_door_when_comparing_then_report_it_before_the_plan() {
    let open = [("departure", 10), ("door", 30), ("home", 30)];
    let shut = [("departure", 10), ("locked", 30), ("search", 30)];
    assert_eq!(first_difference(&open, &shut), Some(1));
}

#[test]
fn given_a_missing_reply_when_comparing_then_report_the_end_of_the_prefix() {
    assert_eq!(first_difference(&[1, 2], &[1, 2, 3]), Some(2));
}
