use super::*;
use std::os::unix::fs::{PermissionsExt, symlink};

fn private() -> SessionCache {
    let root = std::env::var_os("HC_TEST_CACHE_PARENT").unwrap_or_else(|| ".".into());
    SessionCache::new(Path::new(&root)).unwrap()
}
fn settings(worker: Option<&WorkerCache>) -> Vec<(String, String)> {
    let mut cmd = std::process::Command::new("unused");
    configure(&mut cmd, worker);
    cmd.get_envs()
        .filter_map(|(k, v)| Some((k.to_str()?.into(), v?.to_str()?.into())))
        .collect()
}

#[test]
fn given_a_new_cache_when_created_then_the_directory_is_private_empty_and_bound_to_one_client() {
    let first = private();
    let second = private();
    assert_ne!(first.path, second.path);
    assert!(first.path.is_absolute());
    assert_eq!(first.path.read_dir().unwrap().count(), 0);
    let meta = first.path.metadata().unwrap();
    assert_eq!(meta.mode() & 0o777, 0o700);
    assert_eq!(meta.dev(), Path::new(".").metadata().unwrap().dev());
}
#[test]
fn given_driver_records_when_the_client_ends_then_only_the_owned_directory_is_removed() {
    let other = private();
    let scope = private();
    let path = scope.path.clone();
    fs::write(path.join("code"), [42]).unwrap();
    symlink(&other.path, path.join("outside")).unwrap();
    drop(scope);
    assert!(!path.exists());
    assert!(other.path.is_dir());
}
#[test]
fn given_a_replaced_path_when_the_client_ends_then_the_new_directory_is_untouched() {
    let first = private();
    let root = private();
    fs::rename(&first.path, root.path.join("original")).unwrap();
    fs::create_dir(&first.path).unwrap();
    let path = first.path.clone();
    assert!(first.descriptor().is_err());
    drop(first);
    assert!(path.is_dir());
    fs::remove_dir(path).unwrap();
}
#[test]
fn given_a_missing_parent_when_enabling_the_cache_then_no_ancestor_is_created() {
    let root = private();
    let parent = root.path.join("missing");
    assert!(SessionCache::new(&parent).is_err());
    assert!(!parent.exists());
}
#[test]
fn given_a_public_scope_when_the_supervisor_attaches_then_it_is_rejected() {
    let cache = private();
    let fd = cache.descriptor().unwrap();
    fs::set_permissions(&cache.path, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(attach(std::process::id(), fd).is_err());
    fs::set_permissions(&cache.path, fs::Permissions::from_mode(0o700)).unwrap();
}
#[test]
fn given_a_directory_without_ownership_when_borrowed_then_it_cannot_become_a_driver_cache() {
    let parent = private();
    let folder = parent.path.join("incoming");
    fs::DirBuilder::new().mode(0o700).create(&folder).unwrap();
    let opened = File::open(folder).unwrap();
    assert!(attach(std::process::id(), opened.as_raw_fd()).is_err());
}
#[test]
fn given_a_parent_identity_when_extracting_the_cache_owner_then_only_a_positive_pid_is_accepted() {
    assert_eq!(parent("Pid:\t55\nPPid:\t54\nTracerPid:\t0"), Some(54));
    assert_eq!(parent("Pid:\t54\n"), None);
    assert_eq!(parent("PPid:\t0\n"), None);
    assert_eq!(parent("PPid:\t-1\n"), None);
}
#[test]
fn given_a_foreign_cache_path_when_reading_the_request_then_only_a_directory_handle_is_accepted() {
    assert!(WorkerCache::receive(OsStr::new("/tmp/no")).is_err());
    assert!(WorkerCache::receive(OsStr::new("-1")).is_err());
    assert!(WorkerCache::receive(OsStr::new("2000000000")).is_err());
}
#[test]
fn given_no_private_scope_when_preparing_the_worker_then_inherited_caches_remain_disabled() {
    assert_eq!(settings(None), [("CUDA_CACHE_DISABLE".into(), "1".into())]);
}
#[test]
fn given_a_bound_directory_when_loading_a_batch_then_only_the_driver_code_cache_is_enabled() {
    let cache = private();
    let worker = attach(std::process::id(), cache.descriptor().unwrap()).unwrap();
    let values = settings(Some(&worker));
    assert_eq!(values.len(), 3);
    assert!(values.contains(&("CUDA_CACHE_DISABLE".into(), "0".into())));
    assert!(values.contains(&("CUDA_CACHE_MAXSIZE".into(), "67108864".into())));
    assert!(values.contains(&(
        "CUDA_CACHE_PATH".into(),
        cache.path.to_str().unwrap().into()
    )));
    drop(worker);
    assert!(cache.path.exists());
}
