// PCRE2 handles native matching and capture storage. Translate the supported
// Python syntax first, including character classes from the target Python.
use std::ffi::c_void;
use std::ptr::NonNull;
#[cfg_attr(target_os = "linux", link(name = "pcre2-8", kind = "static"))]
// The macOS application builder passes the exact static archive to Apple's linker.
#[cfg_attr(not(any(target_os = "linux", app_pcre2_archive)), link(name = "pcre2-8"))]
extern "C" {
    fn pcre2_compile_8(
        p: *const u8,
        n: usize,
        opts: u32,
        error: *mut i32,
        offset: *mut usize,
        ctx: *const c_void,
    ) -> *mut c_void;
    fn pcre2_pattern_info_8(code: *const c_void, what: u32, out: *mut c_void) -> i32;
    fn pcre2_code_free_8(code: *mut c_void);
    fn pcre2_match_data_create_from_pattern_8(
        code: *const c_void,
        ctx: *const c_void,
    ) -> *mut c_void;
    fn pcre2_match_data_free_8(data: *mut c_void);
    fn pcre2_match_8(
        code: *const c_void,
        text: *const u8,
        len: usize,
        start: usize,
        flags: u32,
        data: *mut c_void,
        ctx: *const c_void,
    ) -> i32;
    fn pcre2_get_ovector_pointer_8(data: *mut c_void) -> *const usize;
    fn pcre2_get_ovector_count_8(data: *const c_void) -> u32;
}
struct Pcre(NonNull<c_void>);
struct MatchData(NonNull<c_void>);
impl Drop for Pcre {
    fn drop(&mut self) {
        unsafe { pcre2_code_free_8(self.0.as_ptr()) };
    }
}
impl Drop for MatchData {
    fn drop(&mut self) {
        unsafe { pcre2_match_data_free_8(self.0.as_ptr()) };
    }
}
impl Pcre {
    fn new(source: &str, flags: u32) -> Result<Self, String> {
        let (mut error, mut offset) = (0, 0);
        let opts = 0x80000
            | if flags & 8 != 0 { 0x400 } else { 0 }
            | if flags & 16 != 0 { 0x20 } else { 0 };
        // Both input buffers live through this call. PCRE2 owns the returned code.
        let ptr = unsafe {
            pcre2_compile_8(
                source.as_ptr(),
                source.len(),
                opts,
                &mut error,
                &mut offset,
                std::ptr::null(),
            )
        };
        NonNull::new(ptr).map(Self).ok_or_else(||format!("re.error: invalid regular expression (native error {error}, translated byte {offset})"))
    }
    fn search(
        &self,
        text: &str,
        start: usize,
        flags: u32,
    ) -> Result<Option<CaptureRanges>, String> {
        let ptr =
            unsafe { pcre2_match_data_create_from_pattern_8(self.0.as_ptr(), std::ptr::null()) };
        let data = MatchData(NonNull::new(ptr).ok_or("MemoryError: regex match data")?);
        let n = unsafe {
            pcre2_match_8(
                self.0.as_ptr(),
                text.as_ptr(),
                text.len(),
                start,
                flags,
                data.0.as_ptr(),
                std::ptr::null(),
            )
        };
        if n == -1 {
            return Ok(None);
        }
        if n <= 0 {
            return Err(format!("RuntimeError: regex matching failed ({n})"));
        }
        // The match-data handle owns two PCRE2_SIZEs per capture, including
        // group zero. Trailing groups beyond the return count are unmatched.
        let count = unsafe { pcre2_get_ovector_count_8(data.0.as_ptr()) } as usize;
        let raw = unsafe {
            std::slice::from_raw_parts(pcre2_get_ovector_pointer_8(data.0.as_ptr()), 2 * n as usize)
        };
        let mut caps = Vec::with_capacity(count);
        for pair in raw.chunks_exact(2) {
            caps.push(if pair[0] == usize::MAX {
                None
            } else {
                Some((pair[0], pair[1]))
            });
        }
        caps.resize(count, None);
        Ok(Some(caps))
    }
}
