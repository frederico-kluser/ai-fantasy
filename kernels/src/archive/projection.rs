//! Per-field visibility. Causal facts and relayed knowledge have distinct
//! namespaces. A private event can never leak through an untranslated id.
use crate::rules::{Call, Check, Fault, List, NONE, require};
const SPEECH: u32 = 6;
const NOTICE: u32 = 5;
const COPY: u32 = 4;

fn bit(i: u32) -> u32 {
    1u32 << i
}
fn alias(mask: u32, i: u32) -> u32 {
    if i == NONE || mask & bit(i) == 0 {
        return NONE;
    }
    (mask & (bit(i) - 1)).count_ones() + 1
}

#[derive(Clone, Copy, Default)]
struct News {
    fact: u32,
    perspective: u32,
    observer: u32,
    at: u32,
    depth: u32,
    claims: u32,
}

struct Archive {
    reader: u32,
    at: u32,
    facts: List,
    fields: List,
    receipts: List,
    generation: [u32; 32],
    news: [News; 32],
    seen: u32,
    known: u32,
}

impl Archive {
    fn read(c: &mut Call) -> Check<Self> {
        let reader = c.next()?;
        require(reader < 32 || reader == NONE, Fault::Range)?;
        let at = c.next()?;
        let facts = c.table(6)?;
        let fields = c.table(10)?;
        let receipts = c.table(7)?;
        require(facts.n <= 32 && receipts.n <= 32, Fault::Capacity)?;
        Ok(Self {
            reader,
            at,
            facts,
            fields,
            receipts,
            generation: [0; 32],
            news: [News::default(); 32],
            seen: 0,
            known: 0,
        })
    }
    fn reference(&self, f: u32, by: u32) -> Check {
        require(by < f, Fault::Missing)?;
        require(self.facts.at(by, 1) <= self.facts.at(f, 1), Fault::Time)
    }
    fn fact(&mut self, i: u32) -> Check {
        let q = |j| self.facts.at(i, j);
        require(q(0) <= 7 && q(3) <= 3, Fault::Range)?;
        require(q(2) >= q(1), Fault::Time)?;
        let mut mask = q(5);
        while mask != 0 {
            let parent = mask.trailing_zeros();
            self.reference(i, parent)?;
            let d = self.generation[parent as usize] + 1;
            self.generation[i as usize] = self.generation[i as usize].max(d);
            mask &= mask - 1
        }
        require(
            (0..self.fields.n).any(|j| self.fields.at(j, 0) == i),
            Fault::Invalid,
        )
    }
    fn field(&self, i: u32) -> Check {
        let q = |j| self.fields.at(i, j);
        require(q(0) < self.facts.n, Fault::Missing)?;
        require(
            q(1) <= NOTICE && q(3) < 3 && q(4) < 6 && q(9) < 2,
            Fault::Range,
        )?;
        require(q(7) >= self.facts.at(q(0), 1), Fault::Time)?;
        if q(4) == 1 {
            self.reference(q(0), q(5))?
        }
        if q(6) != NONE {
            self.reference(q(0), q(6))?
        }
        let duplicate =
            (0..i).any(|j| self.fields.at(j, 0) == q(0) && self.fields.at(j, 1) == q(1));
        require(!duplicate, Fault::Duplicate)
    }
    fn can_read(&self, i: u32, who: u32, time: u32) -> bool {
        let p = |k| self.fields.at(i, k);
        let allowed = if who == NONE {
            p(9) == 1
        } else {
            p(8) & bit(who) != 0
        };
        allowed && p(7) <= time
    }
    fn readable(&self, fact: u32, who: u32, at: u32) -> u32 {
        let mut mask = 0;
        for j in 0..self.fields.n {
            if self.fields.at(j, 0) == fact && self.can_read(j, who, at) {
                mask |= bit(self.fields.at(j, 1))
            }
        }
        mask
    }
    fn source(&self, i: u32) -> Check<News> {
        let q = |k| self.receipts.at(i, k);
        if q(1) == COPY {
            require(q(0) < i, Fault::Missing)?;
            require(q(4) >= self.receipts.at(q(0), 4), Fault::Time)?;
            let old = self.news[q(0) as usize];
            return Ok(News {
                depth: old.depth + 1,
                ..old
            });
        }
        require(q(0) < self.facts.n, Fault::Missing)?;
        require(q(2) >= self.facts.at(q(0), 1) && q(4) >= q(2), Fault::Time)?;
        Ok(News {
            fact: q(0),
            observer: q(3),
            at: q(2),
            perspective: q(1),
            depth: 0,
            claims: NONE,
        })
    }
    fn receive(&mut self, i: u32) -> Check {
        let q = |k| self.receipts.at(i, k);
        require(
            q(1) <= COPY && q(3) < 32 && q(5) > 0 && q(6) <= 2,
            Fault::Range,
        )?;
        let mut news = self.source(i)?;
        news.claims &= self.readable(news.fact, q(3), q(4));
        require(news.claims != 0, Fault::Denied)?;
        self.news[i as usize] = news;
        if self.reader == q(3) && self.at >= q(4) {
            self.known |= bit(i)
        }
        Ok(())
    }
    fn perception(&self, f: u32, mode: u32) -> u32 {
        if self.facts.at(f, 0) != SPEECH || mode == 0 {
            return NONE;
        }
        if mode == 2 { bit(1) | bit(2) } else { bit(1) }
    }
    fn seen_fields(&self, i: u32) -> u32 {
        let fields = self.readable(i, self.reader, self.at);
        if self.reader == NONE {
            return fields;
        }
        if self.facts.at(i, 0) != SPEECH {
            return fields & !bit(NOTICE);
        }
        let mut mask = 0;
        for j in 0..self.receipts.n {
            let news = self.news[j as usize];
            if self.known & bit(j) != 0 && news.fact == i && news.depth == 0 {
                mask |= self.perception(i, news.perspective)
            }
        }
        fields & mask & !bit(NOTICE)
    }
    fn causes(&self, fact: u32) -> u32 {
        let mut mask = self.facts.at(fact, 5) & self.seen;
        let mut projected = 0;
        while mask != 0 {
            projected |= bit(alias(self.seen, mask.trailing_zeros()) - 1);
            mask &= mask - 1
        }
        projected
    }
    fn emit_fields(&self, c: &mut Call, fact: u32, mut mask: u32) -> Check {
        c.put(mask.count_ones())?;
        while mask != 0 {
            let attribute = mask.trailing_zeros();
            let i = (0..self.fields.n)
                .find(|&j| self.fields.at(j, 0) == fact && self.fields.at(j, 1) == attribute)
                .ok_or(Fault::Missing)?;
            let p = |k| self.fields.at(i, k);
            let subject = match p(4) {
                0 => alias(self.seen, fact),
                1 => alias(self.seen, p(5)),
                _ => p(5),
            };
            c.emit([
                attribute,
                p(2),
                p(3),
                p(4).max(1),
                subject,
                alias(self.seen, p(6)),
                p(7),
            ])?;
            mask &= mask - 1;
        }
        Ok(())
    }
    fn emit_fact(&self, c: &mut Call, i: u32) -> Check {
        let q = |k| self.facts.at(i, k);
        c.emit([
            alias(self.seen, i),
            q(0),
            q(1),
            q(3),
            q(4),
            self.generation[i as usize],
            self.causes(i),
        ])?;
        self.emit_fields(c, i, self.seen_fields(i))
    }
    fn emit_receipt(&self, c: &mut Call, i: u32) -> Check {
        let q = |k| self.receipts.at(i, k);
        let parent = if q(1) == COPY {
            alias(self.known, q(0))
        } else {
            NONE
        };
        let n = self.news[i as usize];
        c.emit([
            alias(self.known, i),
            alias(self.seen, n.fact),
            n.observer,
            n.perspective,
            n.at,
            q(3),
            q(4),
            q(5),
            q(6),
            parent,
            n.depth,
        ])?;
        self.emit_fields(c, n.fact, n.claims & self.perception(n.fact, n.perspective))
    }
}

pub(super) fn project(c: &mut Call) -> Check {
    let mut a = Archive::read(c)?;
    for i in 0..a.facts.n {
        a.fact(i)?
    }
    for i in 0..a.fields.n {
        a.field(i)?
    }
    for i in 0..a.receipts.n {
        a.receive(i)?
    }
    for i in 0..a.facts.n {
        if a.seen_fields(i) != 0 {
            a.seen |= bit(i)
        }
    }
    c.emit([a.seen.count_ones(), a.known.count_ones()])?;
    for i in 0..a.facts.n {
        if a.seen & bit(i) != 0 {
            a.emit_fact(c, i)?
        }
    }
    for i in 0..a.receipts.n {
        if a.known & bit(i) != 0 {
            a.emit_receipt(c, i)?
        }
    }
    Ok(())
}
