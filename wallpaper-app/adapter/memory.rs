//! Memory on a Mac. The system's `free` keeps large blocks for the next time but seldom finds a use for them again: each time the windy hill was closed and loaded anew, that made 37 MB more.
//! So here they come straight from the system and go straight back. Scenes ask for few of them, and only while they load.
use std::alloc::{GlobalAlloc, Layout, System};
use std::ffi::c_void;

const LARGE: usize = 1 << 20;
/// What `mmap` keeps to on every Mac.
const PAGE: usize = 16384;

extern "C" {
    fn mmap(at: *mut c_void, size: usize, protection: i32, flags: i32, file: i32, offset: i64) -> *mut c_void;
    fn munmap(at: *mut c_void, size: usize) -> i32;
}
const READ_WRITE: i32 = 1 | 2;
const PRIVATE_ANON: i32 = 2 | 0x1000;

pub struct Memory;
fn large(l: &Layout) -> bool { l.size() >= LARGE && l.align() <= PAGE }

// Safety: whether a block is a large one follows from its layout alone, which is the same when it is freed. `mmap` gives whole pages, full of zeros.
unsafe impl GlobalAlloc for Memory {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if !large(&l) { return System.alloc(l); }
        let p = mmap(std::ptr::null_mut(), l.size(), READ_WRITE, PRIVATE_ANON, -1, 0);
        if p as isize == -1 { std::ptr::null_mut() } else { p as *mut u8 }
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 { if large(&l) { self.alloc(l) } else { System.alloc_zeroed(l) } }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { if large(&l) { munmap(p as *mut c_void, l.size()); } else { System.dealloc(p, l) } }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, size: usize) -> *mut u8 {
        let new = Layout::from_size_align_unchecked(size, l.align());
        match (large(&l), large(&new)) {
            (false, false) => System.realloc(p, l, size),
            // the same pages will do
            (true, true) if size.div_ceil(PAGE) == l.size().div_ceil(PAGE) => p,
            _ => {
                let to = self.alloc(new);
                if !to.is_null() { std::ptr::copy_nonoverlapping(p, to, l.size().min(size)); self.dealloc(p, l); }
                to
            }
        }
    }
}

#[global_allocator]
static MEMORY: Memory = Memory;

#[cfg(test)]
mod tests {
    #[test]
    fn blocks_keep_what_is_in_them() {
        let mut v: Vec<u32> = Vec::new();
        for i in 0..3_000_000 { v.push(i); }
        assert!(v.iter().enumerate().all(|(i, x)| *x == i as u32));
        v.truncate(300_000);
        v.shrink_to_fit(); // still large
        assert!(v.len() == 300_000 && v.iter().enumerate().all(|(i, x)| *x == i as u32));
        v.truncate(1000);
        v.shrink_to_fit(); // small again
        v.extend(1000..2_000_000);
        assert!(v.iter().enumerate().all(|(i, x)| *x == i as u32));
        assert!(vec![0u8; 5_000_001].iter().all(|x| *x == 0));
    }
}
