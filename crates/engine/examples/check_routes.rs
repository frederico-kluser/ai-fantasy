//! Hardware-only checks of generated and imported maps, travel and arrival.
use hermeneutic_core::{
    Error, LocalGpu, Refusal,
    clock::Clock,
    world_map::{Building, GeneratedMap, Itinerary, Route, RouteError, Scenario, WorldMap},
};

#[path = "check_routes/batch.rs"]
mod batch;

const SCENARIO: Scenario = Scenario {
    population: 100,
    crisis: true,
};

fn edge(id: u32, from: u32, to: u32, seconds: u64) -> Route {
    Route {
        id,
        from,
        to,
        seconds,
    }
}

fn generation(gpu: &LocalGpu, block: u32) -> Result<(), RouteError> {
    let generated = gpu.generate_map(0, 2, SCENARIO, block)?;
    assert_eq!(generated, gpu.generate_map(0, 2, SCENARIO, block)?);
    let houses = [
        Building {
            id: 0,
            place: 0,
            capacity: 13,
        },
        Building {
            id: 1,
            place: 1,
            capacity: 13,
        },
    ];
    let paths = [edge(0, 0, 1, 106), edge(1, 1, 0, 502)];
    let imported = WorldMap::import(&[0, 1], &houses, &paths, SCENARIO).unwrap();
    assert_eq!(generated.view(), imported);
    let trip = gpu.route(generated.view(), [0, 1], 10, block)?;
    assert_eq!(trip, gpu.route(imported, [0, 1], 10, block)?);
    assert_eq!(trip.arrival, 116);
    println!("generation width={block} frozen={generated:?} route={trip:?}");
    Ok(())
}

fn imported(gpu: &LocalGpu, block: u32) -> Result<Itinerary, RouteError> {
    let edges = [
        edge(17, 42, 0, 25),
        edge(9, 42, u32::MAX, 7),
        edge(0, u32::MAX, 0, 5),
    ];
    let original = edges;
    let map = WorldMap::import(&[0, 42, u32::MAX], &[], &edges, SCENARIO).unwrap();
    let trip = gpu.route(map, [42, 0], 10, block)?;
    assert_eq!(
        trip,
        Itinerary {
            from: 42,
            to: 0,
            departure: 10,
            arrival: 22,
            routes: vec![9, 0]
        }
    );
    assert_eq!(
        gpu.route(map, [0, 42], 10, block),
        Err(RouteError::Refused(Refusal::Missing))
    );
    assert_eq!(map.routes(), original);
    arrival(gpu, block, &trip);
    println!("travel width={block} trip={trip:?} paused=21 arrived=22 reverse=Missing");
    Ok(trip)
}

fn arrival(gpu: &LocalGpu, block: u32, trip: &Itinerary) {
    let event = trip.event(91, 7);
    let clock = Clock {
        now: 10,
        seed: 0,
        cursor: 0,
        events: vec![event],
    };
    let paused = gpu.advance_clock(&clock, 21, block).unwrap();
    assert_eq!(paused.active, [91]);
    assert!(paused.resolved.is_empty());
    let arrived = gpu.advance_clock(&paused.clock, 22, block).unwrap();
    assert_eq!(arrived.resolved[0].event, event);
    assert_eq!(arrived.resolved[0].draw, 1713891541);
    assert!(arrived.clock.events.is_empty());
    assert_eq!(arrived, gpu.advance_clock(&clock, 22, block).unwrap());
}

fn bounds(gpu: &LocalGpu, block: u32) -> Result<GeneratedMap, RouteError> {
    let single = gpu.generate_map(0, 1, SCENARIO, block)?;
    assert!(single.view().routes().is_empty());
    let still = gpu.route(single.view(), [0, 0], u64::MAX, block)?;
    assert_eq!(still.arrival, u64::MAX);
    assert!(still.routes.is_empty());
    let large = gpu.generate_map(0, 16, SCENARIO, block)?;
    assert_ne!(large, gpu.generate_map(1 << 32, 16, SCENARIO, block)?);
    let map = large.view();
    assert_eq!(
        (
            map.places().len(),
            map.buildings().len(),
            map.routes().len()
        ),
        (16, 16, 30)
    );
    assert_eq!(
        map,
        WorldMap::import(map.places(), map.buildings(), map.routes(), SCENARIO).unwrap()
    );
    let outward = gpu.route(map, [0, 15], 0, block)?;
    let back = gpu.route(map, [15, 0], outward.arrival, block)?;
    assert_eq!(
        gpu.generate_map(0, 0, SCENARIO, block),
        Err(RouteError::Refused(Refusal::Range))
    );
    assert_eq!(
        gpu.generate_map(0, 17, SCENARIO, block),
        Err(RouteError::Refused(Refusal::Capacity))
    );
    println!(
        "generation width={block} sites=1,16 changed_high_seed=true outward={outward:?} back={back:?} sites_0=Range sites_17=Capacity"
    );
    Ok(large)
}

