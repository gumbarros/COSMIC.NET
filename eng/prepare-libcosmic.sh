#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
root=$PWD
revision=a5384bcb2d12bd392304f62f4f6c71934451aec8
iced_revision=0fd022eb8c086ca9c6a0312adb2e0597977beb25
url=https://github.com/pop-os/libcosmic.git
patch="$root/eng/patches/iced-sctk-shutdown.patch"
sources="$root/native/.upstream"
patch_id=$(git hash-object "$patch")
checkout="libcosmic-$revision-$patch_id"

mkdir -p -- "$sources"
exec 9>"$sources/.prepare.lock"
flock 9
if [[ ! -f "$sources/$checkout/.cosmic-net-prepared" ]]; then
    stage=$(mktemp -d "$sources/stage.XXXXXXXX")
    trap 'rm -rf -- "$stage"' EXIT
    # Reuse an unmodified Cargo checkout when available, including submodules.
    cargo_cache=${CARGO_HOME:-"$HOME/.cargo"}
    cached=
    for candidate in "$cargo_cache"/git/checkouts/libcosmic-*/"${revision:0:7}"; do
        if [[ -f "$candidate/iced/Cargo.toml" ]] &&
            [[ $(git -C "$candidate" rev-parse HEAD) == "$revision" ]] &&
            [[ $(git -C "$candidate/iced" rev-parse HEAD) == "$iced_revision" ]] &&
            git -C "$candidate" diff --quiet HEAD &&
            git -C "$candidate/iced" diff --quiet HEAD; then
            cached=$candidate
            break
        fi
    done
    if [[ -n "$cached" ]]; then
        cp -a -- "$cached/." "$stage/"
    else
        git -C "$stage" init --quiet
        git -C "$stage" remote add origin "$url"
        git -C "$stage" fetch --quiet --depth 1 origin "$revision"
        git -C "$stage" checkout --quiet --detach FETCH_HEAD
        git -C "$stage" submodule update --init --recursive --depth 1
    fi
    [[ $(git -C "$stage" rev-parse HEAD) == "$revision" ]]
    [[ $(git -C "$stage/iced" rev-parse HEAD) == "$iced_revision" ]]
    git -C "$stage/iced" apply "$patch"
    touch "$stage/.cosmic-net-prepared"
    mv -- "$stage" "$sources/$checkout"
    trap - EXIT
fi
if [[ $(readlink "$sources/libcosmic" || true) != "$checkout" ]]; then
    ln -sfn -- "$checkout" "$sources/libcosmic"
fi
