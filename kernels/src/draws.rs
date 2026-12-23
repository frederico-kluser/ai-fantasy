//! TEM-02, ten Philox4x32 rounds. The address fixes each independent decision.
#[derive(Clone, Copy)]
pub(crate) struct Key(pub u32, pub u32);

/// Full output block. Multiplications use the exact high and low halves.
pub(crate) fn philox(counter: [u32; 4], key: Key) -> [u32; 4] {
    let [mut a, mut b, mut c, mut d] = counter;
    let Key(mut lo, mut hi) = key;
    for _ in 0..10 {
        let left = 0xd2511f53u64 * (a as u64);
        let right = 0xcd9e8d57u64 * (c as u64);
        (a, b, c, d) = (
            (right >> 32) as u32 ^ b ^ lo,
            right as u32,
            (left >> 32) as u32 ^ d ^ hi,
            left as u32,
        );
        lo = lo.wrapping_add(0x9e3779b9);
        hi = hi.wrapping_add(0xbb67ae85);
    }
    [a, b, c, d]
}

#[derive(Clone, Copy)]
pub(crate) struct Roll {
    pub value: u32,
    pub word: u32,
    pub attempt: u32,
}

impl Key {
    /// Use the same upper rejection interval as the historical engine.
    pub fn draw(self, mut counter: [u32; 4], bound: u32, limit: u32) -> Option<Roll> {
        if bound == 0 || limit > 64 {
            return None;
        }
        let ceiling = (1u64 << 32) - (1u64 << 32) % (bound as u64);
        let address = counter[0];
        for attempt in 0..limit {
            counter[0] = address | (attempt << 24);
            let word = philox(counter, self)[0];
            if (word as u64) < ceiling {
                return Some(Roll {
                    value: word % bound,
                    word,
                    attempt,
                });
            }
        }
        None
    }

    /// Direct choice at local position zero. Purpose is the low byte of tag.
    #[cfg(feature = "village")]
    pub fn direct(self, tag: u32, entity: u32, at: u32, bound: u32) -> Roll {
        // Every caller uses a positive mass. Exhausting the finite support
        // aborts the whole candidate and can never turn into a default roll.
        self.draw([0x40000001, tag, entity, at], bound, 64)
            .expect("draw limit")
    }
}
