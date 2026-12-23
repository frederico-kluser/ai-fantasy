//! The teacher may transmit a mistake. Witnesses receive only gestures
//! overlapping their own attention window.
use super::*;
use note::Part;
struct Gesture {
    p: usize,
    at: u32,
    index: u32,
    observed: u32,
    understood: u32,
    quality: u32,
    meeting: u32,
    alias: u32,
}
struct Window {
    p: usize,
    meeting: u32,
    from: u32,
    k: u32,
}
impl Workshop {
    #[inline(never)]
    fn expose(&mut self, c: &mut Call, e: Event, g: Gesture) -> Check {
        let m = e.method()?;
        let via = match e.kind() {
            0 => 0,
            1 => 2,
            6 => 3,
            _ => 1,
        };
        let by = if via == 0 { NONE } else { e.get(2) };
        let expires = self.expires(g.p, m, g.at)?;
        let part = Part {
            source: e.id(),
            understood: g.understood,
            expires,
            via,
        };
        let mut n = self.recall(g.p, m, g.at);
        n.add(g.index, part);
        self.save(&n)?;
        if self.focused(g.p, m) {
            c.emit([
                0,
                e.id(),
                via,
                by,
                g.at,
                e.at(),
                g.index,
                g.observed,
                g.understood,
                g.quality,
                g.meeting,
                g.alias,
                expires,
            ])?
        }
        Ok(())
    }
    #[cfg(feature = "milling")]
    pub(super) fn idea(&mut self, c: &mut Call, e: Event, m: Method) -> Check {
        for i in 0..m.n() {
            let value = e.get(6 + i);
            self.expose(
                c,
                e,
                Gesture {
                    p: e.p,
                    at: e.at(),
                    index: i + 1,
                    observed: value,
                    understood: value,
                    quality: 10000,
                    meeting: NONE,
                    alias: NONE,
                },
            )?
        }
        Ok(())
    }
    pub(super) fn study(&mut self, c: &mut Call, e: Event) -> Check<Receipt> {
        let t = self.manuals;
        let mut rows = (0..t.n).filter(|&i| t.at(i, 0) == e.get(2) && t.at(i, 1) == e.get(5));
        let i = rows.next().ok_or(Fault::Missing)?;
        require(
            rows.next().is_none() && self.seen & (1 << i) == 0,
            Fault::Missing,
        )?;
        require(
            t.at(i, 2) == e.at() && t.at(i, 3) == 1 && t.at(i, 4) == e.get(4),
            Fault::Missing,
        )?;
        require(t.at(i, 5) == e.get(6) && t.at(i, 6) > 0, Fault::Missing)?;
        self.seen |= 1 << i;
        self.expose(
            c,
            e,
            Gesture {
                p: e.p,
                at: e.at(),
                index: e.get(6),
                observed: t.at(i, 6),
                understood: e.get(7),
                quality: e.get(8),
                meeting: NONE,
                alias: e.get(5),
            },
        )?;
        self.until[e.p] = e.at();
        Ok(e.receipt(0))
    }
    fn window(&self, e: Event, k: u32, from: u32) -> Option<Window> {
        let p = self.person(e.get(k)).ok()?;
        let t = self.meetings;
        let meeting = (0..t.n).find(|&i| t.at(i, 0) == e.get(k + 1))?;
        let required = (1 << e.p) | (1 << p);
        let present = self.active & t.at(meeting, 3);
        (present & required == required).then_some(Window {
            p,
            meeting,
            from,
            k,
        })
    }
    fn gesture(&self, w: &Window, e: Event, n: &Note, j: u32) -> Check<Option<Gesture>> {
        let index = e.get(j);
        let seconds = e.method()?.value(1);
        let at = w.from + seconds * index;
        let start = at - seconds;
        let t = self.meetings;
        let actual = &n.parts[index as usize - 1];
        if actual.source == 0 || start < self.until[w.p] {
            return Ok(None);
        }
        if t.at(w.meeting, 1) > start || t.at(w.meeting, 2) < at {
            return Ok(None);
        }
        Ok(Some(Gesture {
            p: w.p,
            at,
            index,
            observed: actual.understood,
            understood: e.get(j + 1),
            quality: e.get(w.k + 2),
            meeting: e.get(w.k + 1),
            alias: NONE,
        }))
    }
    #[inline(never)]
    fn transmit(&mut self, c: &mut Call, e: Event, w: Window, n: &Note) -> Check<u32> {
        let mut heard = 0;
        let copies = e.get(w.k + 3);
        for index in 1..=e.method()?.n() {
            let Some(i) = (0..copies).find(|&i| e.get(w.k + 4 + 2 * i) == index) else {
                continue;
            };
            if let Some(g) = self.gesture(&w, e, n, w.k + 4 + 2 * i)? {
                self.expose(c, e, g)?;
                heard = 1 << w.p
            }
        }
        if heard != 0 {
            self.until[w.p] = e.at()
        }
        Ok(heard)
    }
    pub(super) fn watch(&mut self, c: &mut Call, e: Event, from: u32, n: &Note) -> Check<u32> {
        let mut audience = 0;
        let mut k = 7;
        while k < e.len() {
            if let Some(w) = self.window(e, k, from) {
                audience |= self.transmit(c, e, w, n)?
            }
            k += 4 + 2 * e.get(k + 3)
        }
        Ok(audience)
    }
    pub(super) fn teach(&mut self, c: &mut Call, e: Event, from: u32) -> Check<Receipt> {
        let m = e.method()?;
        let n = self.recall(e.p, m, e.at());
        if self.status(&n, m, e.at()) != 2 || n.dex < 3000 {
            return Ok(e.receipt(5));
        }
        let Some(w) = self.window(e, 5, from) else {
            return Ok(e.receipt(2));
        };
        if self.meetings.at(w.meeting, 1) > from || self.meetings.at(w.meeting, 2) < e.at() {
            return Ok(e.receipt(2));
        }
        if self.until[w.p] > from {
            return Ok(e.receipt(3));
        }
        let audience = self.transmit(c, e, w, &n)?;
        self.until[e.p] = e.at();
        Ok(Receipt([e.id(), 0, m.duration(), 0, 0, NONE, audience]))
    }
}
