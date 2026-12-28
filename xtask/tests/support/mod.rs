//! A private copy of the real manifests. No code from the copy is executed.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU32, Ordering};

pub struct Workspace(PathBuf);

fn manifest_dir() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

impl Workspace {
    pub fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("hc graph-{}-{number}", std::process::id());
        let root = env::temp_dir().join(name);
        fs::create_dir(&root).unwrap();
        let copy = Self(root);
        for dir in [
            "crates/engine",
            "crates/schema",
            "crates/driver",
            "crates/memory",
            "xtask",
            "kernels",
        ] {
            copy.copy(&format!("{dir}/Cargo.toml"));
            copy.copy(&format!("{dir}/src/lib.rs"));
        }
        for file in [
            "Cargo.toml",
            "Cargo.lock",
            "kernels/Cargo.lock",
            "kernels/schema/Cargo.toml",
            "xtask/src/main.rs",
        ] {
            copy.copy(file);
        }
        copy
    }

    fn copy(&self, file: &str) {
        let dest = self.0.join(file);
        fs::create_dir_all(dest.parent().unwrap()).unwrap();
        fs::copy(manifest_dir().join(file), dest).unwrap();
    }

    pub fn device_lock_exists(&self) -> bool {
        self.0.join("kernels/Cargo.lock").exists()
    }

    pub fn remove_device_lock(&self) {
        fs::remove_file(self.0.join("kernels/Cargo.lock")).unwrap();
    }

    pub fn edit(&self, file: &str, old: &str, new: &str) {
        let path = self.0.join(file);
        let source = fs::read_to_string(&path).unwrap();
        assert!(source.contains(old));
        fs::write(path, source.replacen(old, new, 1)).unwrap();
        let result = Command::new(env!("CARGO"))
            .args(["generate-lockfile", "--offline", "--manifest-path"])
            .arg(file)
            .current_dir(&self.0)
            .output()
            .unwrap();
        assert!(result.status.success(), "{result:?}");
    }

    pub fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(args)
            .current_dir(&self.0)
            .output()
            .unwrap()
    }

    pub fn reject(&self, field: &str) {
        let result = self.run(&["graph"]);
        assert_eq!(result.status.code(), Some(1), "{result:?}");
        assert!(String::from_utf8(result.stderr).unwrap().contains(field));
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
