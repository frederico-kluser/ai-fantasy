//! Bind the two paths already chosen on device to their original map tables.
//! No alternative routes are searched here.
use super::*;

const HEAD: usize = 22;
const EDGE: usize = 8;

impl Visit<'_> {
    fn check(self) -> Result<()> {
        if self.clock.now != u64::from(self.ledger.at()) || !self.clock.events.is_empty() {
            return Err(SocietyError::Refused(Refusal::Time));
        }
        if self.order == 0 || self.order.checked_add(2).is_none() {
            return Err(RANGE);
        }
        for id in self.order..=self.order + 2 {
            if self.ledger.receipt(id).is_some() {
                return Err(SocietyError::Refused(Refusal::Duplicate));
            }
        }
        let pending = self.ledger.receipts().iter().filter_map(|r| r.claim);
        for claim in pending {
            if claim.pending.is_some() || claim.stage == crate::pickup::Stage::Reserved {
                return Err(SocietyError::Refused(Refusal::Conflict));
            }
        }
        self.ledger.balance(self.actor).ok_or(MISSING)?;
        Ok(())
    }
}

impl AuthoredVillage<'_> {
    fn premise(&self, id: u32) -> Result<Premise> {
        self.layout
            .premises
            .iter()
            .find(|b| b.id == id)
            .copied()
            .ok_or(MISSING)
    }

    pub(super) fn bind(&self, visit: Visit<'_>) -> Result<Link> {
        visit.check()?;
        if let Some(c) = visit.closure
            && !self.layout.routes.iter().any(|r| r.id == c.route)
        {
            return Err(MISSING);
        }
        let resident = self
            .initial
            .people
            .iter()
            .find(|p| p.account.id == visit.actor)
            .ok_or(MISSING)?;
        let post = self
            .initial
            .posts
            .iter()
            .find(|p| p.id == visit.post)
            .ok_or(MISSING)?;
        Ok(Link {
            home: self.premise(resident.home)?.place,
            counter: self.premise(post.building)?,
            seller: post.holder.ok_or(MISSING)?,
        })
    }

    fn position(&self, place: u32) -> Result<[u32; 2]> {
        let site = self
            .layout
            .sites
            .iter()
            .find(|s| s.id == place)
            .ok_or(BAD)?;
        Ok([site.x as u32, site.y as u32])
    }

    fn segment(&self, id: u32, row: &mut Vec<u32>) -> Result<()> {
        let route = self.layout.routes.iter().find(|r| r.id == id).ok_or(BAD)?;
        let seconds = u32::try_from(route.seconds).map_err(|_| RANGE)?;
        row.extend([route.id, route.from, route.to, seconds]);
        row.extend(self.position(route.from)?);
        row.extend(self.position(route.to)?);
        Ok(())
    }

    pub(super) fn frame(&self, v: Visit<'_>, b: Link, paths: &[Itinerary; 2]) -> Result<Vec<u32>> {
        let offer = v.ledger.offer();
        let kind = match b.counter.usage {
            Use::Market => 1,
            Use::Workshop => 2,
            Use::Home { .. } => 0,
        };
        let mut row = vec![
            v.actor,
            offer.seller,
            b.seller,
            kind,
            b.counter.capacity.ok_or(BAD)?,
            b.home,
            b.counter.place,
            offer.place,
            v.ledger.at(),
            offer.opens,
            offer.closes,
            v.seconds,
            offer.price,
            v.access.into(),
            v.shown.into(),
            self.layout.centimetres_per_unit.get(),
            paths[0].routes.len() as u32,
            paths[1].routes.len() as u32,
        ];
        row.extend(
            v.closure
                .map_or([0; 4], |c| [1, c.route, c.from, c.through]),
        );
        for &id in paths[0].routes.iter().chain(&paths[1].routes) {
            self.segment(id, &mut row)?;
        }
        Ok(row)
    }
}

type Row = [u32; 21];

