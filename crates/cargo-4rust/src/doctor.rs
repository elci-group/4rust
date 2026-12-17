//! `cargo 4rust doctor`: verify the toolchain and record it (directive §6.5).

use crate::env::{self, capture};
use crate::exit::{Classify, Failure};
use crate::Format;
use anyhow::anyhow;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use std::process::{Command, ExitCode};

/// One doctor check.
#[derive(Serialize)]
struct Check {
    name: &'static str,
    ok: bool,
    detail: String,
}

/// `toolchain.lock`: what a build was made with. Evidence records cite its hash.
#[derive(Serialize, Deserialize, PartialEq, Eq, Debug)]
pub struct ToolchainLock {
    pub schema: String,
    /// Tool name → identity (version string or SHA-256).
    pub tools: BTreeMap<String, String>,
}

pub fn run(home: &Path, format: Format, locked: bool) -> Result<ExitCode, Failure> {
    let mut checks = Vec::new();
    let mut tools = BTreeMap::new();

    // Host platform (ADR-4R-012).
    let host_ok = cfg!(all(target_os = "linux", target_arch = "x86_64"));
    checks.push(Check {
        name: "host",
        ok: host_ok,
        detail: format!(
            "{}-{} (supported: x86_64-linux, ADR-4R-012)",
            std::env::consts::ARCH,
            std::env::consts::OS
        ),
    });

    // Nightly rustc selected by console/rust-toolchain.toml.
    let rustc = capture(
        Command::new("rustc")
            .arg("-vV")
            .current_dir(home.join(env::CONSOLE_DIR)),
    );
    match rustc {
        Ok(text) => {
            let release = field(&text, "release:");
            let commit = field(&text, "commit-hash:");
            let nightly = release.contains("nightly");
            checks.push(Check {
                name: "rustc (console)",
                ok: nightly,
                detail: if nightly {
                    format!("{release} ({commit})")
                } else {
                    format!("{release}: build-std needs a nightly toolchain")
                },
            });
            tools.insert("rustc".into(), format!("{release} {commit}"));
        }
        Err(e) => checks.push(Check {
            name: "rustc (console)",
            ok: false,
            detail: format!("{e:#}"),
        }),
    }

    // rust-src and rust-lld inside that sysroot.
    match env::console_sysroot(home) {
        Ok(sysroot) => {
            let src = sysroot.join("lib/rustlib/src/rust/library/core/Cargo.toml");
            checks.push(Check {
                name: "rust-src",
                ok: src.is_file(),
                detail: if src.is_file() {
                    "installed".into()
                } else {
                    "missing: rustup component add rust-src --toolchain nightly".into()
                },
            });
            let lld = env::rust_lld(&sysroot);
            checks.push(hash_check("rust-lld", &lld, &mut tools));
        }
        Err(f) => checks.push(Check {
            name: "rust sysroot",
            ok: false,
            detail: format!("{:#}", f.error),
        }),
    }

    // clang (stub generation; C dependencies from P3).
    match capture(Command::new(env::clang()).arg("--version")) {
        Ok(text) => {
            let first = text.lines().next().unwrap_or_default().to_string();
            checks.push(Check {
                name: "clang",
                ok: true,
                detail: first.clone(),
            });
            tools.insert("clang".into(), first);
        }
        Err(e) => checks.push(Check {
            name: "clang",
            ok: false,
            detail: format!("{e:#}"),
        }),
    }

    // OpenOrbis tools (external programs only; nothing is linked from them).
    let oo = env::openorbis_root();
    for tool in ["create-fself", "create-gp4", "PkgTool.Core", "readoelf"] {
        checks.push(hash_check(
            tool,
            &oo.join("bin/linux").join(tool),
            &mut tools,
        ));
    }
    let archive = env::deps_dir().join("openorbis-v0.5.4.tar.gz");
    if archive.is_file() {
        let ok = env::sha256_file(&archive)
            .map(|h| h == env::OPENORBIS_ARCHIVE_SHA256)
            .unwrap_or(false);
        checks.push(Check {
            name: "openorbis archive",
            ok,
            detail: if ok {
                format!(
                    "{} sha256 matches the published digest",
                    env::OPENORBIS_VERSION
                )
            } else {
                "sha256 does not match the pinned digest".into()
            },
        });
    }
    tools.insert("openorbis".into(), env::OPENORBIS_VERSION.into());

    // 4rust's own inputs.
    for (name, rel) in [
        ("target spec", env::TARGET_SPEC),
        ("linker script", env::LINKER_SCRIPT),
    ] {
        checks.push(hash_check(name, &home.join(rel), &mut tools));
    }

    let lock = ToolchainLock {
        schema: "4rust.toolchain-lock/1".into(),
        tools,
    };
    let lock_path = home.join("toolchain.lock");
    let lock_status = if locked {
        let existing: ToolchainLock = std::fs::read(&lock_path)
            .map_err(anyhow::Error::from)
            .and_then(|b| serde_json::from_slice(&b).map_err(anyhow::Error::from))
            .or_env()?;
        let matches = existing == lock;
        checks.push(Check {
            name: "toolchain.lock",
            ok: matches,
            detail: if matches {
                "matches".into()
            } else {
                "differs from the current toolchain".into()
            },
        });
        "verified"
    } else {
        let text = serde_json::to_string_pretty(&lock).or_internal()? + "\n";
        std::fs::write(&lock_path, text).or_env()?;
        "written"
    };

    let healthy = checks.iter().all(|c| c.ok);
    match format {
        Format::Json => {
            let report = serde_json::json!({
                "schema": "4rust.doctor/1",
                "ok": healthy,
                "checks": checks,
                "toolchain_lock": lock_status,
            });
            println!("{}", serde_json::to_string_pretty(&report).or_internal()?);
        }
        Format::Human => {
            println!("4rust doctor ({})", home.display());
            for c in &checks {
                println!(
                    "  {:<4} {:<18} {}",
                    if c.ok { "ok" } else { "FAIL" },
                    c.name,
                    c.detail
                );
            }
            println!("toolchain.lock {lock_status}");
        }
    }

    if healthy {
        Ok(ExitCode::SUCCESS)
    } else if locked
        && checks
            .iter()
            .filter(|c| !c.ok)
            .all(|c| c.name == "toolchain.lock")
    {
        Err(Failure::problem(anyhow!(
            "toolchain differs from toolchain.lock"
        )))
    } else {
        Err(Failure::environment(anyhow!(
            "toolchain incomplete; see the failed checks above"
        )))
    }
}

fn hash_check(name: &'static str, path: &Path, tools: &mut BTreeMap<String, String>) -> Check {
    match env::sha256_file(path) {
        Ok(hash) => {
            tools.insert(name.to_string(), format!("sha256:{hash}"));
            Check {
                name,
                ok: true,
                detail: path.display().to_string(),
            }
        }
        Err(e) => Check {
            name,
            ok: false,
            detail: format!("{e:#}"),
        },
    }
}

fn field(text: &str, key: &str) -> String {
    text.lines()
        .find_map(|l| l.strip_prefix(key))
        .map(|v| v.trim().to_string())
        .unwrap_or_default()
}
