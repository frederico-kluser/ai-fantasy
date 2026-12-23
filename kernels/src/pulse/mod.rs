//! Five-second compatibility ticks. Rows own separate casts. The whole
//! block cooperates on spatial reads. One lane owns the shared stream and
//! each observer owns its physical and emotional changes.
mod evolve;
mod live;
mod perceive;
mod signal;
use crate::{
    people::People,
    rules::{Call, Check, Fault, Rule, require},
    streams::{Options, Streams},
    weather::Setting,
};
use signal::Signals;

#[derive(Clone, Copy)]
struct Frame {
    all: People,
    mode: u32,
    silent: bool,
    walked: u32,
    interested: u32,
    lying: u32,
}
impl Frame {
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
                options: &options,
                rng: &mut rng,
            }
            .run(c)
        } else {
            Ok(())
        };
        frame.finish(pending)?;
        if frame.mode & 2 != 0 {
            frame.apply_readings()
        }
    }
    if r.lane == 0 {
        rng.publish(c, first);
        for id in 0..frame.all.n {
            live::profile(c, frame.all.actor(id), frame.all.n)?;
        }
    }
    Ok(())
}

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
