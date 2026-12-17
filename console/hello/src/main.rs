//! P0 feasibility probe (directive §20, P0).
//!
//! Proves that Rust code built by `cargo 4rust build` loads and runs on a
//! PS4. It leaves three independent traces an operator can check:
//!
//! 1. kernel debug text lines starting `4rust:`;
//! 2. the file `/data/4rust/p0-hello.txt`, whose lines (all but `argc`)
//!    must equal `docs/p0/expected-p0-hello.txt`, which the host test
//!    `p0_report` generates from this same `report.rs`;
//! 3. a clean process exit after about two seconds.

#![no_std]
#![no_main]

mod report;

use core::fmt::Write;
use fourrust_rt::{debugln, entry, Args};
use fourrust_sys as sys;

entry!(main);

const DIR: &[u8] = b"/data/4rust\0";
const FILE: &[u8] = b"/data/4rust/p0-hello.txt\0";

fn main(args: Args) -> i32 {
    debugln!("4rust: hello from Rust on PS4");

    let mut report = Buf::new();
    if let Err(e) = report::write_report(&mut report, args.argc) {
        debugln!("4rust: report formatting failed: {e}");
        return 2;
    }

    let status = match write_file(report.as_bytes()) {
        Ok(()) => {
            debugln!("4rust: wrote /data/4rust/p0-hello.txt");
            0
        }
        Err(failure) => {
            debugln!(
                "4rust: file write failed at {}: {:#010x}",
                failure.stage,
                failure.code
            );
            1
        }
    };

    debugln!("4rust: exiting with status {status} in 2 s");
    // SAFETY: plain sleep call.
    unsafe {
        sys::sceKernelUsleep(2_000_000);
    }
    status
}

/// Where a file write failed, with the SCE error code.
struct WriteFailure {
    stage: &'static str,
    code: u32,
}

fn check(stage: &'static str, rc: isize) -> Result<isize, WriteFailure> {
    if rc < 0 {
        Err(WriteFailure {
            stage,
            code: rc as u32,
        })
    } else {
        Ok(rc)
    }
}

fn write_file(contents: &[u8]) -> Result<(), WriteFailure> {
    use sys::oflag::{O_CREAT, O_TRUNC, O_WRONLY};
    // SAFETY: paths are NUL-terminated statics; buffers outlive the calls.
    unsafe {
        let rc = sys::sceKernelMkdir(DIR.as_ptr().cast(), 0o777);
        if rc != sys::SCE_KERNEL_ERROR_EEXIST {
            check("mkdir", rc as isize)?;
        }
        let fd = check(
            "open",
            sys::sceKernelOpen(FILE.as_ptr().cast(), O_WRONLY | O_CREAT | O_TRUNC, 0o644) as isize,
        )? as i32;
        let written = check(
            "write",
            sys::sceKernelWrite(fd, contents.as_ptr().cast(), contents.len()),
        );
        let closed = check("close", sys::sceKernelClose(fd) as isize);
        written?;
        closed?;
    }
    Ok(())
}

/// Fixed-size text buffer; writes past the end are truncated.
struct Buf {
    data: [u8; 512],
    len: usize,
}

impl Buf {
    const fn new() -> Self {
        Self {
            data: [0; 512],
            len: 0,
        }
    }
    fn as_bytes(&self) -> &[u8] {
        &self.data[..self.len]
    }
}

impl Write for Buf {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let room = self.data.len() - self.len;
        let n = s.len().min(room);
        self.data[self.len..self.len + n].copy_from_slice(&s.as_bytes()[..n]);
        self.len += n;
        Ok(())
    }
}
