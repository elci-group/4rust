//! L2: 4rust runtime for PS4 user space (P0 subset).
//!
//! Provides the process entry point (`_start`), the process parameter
//! block the loader reads from `PT_SCE_PROC_PARAM`, and a panic handler.
//! An application supplies its entry with [`entry!`].
//!
//! P0 scope: no allocator, no TLS, no libc. Later phases add those
//! (directive §9.1).

#![no_std]

use core::ffi::c_int;
use fourrust_sys as sys;

pub mod debug;

/// The PS4 process parameter block (`.data.sce_process_param`).
///
/// Layout per the public OELF specification: size, magic `ORBI`, entry
/// count, SDK version, 32 reserved bytes, then `entry count` pointers
/// (libc, kernel memory and kernel filesystem parameters). P0 links no
/// libc and requests no special memory or filesystem behaviour, so all
/// three entries are null. Whether the loader accepts null entries is a
/// P0 device question (evidence 4R-P0-004).
#[repr(C)]
pub struct ProcessParam {
    size: u64,
    magic: u32,
    entry_count: u32,
    sdk_version: u32,
    reserved: [u32; 9],
    libc_param: usize,
    kernel_mem_param: usize,
    kernel_fs_param: usize,
}

/// SDK version 4.50 written in the PS4's packed form (`0x0450_8101`).
pub const SDK_VERSION: u32 = 0x0450_8101;

// `static mut` places the block in a writable section: the fSELF converter
// expects it at the start of the read-write data segment. Rust code never
// takes a reference to it.
#[used]
#[no_mangle]
#[link_section = ".data.sce_process_param"]
static mut _sceProcessParam: ProcessParam = ProcessParam {
    size: core::mem::size_of::<ProcessParam>() as u64,
    magic: u32::from_le_bytes(*b"ORBI"),
    entry_count: 3,
    sdk_version: SDK_VERSION,
    reserved: [0; 9],
    libc_param: 0,
    kernel_mem_param: 0,
    kernel_fs_param: 0,
};

const _: () = assert!(core::mem::size_of::<ProcessParam>() == 0x50);

/// Arguments the loader passes to `_start` in `rdi`.
#[repr(C)]
pub struct StartArgs {
    pub argc: c_int,
    _pad: c_int,
    pub argv: *const *const core::ffi::c_char,
}

/// Process arguments as seen by the application.
#[derive(Clone, Copy)]
pub struct Args {
    pub argc: i32,
}

extern "Rust" {
    fn __fourrust_main(args: Args) -> i32;
}

/// Process entry. Aligns the stack, then calls [`start`] with the loader's
/// argument block still in `rdi`.
#[unsafe(naked)]
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    core::arch::naked_asm!(
        "and rsp, -16",
        "call {start}",
        "ud2",
        start = sym start,
    )
}

unsafe extern "C" fn start(args: *const StartArgs) -> ! {
    // SAFETY: the loader passes a valid argument block or null.
    let argc = unsafe { args.as_ref() }.map_or(0, |a| a.argc);
    // SAFETY: `__fourrust_main` is defined by the application's `entry!`.
    let code = unsafe { __fourrust_main(Args { argc }) };
    exit(code)
}

/// Terminates the process.
pub fn exit(code: i32) -> ! {
    // SAFETY: `_exit` never returns and accepts any status.
    unsafe { sys::_exit(code) }
}

/// Declares the application entry point.
///
/// ```ignore
/// fourrust_rt::entry!(main);
/// fn main(args: fourrust_rt::Args) -> i32 { 0 }
/// ```
#[macro_export]
macro_rules! entry {
    ($main:path) => {
        #[no_mangle]
        pub fn __fourrust_main(args: $crate::Args) -> i32 {
            let f: fn($crate::Args) -> i32 = $main;
            f(args)
        }
    };
}

#[panic_handler]
fn panic(info: &core::panic::PanicInfo<'_>) -> ! {
    debug::write_str("4rust: panic");
    if let Some(location) = info.location() {
        debug::write_str(" at ");
        debug::write_str(location.file());
    }
    debug::write_str("\n");
    exit(101)
}
