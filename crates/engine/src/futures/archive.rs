//! HCX1, little-endian trial inputs and complete resident-major snapshots.
use super::*;
use crate::journal::checksum;

const HEADER: usize = 21;

fn decode_market(recipe: Recipe, w: &[u32]) -> Result<Market> {
    let policy = match w[0] {
        0 => Policy::Scheduled,
        1 => Policy::Retain,
        2 => Policy::Autonomous,
        _ => return Err(BAD),
    };
    if w[7] > 1 {
        return Err(BAD);
    }
    let raw = [w[1], w[2], w[13], w[14], w[15], w[16]];
    let choice = dispatch::choice(recipe, policy, &raw)?;
    Ok(Market {
        choice,
        wage: w[12],
        balances: [w[3], w[4], w[5]],
        debt: w[6],
        refused: w[7] == 1,
        quote: w[8],
        judgment: w[9] as i32,
        tone: w[10],
        listeners: w[11],
    })
}

pub(super) fn parse(bytes: &[u8]) -> Result<(Recipe, u32, Option<Market>)> {
    let (body, tag) = bytes.split_last_chunk::<8>().ok_or(BAD)?;
    let input = body.strip_prefix(b"HCX1").ok_or(BAD)?;
    let (raw, _) = input.split_first_chunk::<{ 4 * HEADER }>().ok_or(BAD)?;
    let w: Vec<_> = raw
        .as_chunks::<4>()
        .0
        .iter()
        .map(|v| u32::from_le_bytes(*v))
        .collect();
    let recipe = Recipe {
        population: w[0],
        seed: w[1],
        fair: w[2] == 1,
    };
    let day = w[3];
    if !(10..=300).contains(&w[0]) || w[2] > 1 || !matches!(day, 4 | 15..=30) {
        return Err(BAD);
    }
    let count = recipe.population as usize * day as usize * WORDS;
    if input.len() != 4 * (HEADER + count) || checksum(body) != u64::from_le_bytes(*tag) {
        return Err(BAD);
    }
    let market = if day == 4 {
        if w[4..].iter().any(|&n| n != 0) {
            return Err(BAD);
        }
        None
    } else {
        Some(decode_market(recipe, &w[4..])?)
    };
    Ok((recipe, day, market))
}

impl Census {
    /// Save the canonical private journal. A checksum detects damage.
    /// Retain the trusted branch identity and social receipts separately.
    #[must_use]
    pub fn save(&self) -> Vec<u8> {
        let mut file = self.body(b"HCX1");
        file.extend(checksum(&file).to_le_bytes());
        file
    }

    pub(super) fn body(&self, magic: &[u8; 4]) -> Vec<u8> {
        let r = self.recipe;
        let mut header = [0; HEADER];
        header[..4].copy_from_slice(&[r.population, r.seed, r.fair.into(), self.through]);
        if let Some(m) = self.market {
            header[4..17].copy_from_slice(&m.words());
            header[17..].copy_from_slice(&m.choice.draw);
        }
        let size = HEADER + WORDS * self.through as usize * self.rows.len();
        let mut file = Vec::with_capacity(12 + size * 4);
        file.extend(magic);
        let records = self.rows.iter().flatten().flat_map(|day| day.0);
        file.extend(header.into_iter().chain(records).flat_map(u32::to_le_bytes));
        file
    }

    /// Reconstruct on the device, including all issued draws, then compare bytes.
    /// The coordinator still checks the originating credit and speech receipts.
    ///
    /// # Errors
    /// Rejects malformed files, changed proposals and divergent histories.
    pub fn reopen(gpu: &LocalGpu, file: &[u8], block: u32) -> Result<Self> {
        let (recipe, through, market) = parse(file)?;
        let root = Self::found(gpu, recipe, block)?;
        let cut = if let Some(m) = market {
            if root.propose(gpu, m.choice.policy, block)? != m.choice {
                return Err(BAD);
            }
            root.bind(m)?.advance(gpu, through, Order::Reverse, block)?
        } else {
            root
        };
        if file != cut.save() {
            return Err(BAD);
        }
        Ok(cut)
    }
}
