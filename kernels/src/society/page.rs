//! Bounded, volatile access to the two disjoint halves of an HCS1 frame.
pub use crate::rule::Refusal as Fault;
pub type Check<T = ()> = Result<T, Fault>;
const LIMIT: u32 = 1517;
const BASE: u32 = 1539;

pub fn require(valid: bool, error: Fault) -> Check {
    if valid { Ok(()) } else { Err(error) }
}

pub struct Page {
    row: *mut u32,
    size: u32,
    used: u32,
}

impl Page {
    /// # Safety
    /// One lane must own all 3072 initialized words until finish.
    #[inline(always)]
    pub unsafe fn open(row: *mut u32) -> Self {
        // SAFETY: length is part of the fixed header.
        let size = unsafe { row.add(18).read_volatile() };
        Self { row, size, used: 0 }
    }

    pub fn accepts(&self, program: u32) -> bool {
        // SAFETY: both words are in the fixed header.
        let magic = unsafe { self.row.add(16).read_volatile() };
        // SAFETY: see above.
        let tag = unsafe { self.row.add(17).read_volatile() };
        magic == 0x3153_4348 && tag == program && self.size <= LIMIT
    }

    pub fn len(&self) -> u32 {
        self.size
    }

    pub fn get(&self, index: u32) -> u32 {
        assert!(index < self.size && index < LIMIT);
        // SAFETY: 19..1536 is the immutable input.
        unsafe { self.row.add(19 + index as usize).read_volatile() }
    }

    pub fn written(&self) -> u32 {
        self.used
    }

    pub fn output(&self, index: u32) -> u32 {
        assert!(index < self.used);
        // SAFETY: put advances used only inside the output capacity.
        unsafe { self.row.add((BASE + index) as usize).read_volatile() }
    }

    pub fn fill(&mut self, index: u32, word: u32) {
        assert!(index < self.used);
        // SAFETY: put bounds used and the lane owns this output.
        unsafe { self.row.add((BASE + index) as usize).write_volatile(word) }
    }

    pub fn put(&mut self, word: u32) -> Check {
        require(self.used < LIMIT, Fault::Capacity)?;
        self.used += 1;
        self.fill(self.used - 1, word);
        Ok(())
    }

    pub fn emit<const N: usize>(&mut self, words: [u32; N]) -> Check {
        for word in words {
            self.put(word)?;
        }
        Ok(())
    }

    pub fn finish(mut self, result: Check, stamp: u32) {
        let mut status = 0;
        if let Err(reason) = result {
            for i in 0..self.used {
                self.fill(i, 0);
            }
            self.used = 0;
            status = reason as u32;
        }
        // SAFETY: fixed output header, completion stamp always published last.
        unsafe {
            self.row.add(1537).write_volatile(status);
            self.row.add(1538).write_volatile(self.used);
            self.row.add(1536).write_volatile(stamp);
        }
    }
}
