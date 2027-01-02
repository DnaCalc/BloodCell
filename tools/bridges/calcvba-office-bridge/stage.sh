#!/usr/bin/env bash
set -euo pipefail

# Build, symbol-localize (exact 5 bc_vba_office_* C-ABI symbols), verify, and
# atomically stage libcalcvba_office_bridge.a as a regular file for BloodCell.

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/../../.." && pwd)"
CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT_DIR/target/rust-bridges}"
export CARGO_TARGET_DIR

# Strip mold linker env vars (a Rust staticlib does not invoke a linker).
unset CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER
unset CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS

if command -v sccache >/dev/null 2>&1; then
    export RUSTC_WRAPPER="${RUSTC_WRAPPER:-sccache}"
fi

MANIFEST="$SCRIPT_DIR/Cargo.toml"
RAW_ARCHIVE="$CARGO_TARGET_DIR/release/libcalcvba_office_bridge.a"
DEST_DIR="$ROOT_DIR/pkg/calc_vba_office_bridge/vendor/lib"
DEST="$DEST_DIR/libcalcvba_office_bridge.a"
TMP_STAGE=""

TMPDIR="$(mktemp -d)"
cleanup() {
    rm -rf "$TMPDIR"
    if [ -n "$TMP_STAGE" ] && [ -e "$TMP_STAGE" ]; then
        rm -f "$TMP_STAGE"
    fi
}
trap cleanup EXIT

sha256_file() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | awk '{ print $1 }'
    elif command -v shasum >/dev/null 2>&1; then
        shasum -a 256 "$1" | awk '{ print $1 }'
    else
        echo "stage.sh: neither sha256sum nor shasum found" >&2
        return 1
    fi
}

# Build offline first when cached; fall back to online if Cargo.lock deps are not yet cached.
if ! cargo build --release --offline --manifest-path "$MANIFEST"; then
    echo "stage.sh: offline cargo build failed; retrying online..." >&2
    cargo build --release --manifest-path "$MANIFEST"
fi

if [ ! -f "$RAW_ARCHIVE" ]; then
    echo "stage.sh: expected archive not found: $RAW_ARCHIVE" >&2
    exit 1
fi

cat > "$TMPDIR/exports.txt" <<'EOF'
bc_vba_office_buf_free
bc_vba_office_buf_copy
bc_vba_office_read_bin
bc_vba_office_apply_ops
bc_vba_office_form_files
EOF

LC_ALL=C sort "$TMPDIR/exports.txt" > "$TMPDIR/expected_sorted.txt"
sed 's/^/_/' "$TMPDIR/exports.txt" > "$TMPDIR/exports_darwin.txt"

OS="$(uname -s)"
case "$OS" in
    Linux)
        ld -r --force-group-allocation --whole-archive "$RAW_ARCHIVE" --no-whole-archive -o "$TMPDIR/combined.o"
        objcopy --remove-section=.llvm_addrsig --keep-global-symbols="$TMPDIR/exports.txt" "$TMPDIR/combined.o"
        ar rcs "$TMPDIR/localized.a" "$TMPDIR/combined.o"
        nm -g --defined-only "$TMPDIR/localized.a" \
            | awk '/^[[:space:]]*$/ { next } /:$/ { next } { print $NF }' \
            | LC_ALL=C sort > "$TMPDIR/actual_sorted.txt"
        ;;
    Darwin)
        ld -r -exported_symbols_list "$TMPDIR/exports_darwin.txt" -force_load "$RAW_ARCHIVE" -o "$TMPDIR/combined.o"
        ar rcs "$TMPDIR/localized.a" "$TMPDIR/combined.o"
        nm -gU "$TMPDIR/localized.a" \
            | awk '/^[[:space:]]*$/ { next } /:$/ { next } { print $NF }' \
            | sed 's/^_//' \
            | LC_ALL=C sort > "$TMPDIR/actual_sorted.txt"
        ;;
    *)
        echo "stage.sh: unsupported OS for symbol localization: $OS" >&2
        exit 1
        ;;
esac

if ! diff -u "$TMPDIR/expected_sorted.txt" "$TMPDIR/actual_sorted.txt"; then
    echo "stage.sh: symbol localization verification FAILED for libcalcvba_office_bridge.a" >&2
    exit 1
fi

ACTUAL_COUNT="$(wc -l < "$TMPDIR/actual_sorted.txt" | tr -d '[:space:]')"
if [ "$ACTUAL_COUNT" != "5" ]; then
    echo "stage.sh: expected exactly 5 global defined symbols, got $ACTUAL_COUNT" >&2
    exit 1
fi

NEW_SHA="$(sha256_file "$TMPDIR/localized.a")"
mkdir -p "$DEST_DIR"

NEED_STAGE=1
if [ -f "$DEST" ] && [ ! -L "$DEST" ]; then
    OLD_SHA="$(sha256_file "$DEST")"
    if [ "$OLD_SHA" = "$NEW_SHA" ]; then
        NEED_STAGE=0
    fi
fi

if [ "$NEED_STAGE" -eq 1 ]; then
    TMP_STAGE="$DEST_DIR/.libcalcvba_office_bridge.a.tmp.$$"
    cp "$TMPDIR/localized.a" "$TMP_STAGE"
    chmod 0644 "$TMP_STAGE"
    mv -f "$TMP_STAGE" "$DEST"
    TMP_STAGE=""
    echo "staged $DEST (5 global symbols, sha256=$NEW_SHA)"
else
    echo "up-to-date $DEST (5 global symbols, sha256=$NEW_SHA)"
fi

if [ ! -f "$DEST" ] || [ -L "$DEST" ]; then
    echo "stage.sh: staged archive must be a regular file (not symlink): $DEST" >&2
    exit 1
fi
