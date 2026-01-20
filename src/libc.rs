use std::ffi::c_int;

unsafe extern "C" {
    pub unsafe fn putchar(c: c_int) -> c_int;
    pub unsafe fn getchar() -> c_int;
}
