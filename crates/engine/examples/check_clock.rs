//! Hardware-only checks of event ordering, pause, resumption and clock limits.
use hermeneutic_core::{
    Error, LocalGpu, Refusal,
    clock::{Clock, ClockError, Event, Tick},
};

#[path = "check_clock/batch.rs"]
mod batch;

const ZERO: [u32; 4] = [1713891541, 3781805453, 3159862348, 2600524760];

fn event(id: u64, actor: u32, priority: u32) -> Event {
    Event {
        id,
        actor,
        priority,
        start: 10,
        due: 20,
        resource: 1,
        phase: 1,
    }
}

fn clock(events: Vec<Event>) -> Clock {
    Clock {
        now: 0,
        seed: 0,
        cursor: 0,
        events,
    }
}

fn contest() -> Clock {
    // id, actor, priority, resource, phase, due
    let input = [
        (1, 1, 9, 1, 1, 21),
        (2, 1, 9, 1, 2, 20),
        (3, 1, 9, 2, 1, 20),
        (4, 1, 1, 1, 1, 20),
        (5, 3, 2, 1, 1, 20),
        (7, 2, 2, 1, 1, 20),
        (6, 2, 2, 1, 1, 20),
        (8, 4, 1, 0, 1, 20),
        (9, 3, 1, 0, 1, 20),
    ];
    clock(
        input
            .map(|(id, actor, priority, resource, phase, due)| Event {
                resource,
                phase,
                due,
                ..event(id, actor, priority)
            })
            .into(),
    )
}

fn ordering(gpu: &LocalGpu, block: u32) -> Result<Tick, ClockError> {
    let mut input = contest();
    let first = gpu.advance_clock(&input, 21, block)?;
    input.events.reverse();
    assert_eq!(gpu.advance_clock(&input, 21, block)?, first);
    let order: Vec<_> = first
        .resolved
        .iter()
        .map(|r| (r.event.id, r.granted))
        .collect();
    let expected = [
        (9, true),
        (8, true),
        (6, true),
        (7, false),
        (5, false),
        (4, false),
        (3, true),
        (2, true),
        (1, true),
    ];
    assert_eq!(order, expected);
    assert_eq!(
        (first.clock.now, first.clock.cursor, first.clock.seed),
        (21, 9, 0)
    );
    assert!(first.clock.events.is_empty() && first.active.is_empty());
    contest_draws(gpu, block, &first)?;
    snapshot(block, "contest", &first);
    println!(
        "T1 width={block} order={order:?} cursor=9 next={:?}",
        first.next
    );
    Ok(first)
}

fn contest_draws(gpu: &LocalGpu, block: u32, first: &Tick) -> Result<(), ClockError> {
    // Independent reviewed counter kernel, including the three losing bids.
    let rows: Vec<_> = (0..=9).map(|i| [0, 0, i, 0, 0, 0]).collect();
    let blocks = gpu.counters(&rows, block)?;
    assert_eq!(blocks[0], ZERO);
    for (r, draw) in first.resolved.iter().zip(&blocks) {
        assert_eq!(r.draw, draw[0]);
    }
    assert_eq!(first.next, blocks[9]);
    Ok(())
}

fn timed(id: u64, start: u64, due: u64) -> Event {
    Event {
        start,
        due,
        ..event(id, 1, 1)
    }
}

fn empty_month(gpu: &LocalGpu, block: u32) -> Result<(), ClockError> {
    let month = 30 * 24 * 60 * 60;
    let start = clock(vec![]);
    let end = gpu.advance_clock(&start, month, block)?;
    assert_eq!(
        end.clock,
        Clock {
            now: month,
            ..start
        }
    );
    assert_eq!(end.next, ZERO);
    assert!(end.active.is_empty() && end.resolved.is_empty());
    println!("T2 width={block} empty_seconds={month} advances=1");
    Ok(())
}

fn pause(gpu: &LocalGpu, block: u32) -> Result<(), ClockError> {
    let trip = timed(u64::MAX, 10, 20);
    let later = timed(2, 16, 30);
    let initial = clock(vec![later, trip]);
    let paused = gpu.advance_clock(&initial, 15, block)?;
    let expected = Clock {
        now: 15,
        ..clock(vec![trip, later])
    };
    assert_eq!(paused.clock, expected);
    assert_eq!(paused.active, [trip.id]);
    assert!(paused.resolved.is_empty());
    assert_eq!(paused.next, ZERO);
    assert_eq!(gpu.advance_clock(&paused.clock, 15, block)?, paused);
    let arrival = gpu.advance_clock(&paused.clock, 20, block)?;
    assert_eq!(arrival.active, [2]);
    assert_eq!(arrival.resolved.len(), 1);
    assert_eq!(arrival.resolved[0].event, trip);
    assert!(arrival.resolved[0].granted);
    assert_eq!(arrival.resolved[0].draw, paused.next[0]);
    snapshot(block, "pause", &paused);
    snapshot(block, "arrival", &arrival);
    println!(
        "T2 width={block} pause=15 active={:?} arrival=20 draw={}",
        paused.active, paused.next[0]
    );
    Ok(())
}

