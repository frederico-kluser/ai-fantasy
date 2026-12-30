//! Bounded post-launch readback. Exercise the actual copy engine independently
//! of how quickly the device finishes either stream. The order below is the
//! order in which the host observes the two events, never a timing assumption.
use hermeneutic_memory::ring::{
    Completion,
    Direction::{DtoH, HtoD},
    Error, Loan, Ring, Transfer,
};

#[cfg(test)]
mod tests;

type Block = [u8; 16];
type Ledger = [u64; 16];

/// A successful wait is required even when a transfer has been cancelled.
pub(crate) trait Pinned {
    fn upload(&mut self, slot: usize, bytes: &Block) -> Result<(), i32>;
    fn download(&mut self, slot: usize, source: usize) -> Result<(), i32>;
    fn wait(&mut self, slot: usize) -> Result<(), i32>;
    fn read(&self, slot: usize) -> Result<Block, i32>;
}

struct Trial<'a, P> {
    driver: &'a mut P,
    ring: Ring,
    ledger: Ledger,
}

fn invalid(_: Error) -> i32 {
    -1
}

fn require(condition: bool) -> Result<(), i32> {
    condition.then_some(()).ok_or(-1)
}

impl<P: Pinned> Trial<'_, P> {
    fn observe(&mut self, copy: Transfer, expected: Completion) -> Result<(), i32> {
        self.driver.wait(copy.slot())?;
        let result = self.ring.complete(copy, copy.event()).map_err(invalid)?;
        require(result == expected)
    }

    fn upload(&mut self, copy: Transfer, bytes: &Block) -> Result<(), i32> {
        self.driver.upload(copy.slot(), bytes)?;
        self.observe(copy, Completion::Released)?;
        self.ledger[1] += bytes.len() as u64;
        Ok(())
    }

    fn download(&mut self, source: usize, event: u64) -> Result<Transfer, i32> {
        let revision = 41 + source as u64;
        let copy = self
            .ring
            .start(DtoH, revision, event, 40)
            .map_err(invalid)?;
        self.driver.download(copy.slot(), source)?;
        self.ledger[2] += 16;
        Ok(copy)
    }

    fn full(&mut self) -> Result<u64, i32> {
        match self.ring.start(DtoH, 43, 99, 40) {
            Err(Error::Full { cursor }) => Ok(cursor),
            _ => Err(-1),
        }
    }

    fn sample(&self, loan: &Loan, expected: &Block) -> Result<Block, i32> {
        let handle = self.ring.read(loan).map_err(invalid)?;
        let bytes = self.driver.read(handle.slot())?;
        require(&bytes == expected)?;
        Ok(bytes)
    }

    fn submit(&mut self, revisions: &[Block; 2]) -> Result<[Transfer; 2], i32> {
        let first = self.ring.start(HtoD, 41, 1, 40).map_err(invalid)?;
        let second = self.ring.start(HtoD, 42, 2, 40).map_err(invalid)?;
        require((first.slot(), second.slot()) == (0, 1))?;
        self.upload(first, &revisions[0])?;
        self.upload(second, &revisions[1])?;
        let old = self.download(0, 3)?;
        let new = self.download(1, 4)?;
        self.observe(new, Completion::Ready)?;
        self.ledger[3] = new.revision();
        require(new.next(40) == Err(Error::Gap { cursor: 40 }))?;
        self.observe(old, Completion::Ready)?;
        self.ledger[4] = old.revision();
        require(new.next(old.next(40).map_err(invalid)?).map_err(invalid)? == 42)?;
        Ok([old, new])
    }

    fn control(&mut self, old: Transfer, new: Transfer) -> Result<(), i32> {
        self.ledger[5] = 1 + u64::from(old.slot() != new.slot());
        let loans =
            self.ring.loans(old).map_err(invalid)? + self.ring.loans(new).map_err(invalid)?;
        self.ledger[6] = loans as u64;
        self.ledger[7] = self.full()?;
        let ack = self.ring.control(HtoD, 42, 5).map_err(invalid)?;
        require(ack.slot() == 2)?;
        self.upload(ack, &[0xac; 16])?;
        self.ledger[8] += 1;
        Ok(())
    }

    fn cancelled(&mut self, expected: &Block) -> Result<(), i32> {
        // The other data slot is still held by a reader throughout.
        let copy = self.download(0, 6)?;
        self.ring.cancel(copy).map_err(invalid)?;
        self.ledger[9] += 1;
        require(self.full()? == 40)?;
        self.observe(copy, Completion::Released)?;
        self.ledger[10] += 1;
        let replacement = self.download(1, 7)?;
        require(
            replacement.slot() == copy.slot() && replacement.generation() != copy.generation(),
        )?;
        require(self.ring.complete(copy, copy.event()) == Err(Error::Stale))?;
        self.ledger[11] += 1;
        self.observe(replacement, Completion::Ready)?;
        let mut loan = self.ring.borrow(replacement).map_err(invalid)?;
        self.sample(&loan, expected)?;
        self.ring.release(&mut loan).map_err(invalid)
    }

    fn run(mut self, revisions: &[Block; 2]) -> Result<Ledger, i32> {
        let [old, new] = self.submit(revisions)?;
        let mut first = self.ring.borrow(old).map_err(invalid)?;
        let mut second = self.ring.borrow(old).map_err(invalid)?;
        let mut reader = self.ring.borrow(new).map_err(invalid)?;
        self.control(old, new)?;
        self.ring.release(&mut first).map_err(invalid)?;
        require(self.full()? == 40)?;
        let previous = self.sample(&second, &revisions[0])?;
        self.ring.release(&mut second).map_err(invalid)?;
        self.cancelled(&revisions[1])?;
        let current = self.sample(&reader, &revisions[1])?;
        self.ring.release(&mut reader).map_err(invalid)?;
        self.ledger[12..14].copy_from_slice(&words(previous));
        self.ledger[14..].copy_from_slice(&words(current));
        Ok(self.ledger)
    }
}

fn words(bytes: Block) -> [u64; 2] {
    let mut words = [[0; 8]; 2];
    words.as_flattened_mut().copy_from_slice(&bytes);
    words.map(u64::from_le_bytes)
}

pub(crate) fn transfers(driver: &mut impl Pinned, revisions: &[Block; 2]) -> Result<Ledger, i32> {
    let trial = Trial {
        driver,
        ring: Ring::new(2, 4096).map_err(invalid)?,
        // The driver fills word zero with the actual reservation on close.
        ledger: [0; 16],
    };
    trial.run(revisions)
}
