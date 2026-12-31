//! Exercise the public shape limits and the full range of population counters.
use super::{
    FoodSupply, LocalGpu, Readiness, RouteError, Scenario, VILLAGE, WorldMap, home, house, road,
};
use hermeneutic_core::{Error, Refusal};

fn population(gpu: &LocalGpu, block: u32) -> Result<(), RouteError> {
    let homes = [house(1, 42, u32::MAX), house(0, 42, 1)];
    let full = Scenario {
        population: u32::MAX,
        ..VILLAGE
    };
    let supply = FoodSupply {
        place: 42,
        portions: u32::MAX,
    };
    let map = WorldMap::import(&[42], &homes, &[], full).unwrap();
    let start = gpu.occupy(map, supply, block)?;
    assert_eq!(start.readiness, Readiness::Ready);
    assert_eq!(start.scenario, full);
    assert_eq!(
        (start.distributed, start.remaining, start.shortage),
        (u32::MAX, 0, 0)
    );
    assert_eq!(
        start.homes,
        [home(0, 0, 1, 1), home(1, 1, u32::MAX - 1, u32::MAX - 1)]
    );
    let empty = Scenario {
        population: 0,
        ..VILLAGE
    };
    let map = WorldMap::import(&[42], &homes, &[], empty).unwrap();
    assert_eq!(
        gpu.occupy(map, supply, block),
        Err(RouteError::Refused(Refusal::Range))
    );
    println!("population width={block} max=4294967295 remaining=0 zero=Range");
    Ok(())
}

pub(super) fn check(gpu: &LocalGpu, block: u32) -> Result<(), RouteError> {
    population(gpu, block)?;
    let sites = std::array::from_fn::<_, 17, _>(|i| i as u32);
    let homes = std::array::from_fn::<_, 17, _>(|i| house(i as u32, i as u32 % 16, 7));
    let edges = std::array::from_fn::<_, 33, _>(|i| {
        let id = i as u32;
        road(id, id % 16, (id + 1) % 16, 1)
    });
    let supply = FoodSupply {
        place: 0,
        portions: 100,
    };
    let map = |p: usize, h: usize, r: usize| {
        WorldMap::import(&sites[..p], &homes[..h], &edges[..r], VILLAGE).unwrap()
    };
    let exact = map(16, 16, 32);
    let start = gpu.occupy(exact, supply, block)?;
    assert_eq!(start.readiness, Readiness::Ready);
    super::verify_homes(exact, &start.homes);
    assert_eq!(start.homes.len(), 15);
    assert_eq!(start.homes[14], home(14, 98, 2, 2));
    for oversized in [map(17, 16, 32), map(16, 17, 32), map(16, 16, 33)] {
        assert_eq!(
            gpu.occupy(oversized, supply, block),
            Err(RouteError::Transport(Error::Shape))
        );
    }
    let unknown = FoodSupply {
        place: 16,
        ..supply
    };
    assert_eq!(
        gpu.occupy(exact, unknown, block),
        Err(RouteError::UnknownPlace(16))
    );
    println!(
        "bounds width={block} sites=16 houses=16 routes=32 occupied=15 excess=Shape source=UnknownPlace"
    );
    Ok(())
}
