//! The link manifest (directive §6.3): what an executable imports, by NID.

use crate::stubs::SymbolMap;
use anyhow::{bail, Context};
use fourrust_nid::Nid;
use object::{Object, ObjectSymbol};
use serde::Serialize;
use std::path::Path;

#[derive(Serialize)]
pub struct Import {
    pub symbol: String,
    pub nid: String,
    pub library: String,
}

#[derive(Serialize)]
pub struct LinkManifest {
    pub schema: &'static str,
    pub package: String,
    pub profile: String,
    pub elf_sha256: String,
    pub eboot_sha256: String,
    pub inputs: serde_json::Value,
    pub imports: Vec<Import>,
}

/// Reads the undefined dynamic symbols of the linked ELF and assigns each
/// one to the stub library that provides it.
pub fn imports(elf: &Path, symbols: &SymbolMap) -> anyhow::Result<Vec<Import>> {
    let data = std::fs::read(elf).with_context(|| format!("reading {}", elf.display()))?;
    let file = object::File::parse(&*data).context("parsing the linked ELF")?;
    let mut imports = Vec::new();
    for sym in file.dynamic_symbols() {
        if !sym.is_undefined() {
            continue;
        }
        let name = sym.name().context("dynamic symbol name")?;
        if name.is_empty() {
            continue;
        }
        let library = symbols
            .iter()
            .find(|(_, list)| list.iter().any(|s| s == name))
            .map(|(lib, _)| lib.clone());
        let Some(library) = library else {
            bail!("unresolved import {name}: add it to a symbols/<library>.txt list");
        };
        imports.push(Import {
            symbol: name.to_string(),
            nid: Nid::of(name).to_string(),
            library,
        });
    }
    imports.sort_by(|a, b| a.symbol.cmp(&b.symbol));
    Ok(imports)
}

/// Confirms every computed NID appears in the converted OELF's import table.
/// This checks `fourrust-nid` against the converter on every build.
pub fn cross_check(oelf: &Path, imports: &[Import]) -> anyhow::Result<()> {
    let data = std::fs::read(oelf).with_context(|| format!("reading {}", oelf.display()))?;
    let missing: Vec<_> = imports
        .iter()
        .filter(|i| {
            let needle = format!("{}#", i.nid);
            !data.windows(needle.len()).any(|w| w == needle.as_bytes())
        })
        .map(|i| format!("{} ({})", i.symbol, i.nid))
        .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        bail!(
            "NIDs missing from the converted OELF: {}",
            missing.join(", ")
        )
    }
}
