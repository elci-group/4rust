#!/usr/bin/env bash
# P0 hand packaging (directive §20, P0): wraps the hello probe's eboot.bin
# into an installable homebrew PKG. `cargo 4rust package` replaces this in P4.
#
# Uses OpenOrbis create-gp4 and LibOrbisPkg PkgTool.Core as external
# programs only (ADR-4R-002/004). Nothing from them is linked into output.
set -euo pipefail
cd "$(dirname "$0")/.."
HOME4R=$PWD

TITLE="4rust P0 Hello"
TITLE_ID="FRST00000"                                  # homebrew range, not retail
CONTENT_ID="IV0000-${TITLE_ID}_00-FOURRUSTP0HELLO0"   # 16-char label
APP_VER="01.00"

OO="${OO_PS4_TOOLCHAIN:-${FOURRUST_DEPS:-${XDG_CACHE_HOME:-$HOME/.cache}/4rust/deps}/openorbis-v0.5.4/OpenOrbis/PS4Toolchain}"
PKGTOOL="$OO/bin/linux/PkgTool.Core"
export DOTNET_SYSTEM_GLOBALIZATION_INVARIANT=1

OUT="$HOME4R/console/target/4rust/release/hello"
EBOOT="$OUT/eboot.bin"
[[ -f "$EBOOT" ]] || { echo "missing $EBOOT: run 'cargo 4rust build -p hello --release' in console/" >&2; exit 3; }

STAGE="$OUT/pkg"
mkdir -p "$STAGE/sce_sys"
cp "$EBOOT" "$STAGE/eboot.bin"
python3 -I "$HOME4R/scripts/make-icon.py" "$STAGE/sce_sys/icon0.png"

SFO="$STAGE/sce_sys/param.sfo"
"$PKGTOOL" sfo_new "$SFO"
set_entry() { "$PKGTOOL" sfo_setentry "$SFO" "$1" --type "$2" --maxsize "$3" --value "$4"; }
set_entry APP_TYPE           Integer 4   1
set_entry APP_VER            Utf8    8   "$APP_VER"
set_entry ATTRIBUTE          Integer 4   0
set_entry CATEGORY           Utf8    4   gd
set_entry CONTENT_ID         Utf8    48  "$CONTENT_ID"
set_entry DOWNLOAD_DATA_SIZE Integer 4   0
set_entry SYSTEM_VER         Integer 4   0
set_entry TITLE              Utf8    128 "$TITLE"
set_entry TITLE_ID           Utf8    12  "$TITLE_ID"
set_entry VERSION            Utf8    8   "$APP_VER"

cd "$STAGE"
"$OO/bin/linux/create-gp4" -out pkg.gp4 --content-id="$CONTENT_ID" \
    --files "eboot.bin sce_sys/param.sfo sce_sys/icon0.png"
"$PKGTOOL" pkg_build pkg.gp4 "$OUT"

PKG="$OUT/$CONTENT_ID.pkg"
# Round-trip check: the packaged eboot must be the one we built.
VERIFY="$OUT/pkg-verify"
mkdir -p "$VERIFY"
"$PKGTOOL" pkg_extract "$PKG" "$VERIFY" >/dev/null
got=$(find "$VERIFY" -name eboot.bin -exec sha256sum {} + | cut -c1-64)
want=$(sha256sum "$EBOOT" | cut -c1-64)
[[ "$got" == "$want" ]] || { echo "packaged eboot.bin differs from the build" >&2; exit 1; }

echo "pkg     $PKG"
echo "sha256  $(sha256sum "$PKG" | cut -c1-64)"
echo "eboot   $want (round-trip verified)"
echo "note: host-built only; install on a homebrew-enabled console you own to run it"