fn repeating_cut(gpu: &LocalGpu, block: u32, cut: &Tick) -> Result<Tick, ClockError> {
    let repeated = gpu.advance_clock(&cut.clock, cut.clock.now, block)?;
    assert_eq!(repeated.clock, cut.clock);
    assert_eq!(repeated.active, cut.active);
    assert_eq!(repeated.next, cut.next);
    assert!(repeated.resolved.is_empty());
    Ok(repeated)
}

fn rollover(boundary: u64, pending: Event) -> Clock {
    Clock {
        now: boundary,
        seed: 0x123456789abcdef0,
        cursor: boundary,
        events: vec![
            pending,
            timed(1, boundary, boundary + 1),
            timed(2, boundary, boundary),
        ],
    }
}

fn resume(gpu: &LocalGpu, block: u32) -> Result<Tick, ClockError> {
    let boundary = u64::from(u32::MAX);
    let pending = timed(3, boundary + 1, u64::MAX);
    let start = rollover(boundary, pending);
    let direct = gpu.advance_clock(&start, boundary + 1, block)?;
    let cut = gpu.advance_clock(&start, boundary, block)?;
    let repeated = repeating_cut(gpu, block, &cut)?;
    let resumed = gpu.advance_clock(&repeated.clock, boundary + 1, block)?;
    assert_eq!(cut.clock.cursor, boundary + 1);
    assert_eq!(cut.active, [1]);
    assert_eq!(cut.resolved.len(), 1);
    assert_eq!(cut.resolved[0].event.id, 2);
    assert_eq!(resumed.resolved.len(), 1);
    assert_eq!(resumed.resolved[0].event.id, 1);
    assert_eq!(resumed.resolved[0].draw, cut.next[0]);
    snapshot(block, "direct", &direct);
    snapshot(block, "cut", &cut);
    snapshot(block, "resumed", &resumed);
    assert_eq!(direct.resolved, [cut.resolved, resumed.resolved].concat());
    assert_eq!(
        direct.clock,
        Clock {
            now: boundary + 1,
            events: vec![pending],
            cursor: boundary + 2,
            seed: start.seed
        }
    );
    assert_eq!(direct.clock, resumed.clock);
    assert_eq!(direct.next, resumed.next);
    assert_eq!(direct.active, [3]);
    assert_eq!(direct.active, resumed.active);
    verify_draws(gpu, block, &direct, cut.next)?;
    println!(
        "T3 width={block} cursor={} next={:?} active={:?}",
        direct.clock.cursor, direct.next, direct.active
    );
    Ok(direct)
}

fn verify_draws(
    gpu: &LocalGpu,
    block: u32,
    direct: &Tick,
    cut: [u32; 4],
) -> Result<(), ClockError> {
    let rows =
        [[u32::MAX, 0], [0, 1], [1, 1]].map(|[lo, hi]| [0x9abcdef0, 0x12345678, lo, hi, 0, 0]);
    let blocks = gpu.counters(&rows, block)?;
    assert_eq!(direct.resolved[0].draw, blocks[0][0]);
    assert_eq!(cut, blocks[1]);
    assert_eq!(direct.next, blocks[2]);
    Ok(())
}

fn capacity(gpu: &LocalGpu, block: u32) -> Result<(), ClockError> {
    let mut input = clock((1..=16).rev().map(|id| event(id, 1, 1)).collect());
    let tick = gpu.advance_clock(&input, 20, block)?;
    let ids: Vec<_> = tick.resolved.iter().map(|r| r.event.id).collect();
    assert_eq!(ids, (1..=16).collect::<Vec<_>>());
    assert_eq!(tick.clock.cursor, 16);
    snapshot(block, "capacity", &tick);
    input.events.push(event(17, 1, 1));
    assert_eq!(
        gpu.advance_clock(&input, 20, block),
        Err(ClockError::Transport(Error::Shape))
    );
    println!("capacity width={block} accepted=16 rejected=17 reason=Shape");
    Ok(())
}

