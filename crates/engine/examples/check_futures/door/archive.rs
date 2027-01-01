//! Private, byte-exact evidence for comparison by the parent scenario.
use super::*;

// Preserve every decision, including service and the trip back home before pay.
fn decision(bytes: &mut Vec<u8>, resolution: Resolution) {
    let e = resolution.event;
    for value in [e.id, e.start, e.due] {
        bytes.extend(value.to_le_bytes());
    }
    for value in [
        e.actor,
        e.phase,
        e.resource,
        e.priority,
        resolution.granted.into(),
        resolution.draw,
    ] {
        bytes.extend(value.to_le_bytes());
    }
}

impl Purchase {
    pub(super) fn archive(&self, s: &Session<'_>) -> Vec<u8> {
        let mut bytes = Vec::new();
        for journal in [self.prices.save(), s.save(), s.ledger().save()] {
            bytes.extend((journal.len() as u64).to_le_bytes());
            bytes.extend(journal);
        }
        let clock = s.clock();
        assert!(clock.events.is_empty());
        let physical = s.receipt().unwrap();
        let count = self.prefix.len() + s.resolutions().len();
        for value in [
            s.revision(),
            physical.revision,
            clock.now,
            clock.seed,
            clock.cursor,
            count as u64,
        ] {
            bytes.extend(value.to_le_bytes());
        }
        for r in self.prefix.iter().chain(s.resolutions()) {
            decision(&mut bytes, *r);
        }
        self.facts(s, &mut bytes);
        bytes
    }

    fn facts(&self, s: &Session<'_>, bytes: &mut Vec<u8>) {
        let physical = s.receipt().unwrap();
        let a = s.ledger().balance(7).unwrap();
        let b = s.ledger().balance(9).unwrap();
        let food = hunger(s);
        let lot = s.ledger().lot();
        let evidence = [
            physical.finding as u32,
            physical.place,
            physical.collection.id,
            physical.collection.status as u32,
            a.account.cash,
            a.frozen,
            b.account.cash,
            b.frozen,
            food.points,
            food.remainder,
            lot.free,
            lot.reserved,
            lot.custody,
            lot.carried,
            lot.consumed,
            self.prices.estimate().unwrap(),
            self.prices.confidence(),
            self.prices.uncertainty(),
        ];
        for word in evidence.into_iter().chain(s.next_draw()) {
            bytes.extend(word.to_le_bytes());
        }
    }
}

// Check the complete HCD1 input, excluding only the trailing checksum. The
// arrival and follow-up must be byte-identical on both sides of the lock.
pub(super) fn only_lock(open: &Session<'_>, closed: &Session<'_>) {
    const COMMAND: usize = 10 * 4;
    let left = open.save();
    let right = closed.save();
    let (a, _) = left.split_last_chunk::<8>().unwrap();
    let (b, _) = right.split_last_chunk::<8>().unwrap();
    let insertion = a.len() - 2 * COMMAND;
    assert_eq!(b.len(), a.len() + COMMAND);
    assert_eq!(a[..insertion], b[..insertion]);
    let lock = [3, 9, 1, ARRIVE, ARRIVE, 0, 0, 0, 0, 0];
    let expected: Vec<_> = lock.into_iter().flat_map(u32::to_le_bytes).collect();
    assert_eq!(b[insertion..insertion + COMMAND], expected);
    assert_eq!(a[insertion..], b[insertion + COMMAND..]);
}
