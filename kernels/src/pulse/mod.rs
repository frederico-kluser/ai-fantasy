//! Five-second compatibility ticks. Rows own separate casts. The whole
//! block cooperates on spatial reads. One lane owns the shared stream and
//! each observer owns its physical and emotional changes.
#[cfg(feature = "pulse")]
mod evolve;
mod live;
mod perceive;
mod signal;
use crate::{
    people::People,
    rules::{Call, Check, Fault},
};
#[cfg(feature = "pulse")]
use crate::{
    rules::{Rule, require},
    streams::{Options, Streams},
    weather::Setting,
};
use signal::Signals;

#[derive(Clone, Copy)]
struct Frame {
    all: People,
    live: u32,
    mode: u32,
    silent: bool,
    walked: u32,
    interested: u32,
    lying: u32,
}
impl Frame {
    #[cfg(feature = "pulse")]
    fn read(c: &mut Call, stage: Setting) -> Check<(Self, u32, u32)> {
        let start = c.next()?;
        let mode = c.range(1, 3)?;
        let count = c.range(1, 8)?;
        require(start.checked_add(count).is_some(), Fault::Time)?;
        let silent = c.range(0, 1)? != 0;
        let (walked, interested, lying) = (c.next()?, c.next()?, c.next()?);
        let all = People::read(c, stage.g)?;
        require((walked | interested | lying) < (1 << all.n), Fault::Range)?;
        Ok((
            Self {
                all,
                live: (1 << all.n) - 1,
                mode,
                silent,
                walked,
                interested,
                lying,
            },
            start,
            count,
        ))
    }

    /// All lanes see the same stop condition before another barrier.
    fn finish(self, result: Check) -> Check {
        let r = self.all.r;
        let at = self.scratch(0);
        if r.lane == 0 {
            r.put(at, result.err().map_or(0, |e| e as u32))
        }
        r.sync();
        let code = r.get(at);
        r.sync();
        if let Some(error) = Fault::decode(code) {
            Err(error)
        } else {
            Ok(())
        }
    }
}

impl Frame {
    fn here(self, id: u32) -> bool {
        id < self.all.n && self.live & (1 << id) != 0
    }
    fn tick(
        self,
        c: &mut Call,
        now: crate::weather::Now,
        time: u32,
        draws: (&crate::streams::Options, &mut crate::streams::Streams),
    ) -> Check {
        let r = c.team();
        let frame = self;
        let (options, rng) = draws;
        if frame.mode & 1 != 0 {
            live::tick(frame, now)
        }
        r.sync();
        if frame.mode & 2 != 0 {
            frame.prepare(now)
        }
        let pending = if r.lane == 0 {
            Signals {
                time,
                frame,
                now,
                options,
                rng,
            }
            .run(c)
        } else {
            Ok(())
        };
        frame.finish(pending)?;
        if frame.mode & 2 != 0 {
            frame.apply_readings()
        }
        Ok(())
    }
}
#[cfg(feature = "pulse")]
fn simulate(c: &mut Call) -> Check {
    let stage = Setting::read(c)?;
    let (frame, start, count) = Frame::read(c, stage)?;
    let mut rng = Streams::read(c)?;
    let mut options = Options::read(c)?;
    options.index_signals(c.team(), rng.seq);
    let first = c.reserve(33)?;
    let r = c.team();
    for time in start..start + count {
        let now = stage.at(time);
        frame.tick(c, now, time, (&options, &mut rng))?;
    }
    if r.lane == 0 {
        rng.publish(c, first);
        for id in 0..frame.all.n {
            live::profile(c, frame.all.actor(id), frame.all.n)?;
        }
    }
    Ok(())
}

#[cfg(feature = "pulse")]
pub(crate) fn apply(op: Rule, c: &mut Call) -> Check {
    match op {
        Rule::Pulse => simulate(c),
        Rule::Personality => {
            if c.team().lane == 0 {
                evolve::run(c)
            } else {
                Ok(())
            }
        }
        _ => Err(Fault::Unknown),
    }
}

#[cfg(feature = "march")]
pub(crate) fn advance(c: &mut Call, b: &mut crate::scene::Theatre, walked: u32) -> Check {
    let s = b.state;
    let frame = Frame {
        all: s.people,
        live: s.live,
        mode: 3,
        walked,
        silent: c.range(0, 1)? == 1,
        interested: c.range(0, 255)?,
        lying: c.range(0, 255)?,
    };
    let at = c.reserve(33)?;
    b.options.index_signals(c.team(), b.streams.seq);
    frame.tick(c, s.now, s.turns.tick, (&b.options, &mut b.streams))?;
    if c.team().lane == 0 {
        b.streams.publish(c, at)
    }
    Ok(())
}
