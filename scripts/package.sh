#!/usr/bin/env bash
# Builds a release tarball for a glibc target and its checksum:
#   scripts/package.sh [TARGET]    (default: the host's)
#   -> target/dist/termway-vVERSION-ARCH-linux-gnu.tar.gz{,.sha256}
# Not musl: on 282x60 cells its allocator and memcpy cost 2-3x the CPU of glibc's.
# To cross-build, set CARGO_TARGET_<TARGET>_LINKER and OBJCOPY.
set -euo pipefail
cd "$(dirname "$0")/.."
# Oldest glibc to support: Ubuntu 22.04, Debian 12 and Fedora 35 have it.
MAX_GLIBC=2.34

target=${1:-$(rustc -vV | sed -n 's/^host: //p')}
version=$(cargo metadata --locked --no-deps --format-version 1 |
  python3 -c 'import json, sys; print(json.load(sys.stdin)["packages"][0]["version"])')
name=termway-v$version-${target/-unknown/}
dist=target/dist
stage=$dist/$name

# Panic messages should not carry the build machine's paths.
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo --remap-path-prefix=$PWD=/termway"
# rustc's own LLD marks glibc versions used only by weak references as weak. GNU ld, the
# default on aarch64, makes them mandatory and the binary would not start on older glibc.
lld=$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld
RUSTFLAGS+=" -Clink-arg=-B$lld -Clink-arg=-fuse-ld=lld"
cargo build --release --locked --bin termway --target "$target"

rm -rf "$stage"
mkdir -p "$stage"
# Function names stay for backtraces.
"${OBJCOPY:-objcopy}" --strip-debug "target/$target/release/termway" "$stage/termway"
chmod 755 "$stage/termway"

# Weak references (std probes for newer functions) do not stop older systems.
needed=$(readelf --version-info --wide "$stage/termway" | grep -v WEAK | grep -oP 'Name: GLIBC_\K[0-9.]+' | sort -V | tail -1)
if [[ -z $needed || $(printf '%s\n' "$needed" "$MAX_GLIBC" | sort -V | tail -1) != "$MAX_GLIBC" ]]; then
  echo "package.sh: the binary needs glibc ${needed:-(unknown)}, the limit is $MAX_GLIBC" >&2
  exit 1
fi

cp LICENSE-MIT LICENSE-APACHE "$stage/"
python3 scripts/third_party_licenses.py "$target" >"$stage/THIRD-PARTY-LICENSES.txt"
tar -C "$dist" --owner=0 --group=0 --numeric-owner -czf "$dist/$name.tar.gz" "$name"
rm -r "$stage"
(cd "$dist" && sha256sum "$name.tar.gz" >"$name.tar.gz.sha256")
echo "$dist/$name.tar.gz (glibc >= $needed)"
