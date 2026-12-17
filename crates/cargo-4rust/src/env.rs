//! Locating the 4rust installation and the external tools it drives.

use crate::exit::{Classify, Failure};
use anyhow::{anyhow, Context};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Target spec path, relative to the 4rust home.
pub const TARGET_SPEC: &str = "targets/x86_64-sony-ps4.json";
/// Linker script path, relative to the 4rust home.
pub const LINKER_SCRIPT: &str = "link/orbis.ld";
/// Console workspace, relative to the 4rust home.
pub const CONSOLE_DIR: &str = "console";
/// Stub symbol lists, relative to the 4rust home.
pub const SYMBOLS_DIR: &str = "console/fourrust-sys/symbols";
/// OpenOrbis release 4rust is evaluated against (ADR-4R-002).
pub const OPENORBIS_VERSION: &str = "v0.5.4";
/// SHA-256 of the OpenOrbis v0.5.4 release archive, as published by GitHub.
pub const OPENORBIS_ARCHIVE_SHA256: &str =
    "3c7cd5bb593ca74fa1c13fd59f3938dc0fc07985167f7275063019e63abe4526";

/// Resolves the 4rust home directory.
pub fn resolve_home(explicit: Option<&Path>) -> Result<PathBuf, Failure> {
    if let Some(path) = explicit {
        return check_home(path.to_path_buf());
    }
    if let Some(path) = std::env::var_os("FOURRUST_HOME") {
        return check_home(PathBuf::from(path));
    }
    let cwd = std::env::current_dir().or_env()?;
    cwd.ancestors()
        .find(|dir| dir.join(TARGET_SPEC).is_file())
        .map(Path::to_path_buf)
        .ok_or_else(|| {
            Failure::environment(anyhow!(
                "no 4rust home found: pass --home, set FOURRUST_HOME, or run inside the 4rust repository"
            ))
        })
}

fn check_home(path: PathBuf) -> Result<PathBuf, Failure> {
    if path.join(TARGET_SPEC).is_file() {
        Ok(path)
    } else {
        Err(Failure::environment(anyhow!(
            "{} is not a 4rust home (missing {TARGET_SPEC})",
            path.display()
        )))
    }
}

/// Per-machine cache of operator-fetched third-party toolchains:
/// `$FOURRUST_DEPS`, else `$XDG_CACHE_HOME/4rust/deps`, else
/// `~/.cache/4rust/deps`. Kept outside the repository so third-party code
/// is never committed or analysed as 4rust's own.
pub fn deps_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("FOURRUST_DEPS") {
        return PathBuf::from(dir);
    }
    let cache = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
        .unwrap_or_else(|| PathBuf::from(".cache"));
    cache.join("4rust/deps")
}

/// Root of the OpenOrbis toolchain: `$OO_PS4_TOOLCHAIN`, else the pinned
/// copy in [`deps_dir`].
pub fn openorbis_root() -> PathBuf {
    std::env::var_os("OO_PS4_TOOLCHAIN").map_or_else(
        || deps_dir().join("openorbis-v0.5.4/OpenOrbis/PS4Toolchain"),
        PathBuf::from,
    )
}

/// The nightly sysroot selected by the console workspace's rust-toolchain.toml.
pub fn console_sysroot(home: &Path) -> Result<PathBuf, Failure> {
    let out = capture(
        Command::new("rustc")
            .arg("--print")
            .arg("sysroot")
            .current_dir(home.join(CONSOLE_DIR)),
    )
    .context("running rustc in the console workspace")
    .or_env()?;
    Ok(PathBuf::from(out.trim()))
}

/// `rust-lld` inside a sysroot.
pub fn rust_lld(sysroot: &Path) -> PathBuf {
    sysroot.join("lib/rustlib/x86_64-unknown-linux-gnu/bin/rust-lld")
}

/// The C compiler used for stubs and, later, C dependencies.
pub fn clang() -> PathBuf {
    std::env::var_os("CC_x86_64_sony_ps4").map_or_else(|| PathBuf::from("clang"), PathBuf::from)
}

/// Runs a command and returns its stdout, failing on non-zero exit.
pub fn capture(cmd: &mut Command) -> anyhow::Result<String> {
    let output = cmd
        .output()
        .with_context(|| format!("starting {:?}", cmd.get_program()))?;
    if !output.status.success() {
        return Err(anyhow!(
            "{:?} exited with {}: {}",
            cmd.get_program(),
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Runs a command, inheriting stdio, failing on non-zero exit.
pub fn run(cmd: &mut Command) -> anyhow::Result<()> {
    let status = cmd
        .status()
        .with_context(|| format!("starting {:?}", cmd.get_program()))?;
    if status.success() {
        Ok(())
    } else {
        Err(anyhow!("{:?} exited with {status}", cmd.get_program()))
    }
}

/// SHA-256 of a file, as lowercase hex.
pub fn sha256_file(path: &Path) -> anyhow::Result<String> {
    let bytes = std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    Ok(sha256_hex(&bytes))
}

/// SHA-256 of bytes, as lowercase hex.
pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
