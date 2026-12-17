//! Sparse image fixture for code that addresses globals by fixed RVAs.
//! The heap or stack can be below the first RVA on Windows. Reserve the
//! prefix instead of subtracting the RVA from an unrelated allocation.

use std::ffi::c_void;
use std::ops::Range;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn VirtualAlloc(address: *mut c_void, size: usize, kind: u32, protect: u32) -> *mut c_void;
    fn VirtualFree(address: *mut c_void, size: usize, kind: u32) -> i32;
}

pub(crate) struct Image(usize);

impl Image {
    pub fn base(&self) -> usize {
        self.0
    }

    pub fn new(span: Range<usize>) -> Self {
        const MEM_RESERVE: u32 = 0x2000;
        const MEM_COMMIT: u32 = 0x1000;
        const PAGE_NOACCESS: u32 = 1;
        const PAGE_READWRITE: u32 = 4;
        assert!(!span.is_empty());
        // SAFETY: let Windows choose a free range covering all fixture RVAs.
        let ptr = unsafe { VirtualAlloc(std::ptr::null_mut(), span.end, MEM_RESERVE, PAGE_NOACCESS) };
        assert!(!ptr.is_null());
        let image = Self(ptr as usize);
        // SAFETY: only the fixture's globals need writable, zeroed backing.
        let start = (image.0 + span.start) as *mut c_void;
        assert!(!unsafe { VirtualAlloc(start, span.len(), MEM_COMMIT, PAGE_READWRITE) }.is_null());
        image
    }
}

impl Drop for Image {
    fn drop(&mut self) {
        const MEM_RELEASE: u32 = 0x8000;
        // SAFETY: this is the original reservation owned by this fixture.
        unsafe { VirtualFree(self.0 as *mut c_void, 0, MEM_RELEASE) };
    }
}
