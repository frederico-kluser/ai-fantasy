//! Host-side driver double. Publication is possible only after the right wait.
use super::{Pinned, transfers};

const PAIR: [[u8; 16]; 2] = [[0x41; 16], [0x42; 16]];

#[derive(Default)]
struct Copies {
    host: [[u8; 16]; 3],
    card: [[u8; 16]; 3],
    pending: [bool; 3],
    waited: Vec<usize>,
    fail: Option<usize>,
    exchange: bool,
}

impl Pinned for Copies {
    fn upload(&mut self, slot: usize, bytes: &[u8; 16]) -> Result<(), i32> {
        assert!(!self.pending[slot]);
        self.pending[slot] = true;
        self.host[slot] = *bytes;
        self.card[slot] = *bytes;
        Ok(())
    }

    fn download(&mut self, slot: usize, source: usize) -> Result<(), i32> {
        assert!(!self.pending[slot]);
        self.pending[slot] = true;
        self.host[slot] = self.card[source ^ usize::from(self.exchange)];
        Ok(())
    }

    fn wait(&mut self, slot: usize) -> Result<(), i32> {
        assert!(self.pending[slot]);
        self.waited.push(slot);
        if self.fail == Some(self.waited.len()) {
            return Err(711);
        }
        self.pending[slot] = false;
        Ok(())
    }

    fn read(&self, slot: usize) -> Result<[u8; 16], i32> {
        assert!(!self.pending[slot]);
        Ok(self.host[slot])
    }
}

#[test]
fn given_two_busy_lanes_when_a_reader_stalls_then_control_alone_transfers_and_order_is_preserved() {
    let mut driver = Copies::default();
    let ledger = transfers(&mut driver, &PAIR).unwrap();
    assert_eq!(driver.waited, [0, 1, 1, 0, 2, 0, 0]);
    assert_eq!(driver.pending, [false; 3]);
    assert_eq!(&ledger[1..12], &[48, 64, 42, 41, 2, 3, 40, 1, 1, 1, 1]);
    assert_eq!(&ledger[12..14], &[0x4141414141414141; 2]);
    assert_eq!(&ledger[14..], &[0x4242424242424242; 2]);
}

#[test]
fn given_a_failed_cancellation_fence_when_copying_then_no_recycled_upload_or_read_is_issued() {
    let mut driver = Copies {
        fail: Some(6),
        ..Copies::default()
    };
    assert_eq!(transfers(&mut driver, &PAIR), Err(711));
    assert_eq!(driver.waited, [0, 1, 1, 0, 2, 0]);
    assert_eq!(driver.pending, [true, false, false]);
}

#[test]
fn given_reversed_sources_when_signals_arrive_then_the_revisions_cannot_be_published() {
    let mut driver = Copies {
        exchange: true,
        ..Copies::default()
    };
    assert!(transfers(&mut driver, &PAIR).is_err());
}
