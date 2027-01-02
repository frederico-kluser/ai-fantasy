//! EXE-02. Author-only qualification. The delivered game has its own
//! server and restricted Metal worker and cannot link to this harness.
use hermeneutic_core::{LocalGpu, households::Market, package::Origin};
use std::path::PathBuf;

#[path = "check_package/client.rs"]
mod client;
#[path = "check_package/installation.rs"]
mod installation;
#[path = "check_households/map.rs"]
pub mod map;
#[path = "check_package/reference.rs"]
mod reference;
#[path = "check_package/scenario.rs"]
mod scenario;

fn main() {
    let [worker, play, game]: [PathBuf; 3] = std::env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .collect::<Vec<_>>()
        .try_into()
        .expect("check_package GUARD PLAY SERVER");
    let mut gpu = LocalGpu::open(worker, "kernels/probe/reviewed").unwrap();
    let mut reference = None;
    for width in [64, 128, 256] {
        let internal = map::seeded(&gpu, width, 98711);
        let image = Origin::seal(&internal).unwrap();
        assert!(Origin::read(&image).unwrap().market() == &internal);
        let pair = installation::Installations::new(&play, &game, &image, width).unwrap();
        let cases = reference::controls(&mut gpu, width, &image, &internal);
        scenario::exercise(&pair, width, &cases);
        let canonical = [image, cases.wait, cases.arrival.end, cases.blocked.end];
        assert!(&canonical == reference.get_or_insert_with(|| canonical.clone()));
        println!(
            "package width={width} seed=98711 days=3 installations=2 histories=7 payments=1 arrival=confirmed blocked=retry replay=exact"
        );
    }
}
