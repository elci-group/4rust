//! Deterministic P0 report text. `core`-only so the host test
//! `crates/cargo-4rust/tests/p0_report.rs` compiles this same file and
//! checks it against `docs/p0/expected-p0-hello.txt`.

use core::fmt::{self, Write};

/// Writes the report. `argc` is printed last so the golden file can omit it.
pub fn write_report<W: Write>(out: &mut W, argc: i32) -> fmt::Result {
    writeln!(out, "4rust P0 hello")?;
    writeln!(out, "fnv1a64={:016x}", fnv1a64(b"Write once in Rust."))?;
    writeln!(
        out,
        "mul64={:016x}",
        0x9E37_79B9_7F4A_7C15u64.wrapping_mul(0xD1B5_4A32_D192_ED03)
    )?;
    writeln!(out, "f64={:.17e}", core::hint::black_box(1.0f64) / 3.0)?;
    writeln!(out, "argc={argc}")
}

/// 64-bit FNV-1a.
pub fn fnv1a64(data: &[u8]) -> u64 {
    data.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}
