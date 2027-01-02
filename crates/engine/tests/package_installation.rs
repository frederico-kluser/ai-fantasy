//! Exercise the file boundary with inert payloads. No process or GPU is started.
#![cfg(unix)]

#[path = "../examples/check_package/installation.rs"]
mod installation;

use installation::Installations;
use std::fs;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, symlink};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

const WORLD: &[u8] = b"HCU1LE\r\nfixture";

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        static ID: AtomicUsize = AtomicUsize::new(0);
        let name = format!(
            "hc-pack-{}-{}",
            std::process::id(),
            ID.fetch_add(1, Ordering::Relaxed)
        );
        let root = std::env::temp_dir().canonicalize().unwrap().join(name);
        fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
        fs::DirBuilder::new()
            .mode(0o700)
            .create(root.join("out"))
            .unwrap();
        fs::write(root.join("hc-play"), b"restricted").unwrap();
        fs::write(root.join("hc_game"), b"service").unwrap();
        Self(root)
    }

    fn install(&self) -> std::io::Result<Installations> {
        Installations::at(
            self.0.join("out"),
            &self.0.join("hc-play"),
            &self.0.join("hc_game"),
            WORLD,
        )
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn given_a_closed_package_when_transferred_then_only_b_is_available_until_verification() {
    let f = Fixture::new();
    let set = f.install().unwrap();
    assert_eq!(fs::read(set.server_a()).unwrap(), b"service");
    set.transfer().unwrap();
    assert!(!set.server_a().exists());
    assert_eq!(fs::read(set.server_b()).unwrap(), b"service");
    set.verify().unwrap();
    let a = f.0.join("out/A");
    let b = f.0.join("out/B");
    assert_eq!(fs::read_dir(&a).unwrap().count(), 5);
    assert_eq!(fs::read(b.join("world.hcu")).unwrap(), WORLD);
    assert_eq!(fs::read(b.join("hc-guard")).unwrap(), b"restricted");
    assert_ne!(
        set.server_a().metadata().unwrap().ino(),
        set.server_b().metadata().unwrap().ino()
    );
    assert_eq!(
        fs::read(a.join("LICENSE")).unwrap(),
        include_bytes!("../../../LICENSE")
    );
}

#[test]
fn given_an_occupied_destination_when_installing_then_keep_it_intact() {
    let f = Fixture::new();
    fs::write(f.0.join("out/A"), b"retained").unwrap();
    assert!(f.install().is_err());
    assert_eq!(fs::read(f.0.join("out/A")).unwrap(), b"retained");
}

#[test]
fn given_an_alias_for_the_play_worker_when_installing_then_refuse_it() {
    let f = Fixture::new();
    fs::remove_file(f.0.join("hc-play")).unwrap();
    symlink("hc_game", f.0.join("hc-play")).unwrap();
    assert!(f.install().is_err());
}

#[test]
fn given_an_extra_component_when_copying_then_do_not_ship_it() {
    let f = Fixture::new();
    let set = f.install().unwrap();
    fs::write(f.0.join("out/A/builder"), b"authoring").unwrap();
    assert!(set.transfer().is_err());
    assert!(!set.server_b().exists());
}

#[test]
fn given_a_different_world_when_verifying_then_reject_the_second_copy() {
    let f = Fixture::new();
    let set = f.install().unwrap();
    set.transfer().unwrap();
    fs::write(f.0.join("out/B/world.hcu"), b"HCU1LE\r\nchanged").unwrap();
    assert!(set.verify().is_err());
}

#[test]
fn given_an_unknown_width_when_installing_then_refuse_before_opening_files() {
    assert!(Installations::new(Path::new("hc-play"), Path::new("hc_game"), WORLD, 32).is_err());
}
