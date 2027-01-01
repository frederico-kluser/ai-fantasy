// Same public consumer for physical execution and the recorded transport.
use hermeneutic_core::{LocalGpu, chronicle::Chronicle};
use std::{io, time::Instant};

#[path = "../check_market/market.rs"]
mod market;
#[path = "observations.rs"]
mod observations;
#[path = "walk.rs"]
mod walk;

struct Game<'a> {
    gpu: &'a LocalGpu,
    width: u32,
}

fn invalid(error: impl std::fmt::Debug) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, format!("{error:?}"))
}

fn measure<T>(run: impl FnOnce() -> io::Result<T>) -> io::Result<(T, u128)> {
    let start = Instant::now();
    let value = run()?;
    Ok((value, start.elapsed().as_nanos()))
}

fn saved(world: &Chronicle) -> io::Result<Vec<u8>> {
    let mut output = Vec::new();
    world.save(&mut output).map_err(invalid)?;
    Ok(output)
}

impl Game<'_> {
    fn village(&self, input: Option<&[u8]>) -> io::Result<Chronicle> {
        let world = match input {
            None => Chronicle::run(self.gpu, 91, 15, self.width),
            Some(bytes) => Chronicle::reopen(self.gpu, bytes, self.width),
        }
        .map_err(invalid)?;
        if world.day() != 15 || world.journal().latest().clock.seed != 91 {
            return Err(invalid("unexpected village"));
        }
        Ok(world)
    }
}

fn check(world: &Chronicle, cursor: u64, pending: &[u64]) {
    let clock = &world.journal().latest().clock;
    assert_eq!(world.population(), 100);
    assert_eq!(clock.now, u64::from(world.day()) * 86_400);
    assert_eq!(clock.cursor, cursor);
    assert!(
        clock
            .events
            .iter()
            .map(|e| e.id)
            .eq(pending.iter().copied())
    );
    let records = world.journal().records();
    let resolved = records.iter().flat_map(|r| &r.tick.resolved);
    assert!(resolved.clone().all(|r| r.granted));
    let events = [5, 9, 10, 11, 15, 20, 23];
    assert!(
        resolved
            .map(|r| r.event.id)
            .eq(events.into_iter().take(cursor as usize))
    );
}

// The village totals count only creation/replay and continuation. The walk
// has its own journal. Wall time also covers reading, slow consumers,
// assertions and output through queries.csv, before writing phases.csv.
fn phases(times: [u128; 4], total: u128) -> String {
    let [first, pause, close, next] = times;
    let month = first + next;
    format!(
        "phase,ns\nvillage15,{first}\nwalk_pause,{pause}\nwalk_close,{close}\n\
         village30,{next}\ntotal15,{first}\ntotal30,{month}\ntotal,{total}\n"
    )
}

pub(super) fn play(
    gpu: &LocalGpu,
    width: u32,
    input: Option<(&[u8], &[u8])>,
    mut save: impl FnMut(&str, &[u8]) -> io::Result<()>,
) -> io::Result<()> {
    let start = Instant::now();
    let game = Game { gpu, width };
    let mut queries = String::from("day,mode,reader,lookup_ns,elapsed_ns\n");
    let (origin, first) = measure(|| game.village(input.map(|p| p.0)))?;
    check(&origin, 5, &[20, 23, 31]);
    market::observe(&origin);
    let cut = saved(&origin)?;
    let (mut walk, pause) = measure(|| game.pause(&origin, input.map(|p| p.1)))?;
    let pending = walk::saved(&walk)?;
    if input.is_some_and(|pair| pair != (&cut[..], &pending[..])) {
        return Err(invalid("noncanonical checkpoint"));
    }
    save("cut.hcf", &cut)?;
    save("walk.hcw", &pending)?;
    observations::read(&origin, &mut queries);
    save("day15.txt", &observations::transcript(&origin))?;
    let (closed, close) = measure(|| game.close(&mut walk))?;
    save("closed.hcw", &closed)?;
    let mut month = origin.clone();
    let ((), next) = measure(|| month.advance(gpu, 30, width).map_err(invalid))?;
    check(&month, 7, &[31]);
    market::settled(&month);
    observations::read(&month, &mut queries);
    assert!(month.fork(15).map_err(invalid)? == origin);
    assert!(saved(&origin)? == cut);
    save("month.hcf", &saved(&month)?)?;
    save("day30.txt", &observations::transcript(&month))?;
    save("queries.csv", queries.as_bytes())?;
    let times = phases([first, pause, close, next], start.elapsed().as_nanos());
    save("phases.csv", times.as_bytes())
}
