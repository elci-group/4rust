//! L0: raw declarations of PS4 system-library functions used by 4rust.
//!
//! Declarations only, no logic (directive §17.2). Each symbol listed here
//! must also appear in `symbols/<library>.txt`, which drives stub
//! generation. Signatures follow the public OpenOrbis headers'
//! description of the interface.

#![no_std]
#![allow(non_camel_case_types)]

use core::ffi::{c_char, c_int, c_uint, c_void};

pub type size_t = usize;
pub type ssize_t = isize;
pub type off_t = i64;
pub type mode_t = u16;

/// FreeBSD-ABI `open(2)` flags accepted by `sceKernelOpen`.
pub mod oflag {
    use core::ffi::c_int;
    pub const O_RDONLY: c_int = 0x0000;
    pub const O_WRONLY: c_int = 0x0001;
    pub const O_RDWR: c_int = 0x0002;
    pub const O_CREAT: c_int = 0x0200;
    pub const O_TRUNC: c_int = 0x0400;
    pub const O_EXCL: c_int = 0x0800;
}

/// `sceKernel*` functions return 0 or a value ≥ 0 on success and an SCE
/// error code (negative as `c_int`) on failure.
pub const SCE_KERNEL_ERROR_EEXIST: c_int = 0x8002_0011_u32 as c_int;

#[link(name = "kernel", kind = "dylib")]
extern "C" {
    pub fn _exit(status: c_int) -> !;
    pub fn sceKernelDebugOutText(channel: c_int, text: *const c_char) -> c_int;
    pub fn sceKernelOpen(path: *const c_char, flags: c_int, mode: mode_t) -> c_int;
    pub fn sceKernelWrite(fd: c_int, buf: *const c_void, nbytes: size_t) -> ssize_t;
    pub fn sceKernelClose(fd: c_int) -> c_int;
    pub fn sceKernelMkdir(path: *const c_char, mode: mode_t) -> c_int;
    pub fn sceKernelUsleep(microseconds: c_uint) -> c_int;
}
