//! Validate identity, chronology and conservation before publishing either book.
//! Gesture correctness, learning, inactivity and eligibility belong to the GPU.
use super::*;

const NONE: u32 = u32::MAX;
const RANGE: SocietyError = SocietyError::Refused(Refusal::Range);

pub(super) fn now(book: &Book) -> Result<u32> {
    book.journal()
        .latest()
        .clock
        .now
        .try_into()
        .map_err(|_| RANGE)
}

fn recall_error(error: MemoryError) -> SocietyError {
    match error {
        MemoryError::Device(inner) => inner,
        MemoryError::Scope => SocietyError::Refused(Refusal::Conflict),
        MemoryError::Format => SocietyError::Refused(Refusal::Invalid),
    }
}

fn check(valid: bool) -> Result<()> {
    if valid { Ok(()) } else { Err(BAD) }
}

impl Practice {
    pub(super) fn enrolled(request: [u32; 8], words: &[u32]) -> Result<Self> {
        let state: [u32; 18] = words.try_into().map_err(|_| BAD)?;
        check(state[..6] == request[1..7] && state[6..16] == [0; 10])?;
        check(state[16..] == [request[7], 0])?;
        Ok(Self(state))
    }

    pub(super) fn lesson(
        &self,
        gpu: &LocalGpu,
        lesson: &Lesson<'_>,
        block: u32,
    ) -> Result<Vec<u32>> {
        let cue = CueV1 {
            as_of: now(lesson.book)?,
            topic: Topic::Work,
            commitment: Some(REPAIR),
            place: Some(self.0[2]),
            person: None,
            limit: 8,
        };
        let recall = lesson
            .memory
            .inspect(gpu, lesson.book, cue, block)
            .map_err(recall_error)?;
        let row = recall
            .rows
            .iter()
            .find(|r| r.episode == lesson.episode)
            .ok_or(SocietyError::Refused(Refusal::Missing))?;
        let scope = [
            cue.as_of,
            lesson.book.evidence(None),
            lesson.memory.recipient(),
        ];
        Ok(self.evidence(scope, row, lesson.understood))
    }

    pub(super) fn evidence(
        &self,
        scope: [u32; 3],
        row: &Remembered,
        gestures: [u32; 2],
    ) -> Vec<u32> {
        let mut request = vec![1];
        request.extend(self.0);
        request.extend(scope);
        request.extend([
            row.episode,
            row.received,
            row.topic as u32,
            row.commitment.unwrap_or(NONE),
            row.place.unwrap_or(NONE),
            u32::from(row.direct),
            row.source.unwrap_or(NONE),
        ]);
        request.extend(gestures);
        request
    }

    fn confirm_scope(&self, request: &[u32]) -> Result<()> {
        check(request.len() == 31 && request[20..22] == [self.0[1], self.0[0]])?;
        check(request[22] <= 68 && request[23] <= request[19])?;
        check(request[24..28] == [Topic::Work as u32, REPAIR, self.0[2], 1])?;
        check(request[28] != NONE && request[28] != self.0[0])
    }

    pub(super) fn confirm(&mut self, request: &[u32], words: &[u32]) -> Result<()> {
        let next: [u32; 18] = words.try_into().map_err(|_| BAD)?;
        self.confirm_scope(request)?;
        check(next[..5] == self.0[..5] && next[11..13] == self.0[11..13])?;
        check(next[5..7] == [request[19], request[22]] && next[7..9] == request[29..])?;
        check(next[5] >= self.0[5] && next[6] > self.0[6])?;
        check(next[13] <= 10000 && next[14..] == self.0[14..])?;
        check(self.0[6] == 0 || next[13] == self.0[13])?;
        check(next[10] == self.0[10])?;
        if self.0[7..9] == next[7..9] {
            check(next[9] == self.0[9])?;
        } else {
            check(next[9] == 0)?;
        }
        self.0 = next;
        Ok(())
    }

    pub(super) fn request(
        &self,
        station: Workshop,
        offer: Offer,
        action: Option<Action>,
    ) -> Result<Vec<u32>> {
        let mut request = vec![if action.is_some() { 3 } else { 2 }];
        request.extend(self.0);
        let w = offer.window;
        let closed = u32::try_from(station.closed_at).map_err(|_| RANGE)?;
        request.extend([
            offer.activity as u32,
            w.from,
            w.until,
            w.free_at,
            u32::from(w.access),
            station.revision,
            closed,
            station.food.place,
            station.inputs,
        ]);
        request.extend(action.map_or([0, 0], |a| [a.id, a.feedback]));
        Ok(request)
    }

