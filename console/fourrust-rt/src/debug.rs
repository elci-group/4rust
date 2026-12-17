//! Kernel debug-text output (the P0 log sink; directive §9.5).

use core::ffi::c_char;
use fourrust_sys as sys;

const CHUNK: usize = 255;

/// Writes `text` to the kernel debug channel, in NUL-terminated chunks.
pub fn write_str(text: &str) {
    for chunk in text.as_bytes().chunks(CHUNK) {
        let mut buf = [0u8; CHUNK + 1];
        buf[..chunk.len()].copy_from_slice(chunk);
        // SAFETY: `buf` is NUL-terminated and outlives the call.
        unsafe {
            sys::sceKernelDebugOutText(0, buf.as_ptr().cast::<c_char>());
        }
    }
}

/// Writes formatted text to the kernel debug channel without allocating.
///
/// Output longer than the internal buffer is sent in several chunks.
pub fn write_fmt(args: core::fmt::Arguments<'_>) {
    let mut sink = Sink {
        buf: [0; CHUNK],
        len: 0,
    };
    if core::fmt::write(&mut sink, args).is_err() {
        write_str("4rust: debug formatting failed\n");
    }
    sink.flush();
}

/// Formats like `format!` and writes to the kernel debug channel.
#[macro_export]
macro_rules! debugln {
    ($($arg:tt)*) => {
        $crate::debug::write_fmt(format_args!("{}\n", format_args!($($arg)*)))
    };
}

struct Sink {
    buf: [u8; CHUNK],
    len: usize,
}

impl Sink {
    fn flush(&mut self) {
        if self.len > 0 {
            // The buffer only ever holds whole UTF-8 sequences (see write_str).
            if let Ok(text) = core::str::from_utf8(&self.buf[..self.len]) {
                write_str(text);
            }
            self.len = 0;
        }
    }
}

impl core::fmt::Write for Sink {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for c in s.chars() {
            let mut tmp = [0u8; 4];
            let encoded = c.encode_utf8(&mut tmp).as_bytes();
            if self.len + encoded.len() > self.buf.len() {
                self.flush();
            }
            self.buf[self.len..self.len + encoded.len()].copy_from_slice(encoded);
            self.len += encoded.len();
        }
        Ok(())
    }
}
