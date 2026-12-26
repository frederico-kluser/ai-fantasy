//! Compact replay markers for the complete, versioned LE scene packet.
//! FNV-1a matches the legacy choice of checksum. The native byte stream
//! differs from that of JSON. This is a divergence detector, not a MAC.
use super::*;

fn fold(mut sum: u64, word: u32) -> u64 {
    for b in word.to_le_bytes() {
        sum = (sum ^ b as u64).wrapping_mul(0x100000001b3)
    }
    sum
}

impl Script {
    pub fn recording(self) -> bool {
        self.0.arg(0) == Rule::Journal as u32 || self.0.arg(0) == Rule::Series as u32
    }
    #[inline(never)]
    pub fn mark(self, w: &mut Tape) -> Check {
        if !self.recording() {
            return Ok(());
        }
        let mut sum = 0xcbf29ce484222325;
        for field in [STATE, INACTIVE] {
            let src = self.section(field);
            sum = fold(sum, src.n);
            for k in 0..src.n {
                sum = fold(sum, self.0.get(src.at + k))
            }
        }
        w.emit([sum as u32, (sum >> 32) as u32])
    }
    pub fn options(self, op: Rule, flags: u32, steps: u32) -> Check<bool> {
        require(steps <= program::STEPS, Fault::Range)?;
        if op == Rule::Series {
            require(flags == 0, Fault::Range)?;
            self.set(FLAGS, 1);
            return Ok(true);
        }
        if op == Rule::Confer {
            require(flags <= 2 && (flags != 2 || steps == 1), Fault::Invalid)?;
            require(steps > 0, Fault::Range)?;
            self.set(FLAGS, 1);
            return Ok(false);
        }
        let from_seed = if op == Rule::Journal {
            require(flags <= 1, Fault::Range)?;
            self.set(FLAGS, 1);
            flags == 0
        } else {
            require(flags <= 7 && steps != 0, Fault::Range)?;
            self.set(FLAGS, if self.witness() { 2 } else { flags });
            op == Rule::Prologue
        };
        require(from_seed || steps > 0, Fault::Range)?;
        Ok(from_seed)
    }
}