    pub(super) fn read(&self, station: Workshop, offer: Offer, words: &[u32]) -> Result<Review> {
        let row: [u32; 11] = words.try_into().map_err(|_| BAD)?;
        check(row[..3] == self.0[..3] && row[2] == station.food.place)?;
        check(row[3..6] == [offer.window.from, offer.activity as u32, station.revision])?;
        check(row[3] >= self.0[5] && row[5] >= self.0[16])?;
        check(row[8] <= 10000 && row[9] <= 10000)?;
        check(matches!(
            (offer.activity, row[10]),
            (Activity::Train, 20) | (Activity::Repair, 300)
        ))?;
        let review = Review {
            knowledge: self.knowledge(row[6])?,
            status: status(row[7])?,
            dexterity: row[8],
            precision: row[9],
            seconds: row[10],
        };
        if review.status == Status::Ready {
            self.check_grant(station, offer, review)?;
        }
        Ok(review)
    }

    // A positive reply must fit the original resources. Only the device
    // decides which obstacle to report when several requirements fail.
    fn check_grant(&self, station: Workshop, offer: Offer, review: Review) -> Result<()> {
        let window = offer.window;
        check(review.knowledge != Knowledge::Unknown)?;
        check(offer.activity == Activity::Train || review.knowledge == Knowledge::Qualified)?;
        check(window.access && self.0[4] == 1 && station.inputs > 0)?;
        check(window.from >= window.free_at)?;
        check((u64::from(self.0[12])..=u64::from(window.from)).contains(&station.closed_at))?;
        check(window.from.checked_add(review.seconds).ok_or(BAD)? <= window.until)
    }

    fn knowledge(&self, code: u32) -> Result<Knowledge> {
        match (code, self.0[6], self.0[9]) {
            (0, 0, 0) => Ok(Knowledge::Unknown),
            (1, 1.., 0) => Ok(Knowledge::Studied),
            (2, 1.., 1..) => Ok(Knowledge::Qualified),
            _ => Err(BAD),
        }
    }

    fn posted(
        &self,
        next: &[u32; 18],
        action: Action,
        review: Review,
        correct: bool,
    ) -> Result<()> {
        let end = action
            .offer
            .window
            .from
            .checked_add(review.seconds)
            .ok_or(BAD)?;
        check(end <= action.offer.window.until && next[5] == end)?;
        check(next[..5] == self.0[..5] && next[6..9] == self.0[6..9])?;
        check(next[11..13] == [action.id, end] && action.id > self.0[11])?;
        check(next[13] <= 10000 && self.0[17].checked_add(review.seconds) == Some(next[17]))?;
        let training = action.offer.activity == Activity::Train;
        check(self.0[14].checked_add(u32::from(training)) == Some(next[14]))?;
        check(self.0[15].checked_add(u32::from(!training)) == Some(next[15]))?;
        if training && correct {
            return check(next[9..11] == [action.id, end]);
        }
        check(training || (correct && self.credential().is_some()))?;
        check(next[9..11] == self.0[9..11])
    }

    pub(super) fn accept(
        &mut self,
        station: &mut Workshop,
        action: Action,
        words: &[u32],
    ) -> Result<Receipt> {
        check(words.len() == 31)?;
        let review = self.read(*station, action.offer, &words[..11])?;
        check(review.status == Status::Ready && words[30] <= 1)?;
        check(action.feedback <= 10000)?;
        let correct = words[30] == 1;
        let next: [u32; 18] = words[11..29].try_into().map_err(|_| BAD)?;
        self.posted(&next, action, review, correct)?;
        check(station.revision.checked_add(1) == Some(next[16]))?;
        check(station.inputs.checked_sub(1) == Some(words[29]))?;
        station.revision = next[16];
        station.closed_at = next[5].into();
        station.inputs = words[29];
        self.0 = next;
        Ok(Receipt {
            id: action.id,
            activity: action.offer.activity,
            end: next[5],
            correct,
            before: review.dexterity,
            after: next[13],
            precision: review.precision,
        })
    }
}

fn status(code: u32) -> Result<Status> {
    match code {
        0 => Ok(Status::Ready),
        1 => Ok(Status::NoTheory),
        2 => Ok(Status::Untrained),
        3 => Ok(Status::Busy),
        4 => Ok(Status::NoTool),
        5 => Ok(Status::NoMaterial),
        6 => Ok(Status::TooShort),
        _ => Err(BAD),
    }
}