fn refusals(gpu: &LocalGpu, block: u32) {
    let late = Clock {
        now: 21,
        ..clock(vec![event(1, 1, 1)])
    };
    let invalid = clock(vec![timed(2, 21, 20)]);
    let duplicate = clock(vec![event(7, 1, 1), event(7, 2, 2)]);
    let overflow = Clock {
        cursor: u64::MAX - 1,
        ..clock(vec![event(1, 2, 2), event(2, 2, 2)])
    };
    let rewind = Clock {
        now: 22,
        ..clock(vec![])
    };
    for (case, input, reason) in [
        ("until", rewind, Refusal::Time),
        ("start", invalid, Refusal::Time),
        ("due", late, Refusal::Time),
        ("id", duplicate, Refusal::Duplicate),
        ("cursor", overflow, Refusal::Range),
    ] {
        assert_eq!(
            gpu.advance_clock(&input, 21, block),
            Err(ClockError::Refused(reason))
        );
        println!("negative width={block} case={case} reason={reason:?}");
    }
}

fn check(gpu: &LocalGpu) -> Result<(), ClockError> {
    let mut baseline = None;
    for width in [64, 128, 256] {
        let ordered = ordering(gpu, width)?;
        pause(gpu, width)?;
        empty_month(gpu, width)?;
        let combined = (ordered, resume(gpu, width)?);
        assert_eq!(baseline.get_or_insert_with(|| combined.clone()), &combined);
        capacity(gpu, width)?;
        refusals(gpu, width);
        batch::check(gpu, width)?;
    }
    Ok(())
}

// Compare only between builds of this example at the same revision.
fn snapshot(width: u32, name: &str, tick: &Tick) {
    println!("cut width={width} name={name} {tick:?}");
}

fn client(
    worker: impl AsRef<std::path::Path>,
    profile: &[std::ffi::OsString],
) -> Result<LocalGpu, Error> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    match profile {
        [] => LocalGpu::open(worker, root),
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        [name] if name == "cuda-rtx-4070-laptop" => {
            hermeneutic_core::Gpu::open(worker, root).map(LocalGpu::from)
        }
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        [name] if name == "metal-apple-m1" => LocalGpu::open(worker, root),
        _ => Err(Error::Worker),
    }
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let Some(worker) = args.next() else {
        eprintln!("Erro: supervisor ausente — Solução: informe o caminho de hc-guard");
        std::process::exit(2);
    };
    let opened = client(worker, &args.collect::<Vec<_>>());
    if matches!(opened, Err(Error::Worker)) {
        eprintln!("Erro: perfil incompatível — Solução: confira o sistema e a placa do ensaio");
        std::process::exit(1);
    }
    let result = opened
        .map_err(ClockError::Transport)
        .and_then(|gpu| check(&gpu));
    if let Err(error) = result {
        eprintln!(
            "Erro: relógio local recusado ({error:?}) — Solução: confira o supervisor e a GPU"
        );
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_both_profiles_when_opening_then_the_order_cannot_select_a_device() {
        let metal = std::ffi::OsString::from("metal-apple-m1");
        let cuda = std::ffi::OsString::from("cuda-rtx-4070-laptop");
        let mut profiles = [metal, cuda];
        assert_eq!(client("missing", &profiles).unwrap_err(), Error::Worker);
        profiles.reverse();
        assert_eq!(client("missing", &profiles).unwrap_err(), Error::Worker);
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn given_no_profile_when_opening_then_use_the_local_backend() {
        let local = client("missing", &[]).unwrap();
        let expected = if cfg!(target_os = "macos") {
            hermeneutic_core::Backend::Metal
        } else {
            hermeneutic_core::Backend::Cuda
        };
        assert_eq!(local.backend(), expected);
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn given_an_unreachable_supervisor_when_ordering_then_no_clock_is_published() {
        let worker = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml/hc-guard");
        let local = client(worker, &[]).unwrap();
        let result = ordering(&local, 64);
        assert!(matches!(result, Err(ClockError::Transport(_))));
    }

    #[test]
    fn given_wrong_platform_when_requesting_a_profile_then_no_client_is_returned() {
        let other = if cfg!(target_os = "macos") {
            "cuda-rtx-4070-laptop"
        } else {
            "metal-apple-m1"
        };
        assert_eq!(
            client("missing", &[other.into()]).unwrap_err(),
            Error::Worker
        );
    }

    #[test]
    fn given_unknown_profile_when_opening_then_no_local_fallback_is_used() {
        assert_eq!(
            client("missing", &["unknown".into()]).unwrap_err(),
            Error::Worker
        );
    }

    #[cfg(any(
        all(target_os = "macos", target_arch = "aarch64"),
        all(target_os = "linux", target_arch = "x86_64")
    ))]
    #[test]
    fn given_the_native_profile_when_opening_then_the_transport_matches() {
        #[cfg(target_os = "macos")]
        let (profile, backend) = ("metal-apple-m1", hermeneutic_core::Backend::Metal);
        #[cfg(target_os = "linux")]
        let (profile, backend) = ("cuda-rtx-4070-laptop", hermeneutic_core::Backend::Cuda);
        let gpu = client("missing", &[profile.into()]).unwrap();
        assert_eq!(gpu.backend(), backend);
    }
}
