//! Structural links, charged units and chronology. The device alone ranks people.
use super::*;

fn check(ok: bool) -> Result<()> {
    if ok { Ok(()) } else { Err(BAD) }
}

fn optional(flag: u32, id: u32) -> Result<Option<u32>> {
    match (flag, id) {
        (0, 0) => Ok(None),
        (1, _) => Ok(Some(id)),
        _ => Err(BAD),
    }
}

const REASONS: [Reason; 13] = [
    Reason::Closed,
    Reason::Hungry,
    Reason::Reserved,
    Reason::Skill,
    Reason::Busy,
    Reason::Late,
    Reason::Return,
    Reason::Materials,
    Reason::Funds,
    Reason::Fixed,
    Reason::Applied,
    Reason::Worked,
    Reason::Denied,
];

struct Screen {
    from: u32,
    until: u32,
    call: u32,
    begin: u32,
    end: u32,
    place: u32,
    applicants: u32,
    selected: Option<u32>,
    holder: Option<u32>,
    admitted: bool,
}

impl Screen {
    fn read(book: &Schedule, offer: Offer, opening: Opening, header: &[u32; 15]) -> Result<Self> {
        let [from, until, call, begin, end, release] = header[..6].try_into().map_err(|_| BAD)?;
        let [applicants, chosen, actor, granted, live, holder] =
            header[6..12].try_into().map_err(|_| BAD)?;
        let [index, building, place] = header[12..].try_into().map_err(|_| BAD)?;
        check(
            (building, index, place) == (opening.building, offer.index, book.station.food.place),
        )?;
        check(offer.day.checked_add(opening.from) == Some(from))?;
        check(offer.day.checked_add(opening.until) == Some(until))?;
        check(from.checked_add(offer.call_after) == Some(call))?;
        check(call.checked_add(1) == Some(begin))?;
        check(begin.checked_add(book.values.seconds_per_portion) == Some(end) && end <= until)?;
        check(u64::from(from) >= book.clock.now && release == u32::from(offer.release))?;
        let selected = optional(chosen, actor)?;
        let holder = optional(live, holder)?;
        check((applicants != 0) == selected.is_some())?;
        check(granted == u32::from(selected.is_some() && offer.access))?;
        let prior = book.holder.filter(|_| !offer.release);
        check(!offer.release || book.holder.is_some())?;
        check(selected.is_none() || prior.is_none() || selected == prior)?;
        check(holder == selected.filter(|_| granted == 1).or(prior))?;
        Ok(Self {
            from,
            until,
            call,
            begin,
            end,
            place,
            applicants,
            selected,
            holder,
            admitted: granted == 1,
        })
    }

    fn event(&self) -> Option<Event> {
        self.selected.filter(|_| self.admitted).map(|actor| Event {
            id: self.until.into(),
            actor,
            phase: WORK_PHASE,
            resource: self.place,
            priority: 0,
            start: self.begin.into(),
            due: self.end.into(),
        })
    }

    fn meeting(&self, actor: u32, row: &[u32; 14]) -> Result<Option<Meeting>> {
        let other = optional(row[6], row[7])?;
        check(other.is_some() == (self.applicants > 1))?;
        let Some(person) = other else {
            check(row[8] == 0)?;
            return Ok(None);
        };
        check(actor != person && row[8] == self.call)?;
        check(self.selected == Some(actor) || self.selected == Some(person))?;
        Ok(Some(Meeting {
            person,
            at: self.call,
        }))
    }

    fn exit(&self, reason: Reason) -> u32 {
        if reason == Reason::Worked {
            self.end
        } else {
            self.begin
        }
    }

