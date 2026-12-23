//! Join the active and offstage groups of a confirmed scene. The two
//! source pages remain immutable. Stable IDs own their entire memory,
//! evidence and relationship records, even after leaving mid-scene.
use crate::{
    device::Row,
    frame::{ACTOR, BANDS, Cast, DEBTS, FACTS, Scene, WALKERS, WIDTHS},
    rules::{Call, Check, Fault, require},
    tape::{Span, Tape},
};
use hermeneutic_schema::batch::{FENCE, Mode};

// Earlier pages are reserved for people, indices and memory marks.
const ROOT: u32 = Mode::Interval.workspace() as u32 + 16384;
const ROOM: u32 = Mode::Interval.inputs() as u32;
const _: () = assert!(ROOT + ROOM + 2 <= (Mode::Interval.stride() - FENCE) as u32);

struct Groups<'a> {
    present: &'a Cast,
    outside: &'a Cast,
}
fn owner(t: Span, r: Row, mask: u32) -> Check<u32> {
    let id = t.get(r, 0);
    require(id < 8 && mask & (1 << id) != 0, Fault::Conflict)?;
    Ok(id)
}
impl Groups<'_> {
    fn assemble(&self, w: &mut Tape) -> Check {
        let present = self.present.mask;
        let outside = self.outside.mask;
        require(present & outside == 0, Fault::Conflict)?;
        let joined = present | outside;
        require(joined > 0 && joined & (joined + 1) == 0, Fault::Missing)?;
        w.emit([joined, joined.count_ones()])?;
        for id in 0..joined.count_ones() {
            let cast = if present & (1 << id) != 0 {
                self.present
            } else {
                self.outside
            };
            let record = cast.actor(id)?;
            require(record.n == ACTOR, Fault::Invalid)?;
            w.copy(record)?
        }
        for (i, width) in WIDTHS.into_iter().enumerate() {
            if matches!(i, FACTS | DEBTS | BANDS | WALKERS) {
                require(self.outside.tables[i].n == 1, Fault::Invalid)?;
                w.copy(self.present.tables[i])?
            } else {
                self.combine(w, i, width)?
            }
        }
        Ok(())
    }
    fn combine(&self, w: &mut Tape, i: usize, width: u32) -> Check {
        let mut live = self.present.tables[i].rows(width).peekable();
        let mut away = self.outside.tables[i].rows(width).peekable();
        let mut previous = 0;
        w.put(self.present.tables[i].get(w.r, 0) + self.outside.tables[i].get(w.r, 0))?;
        while live.peek().is_some() || away.peek().is_some() {
            let left = live
                .peek()
                .map(|&x| owner(x, w.r, self.present.mask))
                .transpose()?
                .unwrap_or(8);
            let right = away
                .peek()
                .map(|&x| owner(x, w.r, self.outside.mask))
                .transpose()?
                .unwrap_or(8);
            let id = left.min(right);
            require(id >= previous, Fault::Conflict)?;
            let t = if left < right {
                live.next()
            } else {
                away.next()
            };
            w.copy(t.ok_or(Fault::Invalid)?)?;
            previous = id
        }
        Ok(())
    }
}

#[inline(never)]
fn merge(mut src: Tape, r: Row) -> Check<u32> {
    let mut w = Span::new(ROOT + 2, ROOM).read(r);
    let seed = src.word()?;
    let s = Scene::read(src.sized()?.read(r))?;
    let other = src.sized()?;
    w.emit([seed, s.cast.mask])?;
    w.copy(s.head())?;
    if other.n == 0 {
        s.cast.write(&mut w)?
    } else {
        let mut t = other.read(r);
        let outside = Cast::read(&mut t)?;
        t.close()?;
        Groups {
            present: &s.cast,
            outside: &outside,
        }
        .assemble(&mut w)?
    }
    w.put(src.word()?)?;
    w.copy(src.table(1)?)?;
    src.close()?;
    Ok(w.at - ROOT - 2)
}

pub(super) fn normalize(c: &mut Call) -> Check {
    let r = c.team();
    if r.lane == 0 {
        let result = merge(c.interval_source().read(r), r);
        r.put(ROOT, result.err().map_or(0, |x| x as u32));
        r.put(ROOT + 1, result.unwrap_or(0))
    }
    r.sync();
    if let Some(e) = Fault::decode(r.get(ROOT)) {
        return Err(e);
    }
    c.normalized(Span::new(ROOT + 2, r.get(ROOT + 1)))
}
