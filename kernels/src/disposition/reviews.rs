//! Evidence revisions from the private claim index. Repetition never
//! creates a witness. The basis is sorted independently of vote strength.
use super::*;
use crate::rules::Encoder;
#[derive(Default, Clone, Copy)]
pub(super) struct Evidence {
    pub id: u32,
    pub at: u32,
    pub hypothesis: u32,
    pub sources: u32,
    pub basis: u64,
}
fn source(l: List, i: u32) -> (u32, u32, u32) {
    (l.at(i, 1), l.at(i, 2), l.at(i, 3).wrapping_add(1))
}
fn digest(l: List, mut bits: u64) -> u64 {
    let mut hash = Encoder(0xcbf29ce484222325);
    hash.byte(b'[');
    while bits != 0 {
        let Some(i) = (0..l.n)
            .filter(|i| bits & (1 << i) != 0)
            .min_by_key(|&i| source(l, i))
        else {
            break;
        };
        let (version, channel, person) = source(l, i);
        hash.field(b"[", version);
        hash.field(b",", channel);
        if person == 0 {
            hash.text(b",-1")
        } else {
            hash.field(b",", person - 1)
        }
        hash.byte(b']');
        bits &= !(1 << i);
        if bits != 0 {
            hash.byte(b',')
        }
    }
    hash.byte(b']');
    hash.0
}
pub(super) struct Reviews {
    log: [Evidence; 24],
    len: usize,
}
impl Reviews {
    pub fn read(c: &mut Call) -> Check<Self> {
        let index = c.table(3)?;
        let sources = c.table(4)?;
        require(index.n <= 24, Fault::Capacity)?;
        let mut membership = [0u64; 24];
        for i in 0..sources.n {
            let link = sources.at(i, 0);
            require(link < index.n && sources.at(i, 2) <= 1, Fault::Invalid)?;
            membership[link as usize] |= 1 << i
        }
        let mut log = [Evidence::default(); 24];
        for i in 0..index.n {
            let id = index.at(i, 0);
            let at = index.at(i, 1);
            let group = membership[i as usize];
            let sources_count = group.count_ones();
            require(sources_count <= 16, Fault::Capacity)?;
            require(
                !log[..i as usize].iter().any(|e| e.id == id && e.at == at),
                Fault::Duplicate,
            )?;
            log[i as usize] = Evidence {
                id,
                at,
                hypothesis: index.at(i, 2),
                sources: sources_count,
                basis: digest(sources, group),
            }
        }
        Ok(Self {
            log,
            len: index.n as usize,
        })
    }
    pub fn at(&self, id: u32, t: u32) -> Option<Evidence> {
        self.log[..self.len]
            .iter()
            .filter(|x| x.id == id && x.at <= t)
            .max_by_key(|x| x.at)
            .filter(|x| x.sources > 0)
            .copied()
    }
}