    fn trip(
        &self,
        entry: Resident,
        road: &Path,
        reason: Reason,
        row: &[u32; 14],
    ) -> Result<Option<Trip>> {
        if !matches!(reason, Reason::Applied | Reason::Worked | Reason::Denied) {
            check(row[2..9] == [0; 7])?;
            return Ok(None);
        }
        let [depart, arrive, exit, back]: [u32; 4] = row[2..6].try_into().map_err(|_| BAD)?;
        check(depart >= self.from && depart >= entry.calendar.free.from)?;
        check(depart.checked_add(road.out) == Some(arrive) && arrive <= self.call)?;
        check(exit == self.exit(reason))?;
        check(exit.checked_add(road.back) == Some(back))?;
        check(back <= self.until && back <= entry.calendar.free.until)?;
        let place = entry.place;
        Ok(Some(Trip {
            outbound: Itinerary {
                from: place,
                to: self.place,
                departure: depart.into(),
                arrival: arrive.into(),
                routes: road.outbound.clone(),
            },
            returning: Itinerary {
                from: self.place,
                to: place,
                departure: exit.into(),
                arrival: back.into(),
                routes: road.returning.clone(),
            },
            meeting: self.meeting(entry.account.id, row)?,
        }))
    }

    fn decision(&self, book: &Schedule, row: &[u32; 14]) -> Result<Decision> {
        let before = *book
            .people
            .iter()
            .find(|p| p.account.id == row[0])
            .ok_or(BAD)?;
        let road = book.roads.get(&before.place).ok_or(BAD)?;
        let reason = *REASONS.get(row[1] as usize).ok_or(BAD)?;
        check(row[11..] == [before.account.cash, before.calendar.debt, before.skill])?;
        let hunger = Need {
            points: row[9],
            remainder: row[10],
        };
        check(hunger.remainder < 3600 && hunger.points <= 10000)?;
        check(hunger.points < 10000 || hunger.remainder == 0)?;
        let selected = self.selected == Some(row[0]);
        check(selected == matches!(reason, Reason::Worked | Reason::Denied))?;
        check((reason == Reason::Worked) == (selected && self.admitted))?;
        let trip = self.trip(before, road, reason, row)?;
        Ok(Decision {
            before,
            reason,
            trip,
            hunger,
        })
    }

    fn census(&self, book: &Schedule, rows: &[u32]) -> Result<Vec<Decision>> {
        check(rows.len() == book.people.len() * 14)?;
        let decisions = rows
            .as_chunks::<14>()
            .0
            .iter()
            .map(|row| self.decision(book, row))
            .collect::<Result<Vec<_>>>()?;
        check(
            decisions
                .windows(2)
                .all(|p| p[0].before.account.id < p[1].before.account.id),
        )?;
        let present = decisions
            .iter()
            .filter(|p| p.trip.is_some())
            .collect::<Vec<_>>();
        check(present.len() == self.applicants as usize)?;
        check(
            self.selected
                .is_none_or(|id| present.iter().any(|p| p.before.account.id == id)),
        )?;
        for person in &present {
            if let Some(other) = person.trip.as_ref().and_then(|t| t.meeting) {
                check(present.iter().any(|p| p.before.account.id == other.person))?;
            }
        }
        Ok(decisions)
    }
}

impl Report {
    // Bind each claimed application to the published terms and registered
    // positions. The reader never generates applicants or selects a winner.
    fn verify_applications(&self) -> Result<()> {
        let reserved = self.previous.filter(|_| !self.offer.release);
        for entry in &self.decisions {
            check((entry.reason == Reason::Closed) != self.offer.available)?;
            if entry.trip.is_some() {
                check(!entry.before.fixed && entry.before.skill >= self.offer.minimum_skill)?;
                check(reserved.is_none_or(|id| id == entry.before.account.id))?;
            }
        }
        Ok(())
    }
}

impl Schedule {
    pub(super) fn decode(&self, offer: Offer, words: &[u32]) -> Result<Receipt> {
        let (header, rows) = words.split_first_chunk::<15>().ok_or(BAD)?;
        let opening = self.slot(offer)?;
        let screen = Screen::read(self, offer, opening, header)?;
        let report = Report {
            offer,
            opening,
            before: self.station,
            previous: self.holder,
            call: screen.call,
            applicants: screen.applicants,
            selected: screen.selected,
            holder: screen.holder,
            decisions: screen.census(self, rows)?,
            grant: None,
            production: None,
        };
        report.verify_applications()?;
        Ok(Receipt {
            report,
            event: screen.event(),
            until: screen.until,
        })
    }
}