fn ties(gpu: &LocalGpu, block: u32) -> Result<(), RouteError> {
    let edges = [
        edge(0, 1, 2, 0x1_0000_0002),
        edge(9, 0, 2, 0x1_0000_0004),
        edge(7, 0, 1, 2),
        edge(5, 0, 1, 2),
        edge(6, 1, 0, 2),
    ];
    let alternate = [edges[3], edges[4], edges[2], edges[1], edges[0]];
    let a = WorldMap::import(&[0, 1, 2], &[], &edges, SCENARIO).unwrap();
    let b = WorldMap::import(&[2, 0, 1], &[], &alternate, SCENARIO).unwrap();
    let trip = gpu.route(a, [0, 2], 0xffff_fffe, block)?;
    assert_eq!(trip, gpu.route(b, [0, 2], 0xffff_fffe, block)?);
    assert_eq!(trip.routes, [5, 0]);
    assert_eq!(trip.arrival, 0x2_0000_0002);
    println!("tie width={block} permuted=true trip={trip:?}");
    Ok(())
}

fn overflow(gpu: &LocalGpu, block: u32) -> Result<(), RouteError> {
    let edges = [edge(1, 1, 2, u64::MAX), edge(2, 0, 1, 1), edge(3, 0, 2, 9)];
    let a = WorldMap::import(&[0, 1, 2], &[], &edges[..2], SCENARIO).unwrap();
    let b = WorldMap::import(&[0, 1, 2], &[], &edges, SCENARIO).unwrap();
    let range = Err(RouteError::Refused(Refusal::Range));
    assert_eq!(gpu.route(a, [0, 2], 0, block), range);
    assert_eq!(gpu.route(a, [1, 2], 1, block), range);
    assert_eq!(gpu.route(a, [1, 2], 0, block)?.arrival, u64::MAX);
    assert_eq!(gpu.route(b, [0, 2], 0, block)?.routes, [3]);
    assert_eq!(
        gpu.route(b, [0, 3], 0, block),
        Err(RouteError::UnknownPlace(3))
    );
    println!(
        "overflow width={block} arrival=max alternate=3 cost=Range deadline=Range invalid=UnknownPlace"
    );
    Ok(())
}

fn longest(gpu: &LocalGpu, block: u32) -> Result<(), RouteError> {
    let places = std::array::from_fn::<_, 16, _>(|i| i as u32);
    let mut edges: Vec<_> = (0..15).map(|i| edge(i, i, i + 1, 1)).collect();
    edges.extend((15..33).map(|i| edge(i, 0, 15, 16)));
    let map = WorldMap::import(&places, &[], &edges[..32], SCENARIO).unwrap();
    let trip = gpu.route(map, [0, 15], 0, block)?;
    assert_eq!(trip.routes, (0..15).collect::<Vec<_>>());
    assert_eq!(trip.arrival, 15);
    let oversized = WorldMap::import(&places, &[], &edges, SCENARIO).unwrap();
    assert_eq!(
        gpu.route(oversized, [0, 15], 0, block),
        Err(RouteError::Transport(Error::Shape))
    );
    println!("capacity width={block} edges=32 path={trip:?} edges_33=Shape");
    Ok(())
}

fn check(gpu: &LocalGpu) -> Result<(), RouteError> {
    let mut baseline = None;
    for block in [64, 128, 256] {
        generation(gpu, block)?;
        let run = (bounds(gpu, block)?, imported(gpu, block)?);
        assert_eq!(baseline.get_or_insert_with(|| run.clone()), &run);
        ties(gpu, block)?;
        overflow(gpu, block)?;
        longest(gpu, block)?;
        batch::check(gpu, block)?;
    }
    Ok(())
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    let result = LocalGpu::open(worker, root)
        .map_err(RouteError::Transport)
        .and_then(|gpu| check(&gpu));
    if let Err(error) = result {
        eprintln!("Erro: viagem recusada ({error:?}) — Solução: confira o supervisor e a GPU");
        std::process::exit(1);
    }
}
