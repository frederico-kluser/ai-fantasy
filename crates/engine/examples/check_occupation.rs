//! Physical checks of housing, access and food on immutable village maps.
use hermeneutic_core::{
    LocalGpu,
    world_map::{
        Building, FoodSupply, Occupation, Readiness, Residence, Route, RouteError, Scenario,
        WorldMap,
    },
};

#[path = "check_occupation/batch.rs"]
mod batch;
#[path = "check_occupation/bounds.rs"]
mod bounds;

const VILLAGE: Scenario = Scenario {
    population: 100,
    crisis: false,
};
const CRISIS: Scenario = Scenario {
    crisis: true,
    ..VILLAGE
};
const PLACES: [u32; 3] = [u32::MAX, 42, 0];
const HOUSES: [Building; 3] = [
    house(u32::MAX, 0, 30),
    house(7, u32::MAX, 30),
    house(0, 42, 40),
];
const ROADS: [Route; 4] = [
    road(9, 42, u32::MAX, 0x1_0000_0002),
    road(42, u32::MAX, 42, 5),
    road(0, u32::MAX, 0, 7),
    road(u32::MAX, 0, u32::MAX, 3),
];

const fn house(id: u32, place: u32, capacity: u32) -> Building {
    Building {
        id,
        place,
        capacity,
    }
}

const fn road(id: u32, from: u32, to: u32, seconds: u64) -> Route {
    Route {
        id,
        from,
        to,
        seconds,
    }
}

fn home(building: u32, first: u32, count: u32, portions: u32) -> Residence {
    Residence {
        building,
        first,
        count,
        portions,
    }
}

fn imported(gpu: &LocalGpu, block: u32) -> Result<(), RouteError> {
    let (places, houses, roads) = (PLACES, HOUSES, ROADS);
    let map = WorldMap::import(&places, &houses, &roads, VILLAGE).unwrap();
    let supply = FoodSupply {
        place: 42,
        portions: 120,
    };
    let normal = gpu.occupy(map, supply, block)?;
    assert_eq!(
        normal,
        Occupation {
            scenario: VILLAGE,
            supply,
            readiness: Readiness::Ready,
            distributed: 100,
            remaining: 20,
            shortage: 0,
            homes: vec![
                home(0, 0, 40, 40),
                home(7, 40, 30, 30),
                home(u32::MAX, 70, 30, 30)
            ],
        }
    );
    assert!(normal.is_ready());
    assert_eq!(map.places(), PLACES);
    assert_eq!(map.buildings(), HOUSES);
    assert_eq!(map.routes(), ROADS);
    let sites = [0, u32::MAX, 42];
    let homes = [houses[1], houses[2], houses[0]];
    let edges = [roads[2], roads[0], roads[3], roads[1]];
    let other = WorldMap::import(&sites, &homes, &edges, VILLAGE).unwrap();
    assert_eq!(gpu.occupy(other, supply, block)?, normal);
    println!(
        "imported width={block} ready=100 occupied=40,30,30 remaining=20 unchanged=true permuted=true"
    );
    Ok(())
}

fn verify_homes(map: WorldMap<'_>, homes: &[Residence]) {
    let mut seen = 0;
    for record in homes {
        let building = map
            .buildings()
            .iter()
            .find(|h| h.id == record.building)
            .unwrap();
        assert!((1..=building.capacity).contains(&record.count));
        assert_eq!(record.first, seen);
        assert_eq!(record.portions, record.count);
        seen += record.count;
    }
    assert_eq!(seen, 100);
    assert!(
        homes
            .windows(2)
            .all(|pair| pair[0].building < pair[1].building)
    );
}

