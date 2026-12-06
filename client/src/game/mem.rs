//! Reading the title's memory from inside the process (Agent A).
//!
//! The title is larp's `larp-image-<hash>.dll`, relocated: every address is `base + RVA`
//! (docs/findings/a65-larp-deep-dive.md). Reads follow larp's own rule for 1.0.2.1 (`vehicle.rs`
//! `ptr_ok`): a pointer is read through only when it lies in the user address range and is aligned; the
//! globals themselves sit in the image's `.data`, which is always mapped while the title runs.

use std::sync::atomic::{AtomicUsize, Ordering};

static BASE: AtomicUsize = AtomicUsize::new(0);

/// Preferred image base of build 1.0.2.1 (game-facts.md addresses are given against it).
pub const PREFERRED: usize = 0x1_4000_0000;
/// World sectors are 32 m (`Packed` positions: f32 x, y, z + i16 sector x, y; xVIce teleport.rs).
pub const SECTOR: f64 = 32.0;

/// The title image's base, or 0 before the core has set it (B92, [`set_base`]).
pub fn base() -> usize {
    let b = BASE.load(Ordering::Acquire);
    if b != 0 {
        return b;
    }
    let found = find_image();
    if found != 0 {
        BASE.store(found, Ordering::Release);
    }
    found
}

/// Lets the core hand over the base it found itself (title-main thread attach).
pub fn set_base(base: usize) {
    BASE.store(base, Ordering::Release);
}

/// True for an address that can hold a title object: user range, 8-byte aligned (larp `ptr_ok`).
pub fn ptr_ok(p: usize) -> bool {
    (0x1_0000..0x7fff_ffff_0000).contains(&p) && p.is_multiple_of(8)
}

/// Reads a `T` at `addr`. The caller makes sure `addr` is inside a live object (a `.data` global of the
/// image, or a `ptr_ok` object pointer plus a known offset).
///
/// # Safety
/// `addr` must be readable for `size_of::<T>()` bytes.
pub unsafe fn read<T: Copy>(addr: usize) -> T {
    // SAFETY: the caller's promise; unaligned read so packed fields are fine.
    unsafe { (addr as *const T).read_unaligned() }
}

/// A global of the image at `rva` (an RVA, not a VA at the preferred base).
pub fn global<T: Copy>(rva: usize) -> Option<T> {
    let b = base();
    if b == 0 {
        return None;
    }
    // SAFETY: `.data` of the mapped image.
    Some(unsafe { read::<T>(b + rva) })
}

/// A pointer global, checked with [`ptr_ok`].
pub fn global_ptr(rva: usize) -> Option<usize> {
    global::<u64>(rva).map(|p| p as usize).filter(|&p| ptr_ok(p))
}

/// A world position stored packed: f32 x, y, z, then i16 sector x, y at +0x0c / +0x0e.
///
/// # Safety
/// `at` must be readable for 16 bytes.
pub unsafe fn packed_position(at: usize) -> [f64; 3] {
    // SAFETY: the caller's promise.
    let (x, y, z, sx, sy) = unsafe {
        (read::<f32>(at), read::<f32>(at + 4), read::<f32>(at + 8), read::<i16>(at + 12), read::<i16>(at + 14))
    };
    [x as f64 + SECTOR * sx as f64, y as f64 + SECTOR * sy as f64, z as f64]
}

/// A row of three f32.
///
/// # Safety
/// `at` must be readable for 12 bytes.
pub unsafe fn vec3(at: usize) -> [f32; 3] {
    // SAFETY: the caller's promise.
    unsafe { [read::<f32>(at), read::<f32>(at + 4), read::<f32>(at + 8)] }
}

/// The core finds the image on the title-main thread attach (B92) and hands it over with [`set_base`];
/// until then there is no base. (A module scan needs `windows-sys` in client/Cargo.toml, Agent B's file.)
fn find_image() -> usize {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_position_adds_sectors() {
        let mut b = [0u8; 16];
        b[0..4].copy_from_slice(&(-14.04f32).to_le_bytes());
        b[4..8].copy_from_slice(&(-24.482f32).to_le_bytes());
        b[8..12].copy_from_slice(&6.997f32.to_le_bytes());
        b[12..14].copy_from_slice(&(-73i16).to_le_bytes());
        b[14..16].copy_from_slice(&(-172i16).to_le_bytes());
        // SAFETY: a local buffer.
        let p = unsafe { packed_position(b.as_ptr() as usize) };
        assert!((p[0] - -2350.04).abs() < 0.01 && (p[1] - -5528.482).abs() < 0.01 && (p[2] - 6.997).abs() < 0.001);
    }

    #[test]
    fn ptr_ok_range() {
        assert!(!ptr_ok(0));
        assert!(!ptr_ok(0x1001));
        assert!(ptr_ok(0x1_0003_0100));
        assert!(!ptr_ok(0xffff_8000_0000_0000));
    }
}
