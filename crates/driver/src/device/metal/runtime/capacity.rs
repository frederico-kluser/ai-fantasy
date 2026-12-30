//! A fixed diagnostic, with one supervised process per attempt. The parent
//! knows the permitted extent of every response before opening the device.
use super::Error;
use hermeneutic_memory::capacity as oracle;
mod execution;
pub(in crate::device::metal) use execution::run;

const FRAME: usize = 512;
const HEADER: usize = 12;

// Repeat the original request after each refusal, explicitly and at most
// once. The device-loss control deliberately closes the last session.
pub(in crate::device::metal) const CASES: [u32; 15] =
    [1, 2, 3, 4, 5, 2, 6, 2, 7, 2, 8, 2, 9, 2, 10];

#[derive(Clone, Copy)]
pub(in crate::device::metal) struct Trial {
    width: u32,
    items: u32,
    limit: u32,
    injection: u32,
}

pub(in crate::device::metal) fn grants(case: u32) -> &'static [u32] {
    match case {
        1 | 2 | 4 => &[1, 2, 15, 16, 5],
        3 | 8..=10 => &[1, 2, 15, 5],
        5..=7 => &[1, 2, 5],
        _ => &[],
    }
}

impl Trial {
    pub(in crate::device::metal) fn new(case: u32, width: u32) -> Result<Self, Error> {
        if !matches!(width, 64 | 128 | 256) {
            return Err(Error::Input);
        }
        let (items, limit, injection) = match case {
            1..=3 => (62 + case, 64, 0),
            4 => (65, 65, 0),
            5..=10 => (64, 64, case - 4),
            _ => return Err(Error::Input),
        };
        Ok(Self {
            width,
            items,
            limit,
            injection,
        })
    }

    // Synthetic failures are separate from device errors. A real platform
    // error is always propagated to the parent and aborts the whole series.
    pub(super) fn allocate<T>(
        self,
        allocate: impl FnOnce() -> Result<T, Error>,
    ) -> Result<Option<T>, Error> {
        if self.injection == 1 {
            return Ok(None);
        }
        allocate().map(Some)
    }

    pub(super) fn available(self, slots: u32) -> Option<u64> {
        match self.injection {
            5 => Some(255),
            6 => None,
            _ => Some(u64::from(slots) * 4),
        }
    }

    fn launches(self) -> usize {
        match self.injection {
            1..=3 => 0,
            0 if self.items <= self.limit => 2,
            _ => 1,
        }
    }

    pub(in crate::device::metal) fn size(self) -> usize {
        HEADER + self.launches() * FRAME
    }

    // Independent expectations. An unrelated failure, a refusal with the
    // wrong size, or a successful launch of an injected case cannot pass.
    fn expected(self) -> [u32; 3] {
        match self.injection {
            1 => [1, 512, 0],
            2 => [2, 96, 0],
            3 => [3, 32, 0],
            4 => [4, 256, 0],
            5 => [5, 256, 255],
            6 => [6, 0, 0],
            _ => [0; 3],
        }
    }

    fn check(self, op: u32, bytes: &[u8]) -> Result<[u32; 128], Error> {
        if bytes.len() != FRAME {
            return Err(Error::Verification);
        }
        let chunks = bytes.as_chunks::<4>().0;
        let words = std::array::from_fn(|i| u32::from_le_bytes(chunks[i]));
        oracle::verify(self.width, self.items, self.limit, op, &words).map_err(|word| {
            eprintln!("Erro: capacidade Metal divergente na operação {op}, palavra {word} — Solução: confira a reserva e as contagens");
            Error::Verification
        })?;
        Ok(words)
    }

    pub(in crate::device::metal) fn verify(self, bytes: &[u8]) -> Result<String, Error> {
        if bytes.len() != self.size()
            || bytes[..HEADER] != *self.expected().map(u32::to_le_bytes).as_flattened()
        {
            return Err(Error::Verification);
        }
        let mut status = String::from("-");
        let mut excess = String::from("-");
        let mut emitted = 0;
        for (i, frame) in bytes[HEADER..].as_chunks::<FRAME>().0.iter().enumerate() {
            let words = self.check((i + 1) as u32, frame)?;
            status = words[12].to_string();
            if words[14] != u32::MAX {
                excess = words[14].to_string();
            }
            emitted = words[15];
        }
        let [inject, requested, available] = match self.injection {
            0 => [0, self.items * 4, self.limit * 4],
            _ => self.expected(),
        };
        Ok(format!(
            "Metal capacity width={} items={} limit={} injection={inject} requested_bytes={requested} available_bytes={available} launches={} count_status={status} first_excess={excess} emitted={emitted}",
            self.width,
            self.items,
            self.limit,
            self.launches()
        ))
    }
}

#[cfg(test)]
mod tests;
