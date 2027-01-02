//! The private coordinator must await a reply before reading the restored cut.
#![cfg(unix)]
#[path = "../examples/check_package/client.rs"]
mod client;

use client::{Client, directory};
use std::{fs, os::unix::fs::PermissionsExt};

const SERVER: &str = r#"#!/bin/sh
while IFS= read -r line; do
    case "$line" in
        CAPS)
            printf cut > live.hcu
            echo 'CAPS places=0,1,2,42 advance=0 report=1 service=0'
            ;;
        'SAVE 0')
            if test -e save-0.hcu; then echo ERR
            else cp live.hcu save-0.hcu && echo 'SAVED 0'
            fi
            ;;
        QUIT) echo BYE; exit 0 ;;
        *) exit 1 ;;
    esac
done
"#;

#[test]
fn given_a_pending_restore_when_start_returns_then_the_private_cut_is_ready() {
    let dir = directory("restore-handshake");
    let server = dir.join("test-server");
    fs::write(&server, SERVER).unwrap();
    fs::set_permissions(&server, fs::Permissions::from_mode(0o700)).unwrap();
    let mut peer = Client::start(&server, 64, dir.clone(), &["--resume"]);
    let ready = dir.join("live.hcu").exists();
    assert_eq!(
        peer.ask("CAPS"),
        "CAPS places=0,1,2,42 advance=0 report=1 service=0"
    );
    let saved = peer.save();
    peer.finish();
    assert_eq!(saved, b"cut");
    assert!(ready);
}
