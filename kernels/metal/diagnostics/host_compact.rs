//! Laboratory only. A real loan is held in ring.read throughout this call.
use super::ffi;
use hermeneutic_memory::arena::{Access::Read, Arena, Class, Error};

pub(super) fn check(page: &ffi::Buffer) -> Result<[u8; 16], i32> {
    let base = page.address().map_err(|_| -1)?;
    // SAFETY: the adapter already confirmed the download and the ring
    // holds an active loan. No mapping below changes the buffer's bytes.
    let before = unsafe { page.sample() }.map_err(|_| -1)?;
    let mut arena = Arena::<3>::new(Class::Persistent, 16);
    arena.bind(base).map_err(|_| -1)?;
    let gap = arena.reserve(8, 8).map_err(|_| -1)?;
    let retired = gap.handle();
    let reader = arena.reserve(8, 8).map_err(|_| -1)?;
    let key = reader.handle().read_only();
    let address = arena.typed::<u64>(&key, Read, 0, base).map_err(|_| -1)?;
    arena.retire(gap, 7).map_err(|_| -1)?;
    arena.complete(7);
    let left = arena.reserve(4, 4).map_err(|_| -1)?;
    let right = arena.reserve(4, 4).map_err(|_| -1)?;
    if address != base + 8
        || arena.typed::<u64>(&key, Read, 0, base) != Ok(address)
        || arena.typed::<u64>(&retired, Read, 0, base) != Err(Error::Stale)
        || arena.typed::<u32>(&left.handle(), Read, 0, base) != Ok(base)
        || arena.typed::<u32>(&right.handle(), Read, 0, base) != Ok(base + 4)
    {
        return Err(-1);
    }
    // SAFETY: the same loan remains active and the copy is still complete.
    let after = unsafe { page.sample() }.map_err(|_| -1)?;
    for slot in [reader, left, right] {
        arena.retire(slot, 8).map_err(|_| -1)?;
    }
    arena.complete(8);
    if before != after || arena.typed::<u64>(&key, Read, 0, base) != Err(Error::Stale) {
        return Err(-1);
    }
    eprintln!("Metal compact loan=1 stable=1 reclaimed=8 stale=2");
    Ok(after)
}
