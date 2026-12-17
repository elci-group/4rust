//! PS4 NID computation.
//!
//! PS4 dynamic linking resolves imports by NID rather than by symbol name
//! (directive §6.3). A NID is derived from the public symbol name:
//!
//! 1. append a fixed 16-byte suffix to the name's bytes;
//! 2. take SHA-1 of the result;
//! 3. reverse the first 8 digest bytes;
//! 4. base64-encode them (standard alphabet), drop the trailing `=`, and
//!    replace `/` with `-`, giving 11 characters.
//!
//! Provenance: the algorithm and suffix are taken from the public OELF
//! specification shipped in the OpenOrbis toolchain documentation
//! (`docs/MD/OELF Specification`). No code was copied. The known-answer
//! vectors in the tests come from the same document and from black-box
//! output of `create-fself` (see `evidence/4R-P0-002.json`).

#![forbid(unsafe_code)]

use sha1::{Digest, Sha1};

/// Suffix appended to every symbol name before hashing.
pub const NID_SUFFIX: [u8; 16] = [
    0x51, 0x8D, 0x64, 0xA6, 0x35, 0xDE, 0xD8, 0xC1, 0xE6, 0xB0, 0x39, 0xB1, 0xC3, 0xE5, 0x52, 0x30,
];

/// Length of an encoded NID.
pub const NID_LEN: usize = 11;

/// Alphabet used both for NIDs (after `/`→`-`) and for library/module indices.
const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+-";

/// A computed NID: 11 ASCII characters from [`ALPHABET`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Nid([u8; NID_LEN]);

impl Nid {
    /// Computes the NID of a symbol name.
    pub fn of(symbol: &str) -> Self {
        let mut hasher = Sha1::new();
        hasher.update(symbol.as_bytes());
        hasher.update(NID_SUFFIX);
        let digest = hasher.finalize();
        let mut bytes = [0u8; 8];
        bytes.copy_from_slice(&digest[..8]);
        bytes.reverse();
        Self(encode8(bytes))
    }

    /// The NID as a string slice.
    pub fn as_str(&self) -> &str {
        // Every byte comes from ALPHABET, which is ASCII.
        std::str::from_utf8(&self.0).unwrap_or_default()
    }
}

impl std::fmt::Display for Nid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Base64-encodes 8 bytes into 11 characters (the 12th, padding, is dropped).
fn encode8(bytes: [u8; 8]) -> [u8; NID_LEN] {
    let mut out = [0u8; NID_LEN];
    let mut bits: u128 = 0;
    for b in bytes {
        bits = (bits << 8) | u128::from(b);
    }
    // 64 bits → pad to 66 bits (11 sextets) with two zero bits.
    bits <<= 2;
    for (i, slot) in out.iter_mut().enumerate() {
        let shift = 6 * (NID_LEN - 1 - i);
        let index = ((bits >> shift) & 0x3F) as usize;
        *slot = ALPHABET[index];
    }
    out
}

/// Encodes a library or module index as used in the `NID#L#M` import form.
///
/// Returns `None` for indices outside the single-character range.
pub fn encode_index(index: u32) -> Option<char> {
    ALPHABET.get(index as usize).map(|&b| char::from(b))
}

/// Formats an import entry: `NID#<library>#<module>`.
pub fn import_entry(symbol: &str, library: u32, module: u32) -> Option<String> {
    Some(format!(
        "{}#{}#{}",
        Nid::of(symbol),
        encode_index(library)?,
        encode_index(module)?
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Vectors from the OELF specification's usleep example. Its seventh
    /// entry (`P330P3dFF68`, labelled `sce_needLibc`) is excluded: that
    /// label does not hash to that NID, so the label is wrong in the source.
    const SPEC_VECTORS: &[(&str, &str)] = &[
        ("printf", "hcuQgD53UxM"),
        ("sceKernelUsleep", "1jfXLRVzisc"),
        ("catchReturnFromMain", "XKRegsFpEpk"),
        ("exit", "uMei1W9uyNo"),
        ("_init_env", "bzQExy189ZI"),
        ("atexit", "8G2LB+A3rzg"),
    ];

    #[test]
    fn spec_known_answers() {
        for (symbol, expected) in SPEC_VECTORS {
            assert_eq!(Nid::of(symbol).as_str(), *expected, "symbol {symbol}");
        }
    }

    #[test]
    fn nid_shape() {
        for name in ["", "a", "sceKernelLoadStartModule", "Ω"] {
            let nid = Nid::of(name);
            assert_eq!(nid.as_str().len(), NID_LEN);
            assert!(nid.as_str().bytes().all(|b| ALPHABET.contains(&b)));
        }
    }

    #[test]
    fn index_encoding() {
        assert_eq!(encode_index(0), Some('A'));
        assert_eq!(encode_index(1), Some('B'));
        assert_eq!(encode_index(63), Some('-'));
        assert_eq!(encode_index(64), None);
        assert_eq!(
            import_entry("sceKernelUsleep", 0, 1).as_deref(),
            Some("1jfXLRVzisc#A#B")
        );
    }
}
