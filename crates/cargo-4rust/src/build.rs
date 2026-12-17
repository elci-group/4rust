//! `cargo 4rust build`: cross-build, link, convert to fSELF, write the
//! link manifest (directive §6.3, §10.1).

use crate::env;
use crate::exit::{Classify, Failure};
use crate::manifest::{self, LinkManifest};
use crate::stubs;
use crate::Format;
use anyhow::{anyhow, Context};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

/// `paid` (program authority ID) used for homebrew applications.
const HOMEBREW_PAID: &str = "0x3800000000000011";

pub fn run(
    home: &Path,
    format: Format,
    manifest_path: &Path,
    package: &str,
    release: bool,
) -> Result<ExitCode, Failure> {
    let manifest_path = std::fs::canonicalize(manifest_path)
        .with_context(|| format!("finding {}", manifest_path.display()))
        .or_env()?;
    let project = manifest_path
        .parent()
        .ok_or_else(|| Failure::environment(anyhow!("bad manifest path")))?;
    let sysroot = env::console_sysroot(home)?;
    let profile = if release { "release" } else { "debug" };
    let target_dir = project.join("target");
    let out_dir = target_dir.join("4rust").join(profile).join(package);
    std::fs::create_dir_all(&out_dir).or_env()?;

    // 1. Stubs.
    let (stub_dir, symbols) = stubs::generate(home, &sysroot, &target_dir.join("4rust/stubs"))
        .context("generating stub libraries")
        .or_env()?;

    // 2. Cross-compile and link.
    let elf = cargo_build(home, project, &manifest_path, package, release, &stub_dir)?;

    // 3. Convert to OELF + fake-signed eboot.bin.
    let oelf = out_dir.join(format!("{package}.oelf"));
    let eboot = out_dir.join("eboot.bin");
    let oo = env::openorbis_root();
    env::run(
        Command::new(oo.join("bin/linux/create-fself"))
            .env("OO_PS4_TOOLCHAIN", &oo)
            .current_dir(&out_dir)
            .arg(format!("-in={}", elf.display()))
            .arg(format!("-out={}", oelf.display()))
            .arg(format!("--eboot={}", eboot.display()))
            .arg(format!("--paid={HOMEBREW_PAID}"))
            .arg(format!("--library-path={}", stub_dir.display())),
    )
    .context("converting with create-fself")
    .or_env()?;

    // 4. Link manifest with NID cross-check.
    let imports = manifest::imports(&elf, &symbols).map_err(Failure::problem)?;
    manifest::cross_check(&oelf, &imports).map_err(Failure::problem)?;
    let lock = home.join("toolchain.lock");
    let link = LinkManifest {
        schema: "4rust.link-manifest/1",
        package: package.to_string(),
        profile: profile.to_string(),
        elf_sha256: env::sha256_file(&elf).or_internal()?,
        eboot_sha256: env::sha256_file(&eboot).or_internal()?,
        inputs: serde_json::json!({
            "target_spec": env::sha256_file(&home.join(env::TARGET_SPEC)).or_internal()?,
            "linker_script": env::sha256_file(&home.join(env::LINKER_SCRIPT)).or_internal()?,
            "toolchain_lock": if lock.is_file() { Some(env::sha256_file(&lock).or_internal()?) } else { None },
        }),
        imports,
    };
    let manifest_out = out_dir.join("link-manifest.json");
    std::fs::write(
        &manifest_out,
        serde_json::to_string_pretty(&link).or_internal()? + "\n",
    )
    .or_env()?;

    match format {
        Format::Json => println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "schema": "4rust.build/1",
                "elf": elf, "oelf": oelf, "eboot": eboot, "link_manifest": manifest_out,
                "imports": link.imports.len(),
                "lane": "HOST",
            }))
            .or_internal()?
        ),
        Format::Human => {
            println!("    eboot   {}", eboot.display());
            println!(
                "    imports {} (NIDs cross-checked against the converter)",
                link.imports.len()
            );
            println!("    manifest {}", manifest_out.display());
            println!(
                "note: built and converted on the host only; nothing here was run on a console"
            );
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn cargo_build(
    home: &Path,
    project: &Path,
    manifest_path: &Path,
    package: &str,
    release: bool,
    stub_dir: &Path,
) -> Result<PathBuf, Failure> {
    let flags = [
        format!("-Clink-arg=-T{}", home.join(env::LINKER_SCRIPT).display()),
        format!("-Lnative={}", stub_dir.display()),
        "-Clink-arg=--eh-frame-hdr".to_string(),
    ];
    let mut cmd = Command::new("cargo");
    cmd.current_dir(project)
        .arg("build")
        .arg("--manifest-path")
        .arg(manifest_path)
        .args(["-p", package])
        .args(["-Zjson-target-spec", "-Zbuild-std=core,compiler_builtins"])
        .arg("-Zbuild-std-features=compiler-builtins-mem")
        .arg("--target")
        .arg(home.join(env::TARGET_SPEC))
        .arg("--message-format=json-render-diagnostics")
        .env("CARGO_TARGET_X86_64_SONY_PS4_RUSTFLAGS", flags.join(" "))
        .stdout(Stdio::piped());
    if release {
        cmd.arg("--release");
    }
    let mut child = cmd.spawn().context("starting cargo").or_env()?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| Failure::internal(anyhow!("no cargo stdout")))?;
    let mut executable = None;
    for line in BufReader::new(stdout).lines() {
        let line = line.or_internal()?;
        let Ok(msg) = serde_json::from_str::<serde_json::Value>(&line) else {
            continue;
        };
        if msg["reason"] == "compiler-artifact" && msg["target"]["name"] == package {
            if let Some(path) = msg["executable"].as_str() {
                executable = Some(PathBuf::from(path));
            }
        }
    }
    let status = child.wait().or_internal()?;
    if !status.success() {
        return Err(Failure::problem(anyhow!("cargo build failed ({status})")));
    }
    executable.ok_or_else(|| Failure::problem(anyhow!("package {package} produced no executable")))
}