fn identity(w: &[u32], r: &Row) -> Result<Passage> {
    if r[..5] != [w[0], w[1], w[5], w[6], w[8]] || r[14] != w[12] {
        return Err(BAD);
    }
    let counter = match (w[14], r[19], r[20]) {
        (0, 0, 0) => None,
        (1, 1, id) if id == r[3] => Some(id),
        _ => return Err(BAD),
    };
    Ok(Passage {
        actor: r[0],
        point: r[2],
        exit: r[4],
        back: r[10],
        counter,
    })
}

fn timing(w: &[u32], r: &Row) -> Result<()> {
    if r[6] < w[9] || (r[12] != 0 && r[6] != w[9]) || r[8] > w[10] {
        return Err(BAD);
    }
    for (start, seconds, end) in [
        (r[5], r[12], r[6]),
        (r[6], w[11], r[7]),
        (r[7], 1, r[8]),
        (r[8], 1, r[9]),
        (r[4], r[13], r[10]),
    ] {
        if start.checked_add(seconds) != Some(end) {
            return Err(BAD);
        }
    }
    Ok(())
}

// Match the reported interruption to the named edge of a confirmed path.
fn stopped(w: &[u32], r: &Row) -> Result<Option<Stop>> {
    if r[11] == 0 {
        return (r[17..19] == [0, 0]).then_some(None).ok_or(BAD);
    }
    let (at, place, seconds) = (r[18], r[17], r[11]);
    if w[18] != 1 || at < w[20] || at.checked_add(seconds - 1) != Some(w[21]) {
        return Err(BAD);
    }
    let split = HEAD + w[16] as usize * EDGE;
    let (mut t, path) = if at < r[5] {
        (r[4], &w[HEAD..split])
    } else {
        (r[9], &w[split..])
    };
    for edge in path.as_chunks::<EDGE>().0 {
        if edge[..2] == [w[19], place] && t == at {
            return Ok(Some(Stop { place, at, seconds }));
        }
        t = t.checked_add(edge[3]).ok_or(BAD)?;
    }
    Err(BAD)
}

fn bind_paths(r: &Row, paths: &mut [Itinerary; 2]) -> Result<()> {
    let [out, back] = paths;
    if [out.from, out.to, back.from, back.to] != [r[2], r[3], r[3], r[2]] {
        return Err(BAD);
    }
    if out.departure != u64::from(r[4]) || back.departure != 0 {
        return Err(BAD);
    }
    let (a, b) = if r[18] < r[5] { (r[11], 0) } else { (0, r[11]) };
    if out.arrival.checked_add(a.into()) != Some(r[5].into()) {
        return Err(BAD);
    }
    let elapsed = r[10].checked_sub(r[9]).ok_or(BAD)?;
    if back.arrival.checked_add(b.into()) != Some(elapsed.into()) {
        return Err(BAD);
    }
    out.arrival = r[5].into();
    back.departure = r[9].into();
    back.arrival = r[10].into();
    Ok(())
}

pub(super) fn read(
    w: &[u32],
    reply: &[u32],
    mut paths: [Itinerary; 2],
) -> Result<(Journey, Passage)> {
    let (&header, segments) = w.split_first_chunk::<HEAD>().ok_or(BAD)?;
    let counts = [paths[0].routes.len(), paths[1].routes.len()];
    if counts != [header[16] as usize, header[17] as usize] {
        return Err(BAD);
    }
    let (edges, tail) = segments.as_chunks::<EDGE>();
    let ids = paths.iter().flat_map(|path| path.routes.iter().copied());
    if !tail.is_empty() || !edges.iter().map(|e| e[0]).eq(ids) {
        return Err(BAD);
    }
    let r: &Row = reply.try_into().map_err(|_| BAD)?;
    let display = identity(w, r)?;
    timing(w, r)?;
    let stop = stopped(w, r)?;
    bind_paths(r, &mut paths)?;
    let [outbound, inbound] = paths;
    let meeting = Meeting {
        seller: r[1],
        place: r[3],
        start: r[6],
        end: r[7],
    };
    let journey = Journey {
        outbound,
        inbound,
        meeting,
        stop,
        payment: r[8],
        distance_cm: [r[15], r[16]],
        absence: r[13],
        expense: r[14],
        counter_wait: r[12],
    };
    Ok((journey, display))
}