fn generated(gpu: &LocalGpu, block: u32) -> Result<Occupation, RouteError> {
    let world = gpu.generate_map(0, 16, VILLAGE, block)?;
    let map = world.view();
    let supply = FoodSupply {
        place: 0,
        portions: 100,
    };
    let result = gpu.occupy(map, supply, block)?;
    assert_eq!((result.scenario, result.supply), (VILLAGE, supply));
    assert_eq!(result.readiness, Readiness::Ready);
    assert_eq!(
        (result.distributed, result.remaining, result.shortage),
        (100, 0, 0)
    );
    // The first two houses of seed zero were recorded by MAP-02.
    assert_eq!(result.homes[..2], [home(0, 0, 13, 13), home(1, 13, 13, 13)]);
    verify_homes(map, &result.homes);
    println!("generated width={block} seed=0 sites=16 ready=100 distributed=100 remaining=0");
    Ok(result)
}

fn crisis(gpu: &LocalGpu, block: u32) -> Result<(), RouteError> {
    let map = WorldMap::import(&PLACES, &HOUSES, &ROADS, CRISIS).unwrap();
    let supply = FoodSupply {
        place: 42,
        portions: 60,
    };
    let start = gpu.occupy(map, supply, block)?;
    assert_eq!(
        start,
        Occupation {
            scenario: CRISIS,
            supply,
            readiness: Readiness::Crisis,
            distributed: 60,
            remaining: 0,
            shortage: 40,
            homes: vec![
                home(0, 0, 40, 40),
                home(7, 40, 30, 20),
                home(u32::MAX, 70, 30, 0)
            ],
        }
    );
    assert!(start.is_ready());
    println!("crisis width={block} ready=100 portions=40,20,0 shortage=40 remaining=0");
    Ok(())
}

fn blocked(
    gpu: &LocalGpu,
    block: u32,
    map: WorldMap<'_>,
    [portions, shortage]: [u32; 2],
    readiness: Readiness,
) -> Result<(), RouteError> {
    let supply = FoodSupply {
        place: 42,
        portions,
    };
    let start = gpu.occupy(map, supply, block)?;
    assert_eq!(
        start,
        Occupation {
            scenario: map.scenario(),
            supply,
            readiness,
            distributed: 0,
            remaining: portions,
            shortage,
            homes: vec![],
        }
    );
    assert!(!start.is_ready());
    Ok(())
}

fn stock(gpu: &LocalGpu, block: u32) -> Result<(), RouteError> {
    let normal = WorldMap::import(&PLACES, &HOUSES, &ROADS, VILLAGE).unwrap();
    let crisis = WorldMap::import(&PLACES, &HOUSES, &ROADS, CRISIS).unwrap();
    blocked(gpu, block, normal, [60, 40], Readiness::Food)?;
    blocked(gpu, block, crisis, [100, 0], Readiness::NoCrisis)?;
    println!("stock width={block} normal_60=Food crisis_100=NoCrisis published=0");
    Ok(())
}

fn access(gpu: &LocalGpu, block: u32) -> Result<(), RouteError> {
    let few = [house(0, 42, 2)];
    let map = WorldMap::import(&[42], &few, &[], CRISIS).unwrap();
    blocked(
        gpu,
        block,
        map,
        [60, 40],
        Readiness::Housing { missing: 98 },
    )?;
    let homes = [house(0, 42, 40), house(7, u32::MAX, 60)];
    // Keep a single edge of the pair, first outbound then inbound.
    for edge in &ROADS[..2] {
        let map = WorldMap::import(&PLACES, &homes, std::slice::from_ref(edge), CRISIS).unwrap();
        blocked(gpu, block, map, [60, 40], Readiness::Access { missing: 60 })?;
    }
    println!(
        "blocked width={block} requested=100 Housing=98 outbound_Access=60 inbound_Access=60 published=0"
    );
    Ok(())
}

fn check(gpu: &LocalGpu) -> Result<(), RouteError> {
    let mut baseline = None;
    for block in [64, 128, 256] {
        imported(gpu, block)?;
        let result = generated(gpu, block)?;
        assert_eq!(baseline.get_or_insert_with(|| result.clone()), &result);
        crisis(gpu, block)?;
        stock(gpu, block)?;
        access(gpu, block)?;
        bounds::check(gpu, block)?;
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
        eprintln!("Erro: ocupação recusada ({error:?}) — Solução: confira o supervisor e a GPU");
        std::process::exit(1);
    }
}
