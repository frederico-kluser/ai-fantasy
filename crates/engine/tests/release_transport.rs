//! A hostile game cannot change the startup profile or publish a partial checkpoint.
#[path = "../examples/hc_game/frames.rs"]
mod frames;
#[path = "../examples/hc_game/storage.rs"]
mod storage;

use frames::{Frame, Options};
use std::{
    fs,
    io::{Cursor, ErrorKind},
    path::PathBuf,
};

#[test]
fn given_a_clean_start_when_arguments_are_empty_then_use_the_reference_width() {
    assert_eq!(Options::parse(&[]).unwrap().width, 64);
    let o = Options::parse(&["--width", "128", "--resume", "--fork", "2"]).unwrap();
    assert_eq!(o.fork, Some(2));
    assert_eq!(o.source, Some("save.hcu"));
    assert_eq!(
        Options::parse(&["--continue"]).unwrap().source,
        Some("live.hcu")
    );
}

#[test]
fn given_replacement_paths_or_rules_when_starting_then_refuse_all_overrides() {
    assert!(Options::parse(&["--width", "48"]).is_err());
    assert!(Options::parse(&["--width", "064"]).is_err());
    assert!(Options::parse(&["--resume", "--fork", "0"]).is_err());
    assert!(Options::parse(&["--fork", "2"]).is_err());
    assert!(Options::parse(&["--world", "map"]).is_err());
    assert!(Options::parse(&["--continue", "--resume"]).is_err());
    assert!(Options::parse(&["--width", "256", "--width", "128"]).is_err());
}

#[test]
fn given_a_large_message_when_decoding_then_never_accept_its_trailing_command() {
    let data = [&[b'X'; 257][..], b"DAY\nCAPS\n"].concat();
    let mut cursor = Cursor::new(data);
    assert_eq!(frames::read(&mut cursor).unwrap(), Frame::Invalid);
    assert_eq!(
        frames::read(&mut cursor).unwrap(),
        Frame::Line("CAPS".into())
    );
    assert_eq!(frames::read(&mut cursor).unwrap(), Frame::End);
}

#[test]
fn given_a_partial_message_when_closing_then_never_apply_it() {
    assert_eq!(
        frames::read(&mut Cursor::new(b"DAY")).unwrap(),
        Frame::Invalid
    );
    assert_eq!(
        frames::read(&mut Cursor::new(b"\n")).unwrap(),
        Frame::Invalid
    );
    assert_eq!(
        frames::read(&mut Cursor::new(b"\xff\n")).unwrap(),
        Frame::Invalid
    );
    assert_eq!(
        frames::read(&mut Cursor::new(b"DAY\r\n")).unwrap(),
        Frame::Invalid
    );
}

#[test]
fn given_a_slot_when_the_game_supplies_a_path_then_no_file_can_be_named() {
    assert_eq!(frames::slot("SAVE 0"), Some(0));
    assert_eq!(frames::slot("SAVE 99"), Some(99));
    assert_eq!(frames::slot("SAVE 100"), None);
    assert_eq!(frames::slot("SAVE ../test"), None);
    assert_eq!(frames::slot("SAVE 02"), None);
}

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hc-project-{name}-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    dir
}

#[test]
fn given_a_previous_checkpoint_when_saving_then_preserve_immutable_slots_and_replace_only_live() {
    let dir = folder("checkpoint");
    let live = dir.join("live.hcu");
    let file = dir.join("save-0.hcu");
    let mut store = storage::Store::open(&dir, None).unwrap();
    assert!(storage::Store::open(&dir, None).is_err());
    store.commit(b"old").unwrap();
    store.snapshot(0).unwrap();
    store.commit(b"new").unwrap();
    assert_eq!(
        store.snapshot(0).unwrap_err().kind(),
        ErrorKind::AlreadyExists
    );
    assert_eq!(storage::read(&file).unwrap(), b"old");
    assert_eq!(storage::read(&live).unwrap(), b"new");
    drop(store);
    assert!(storage::Store::open(&dir, None).is_err());
    let reloaded = storage::Store::open(&dir, Some("live.hcu")).unwrap();
    assert_eq!(reloaded.input(), Some(&b"new"[..]));
    drop(reloaded);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn given_a_changed_live_file_when_publishing_then_protect_the_unrecognized_bytes() {
    let dir = folder("changed");
    let live = dir.join("live.hcu");
    fs::write(dir.join("save.hcu"), b"original").unwrap();
    let mut store = storage::Store::open(&dir, Some("save.hcu")).unwrap();
    assert_eq!(store.input(), Some(&b"original"[..]));
    store.commit(b"first").unwrap();
    fs::write(&live, b"second").unwrap();
    assert!(store.commit(b"third").is_err());
    assert_eq!(fs::read(&live).unwrap(), b"second");
    drop(store);
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(unix)]
#[test]
fn given_a_link_when_reading_an_image_then_never_follow_it() {
    let dir = folder("link");
    let origin = dir.join("file");
    fs::write(&origin, b"private").unwrap();
    let alias = dir.join("link");
    std::os::unix::fs::symlink(&origin, &alias).unwrap();
    assert!(storage::read(&alias).is_err());
    fs::remove_dir_all(dir).unwrap();
}
