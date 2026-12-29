#!/usr/bin/env bash
# Exercise the no-Cargo build paths with isolated tools and cached releases.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
fixture="$(mktemp -d)"
trap 'rm -rf -- "$fixture"' EXIT
repo="$fixture/repo"
bin="$fixture/bin"
dist="$repo/dist/hwt-tools"
target="$repo/target/release/hwt-tools"
mkdir -p "$bin" "$repo"/{scripts,src,dist,target/release}
cp "$root/scripts/build_hwt_tools.sh" "$repo/scripts/"
touch "$repo"/Cargo.{lock,toml} "$repo/src/main.rs"
for tool in dirname id mkdir find grep head install mktemp mv rm; do
  ln -s "$(command -v "$tool")" "$bin/$tool"
done
build=(env HOME="$fixture" PATH="$bin" /bin/bash "$repo/scripts/build_hwt_tools.sh" --print)
cat > "$bin/docker" <<'ENGINE'
#!/bin/bash
set -eu
printf 'attempt\n' >> "$HOME/attempts"
if [[ $MODE == fail* ]]; then exit 23; fi
printf 'built\n' > "$HOME/repo/target/release/hwt-tools"
ENGINE
chmod +x "$bin/docker"
for mode in fail fail-fresh install-fail success offline-stale offline-fresh offline-unknown; do
  printf 'testing %s\n' "$mode"
  printf 'original\n' > "$dist"
  printf 'cached\n' > "$target"
  chmod +x "$dist" "$target"
  touch -t 200001010000 "$dist"
  : > "$fixture/attempts"
  case "$mode" in
    fail) touch -t 200001010000 "$target" ;;
    install-fail)
      rm "$bin/install"
      cat > "$bin/install" <<'INSTALL'
#!/bin/bash
printf 'partial\n' > "${!#}"
exit 24
INSTALL
      chmod +x "$bin/install" ;;
    success) ln -sf "$(command -v install)" "$bin/install" ;;
    offline-unknown) rm "$repo/Cargo.lock" ;;
    offline-stale) rm "$bin/docker"; touch -t 200001010000 "$target" ;;
  esac
  status=0
  result="$(MODE="$mode" "${build[@]}")" || status=$?
  case "$mode" in
    success|offline-fresh)
      test "$status" = 0 && test "$result" = "$dist" || exit 1
      test -x "$dist"
      expected=built
      if [[ $mode == offline-fresh ]]; then expected=cached; fi
      test "$(cat "$dist")" = "$expected" ;;
    *)
      test "$status" != 0
      test -z "$result"
      test "$(cat "$dist")" = original ;;
  esac
  if [[ $mode != offline-* ]]; then test "$(cat "$fixture/attempts")" = attempt; fi
  test "$(ls -A "$repo/dist")" = hwt-tools
done
