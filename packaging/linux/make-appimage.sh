#!/usr/bin/env bash
# Makes the AppImage of DiaCraft, one file that runs on most Linux desktops without installing. The release workflow's Linux jobs run it, after the
# archive and the .deb.
#
#   packaging/linux/make-appimage.sh NAME OUT_DIR BIN_DIR
#
#   NAME     what goes in the file name: the release's version (0.2.0), or a label for a test build. Letters, digits, `.`, `_` and `-` only. A tag (v0.2.0) is named
#            as its version, with no `v` in the file name.
#   OUT_DIR  where the file is written; created when it is not there.
#   BIN_DIR  a folder holding the release programs `diacraft` and `diacraft-cli`, `stencils/` beside them (`cargo xtask stencils` writes it) and `language-packs/`
#            (`packaging/language-packs.sh fetch` writes it): the script stops when one is not there or holds files that are not the build's (packaging/stencils.sh, packs.sh).
#
# Environment (the first two required):
#   APPIMAGETOOL      the path of the `appimagetool` AppImage of the CPU the programs are built for. The release workflow downloads one version of it and checks its SHA-256.
#                     It carries `zsyncmake`, which writes the `.zsync` file below.
#   APPIMAGE_RUNTIME  the path of the type 2 runtime file of the same CPU (`runtime-x86_64` or `runtime-aarch64`). appimagetool fetches a runtime from the internet when it
#                     is not given one, and the one it fetches changes from day to day: this one is pinned and checked too.
#   DIACRAFT_REPOSITORY  optional: the owner/name of the GitHub repository the file is released from (the release workflow gives its own). With it the AppImage holds
#                     the update information of the AppImage specification, `gh-releases-zsync|owner|name|latest|diacraft-*-linux-CPU.AppImage.zsync`, which
#                     AppImageUpdate reads to fetch only what changed in the newest release, and the `.zsync` file of that update is written beside the AppImage: the
#                     release holds both. Without it the file has no update information and no `.zsync` is written.
#
# Writes OUT_DIR/diacraft-NAME-linux-CPU.AppImage (CPU is x86_64 or aarch64, read from the programs) and prints its path. The name follows the downloads' (diacraft-<version>-
# linux-<cpu>), and not the AppImage convention (Name-Version-arch.AppImage): the update information above reads only the `.zsync` file's name, by its pattern.
#
# What is in it (the AppDir): both programs under usr/bin, the launcher entry and the icon (at the top, as appimagetool wants them, and under usr/share, where a
# desktop looks), the licence files under usr/share/doc/diacraft, the stencil files under usr/share/diacraft/stencils (the program of usr/bin reads
# `../share/diacraft/stencils`), the spelling dictionaries under usr/share/diacraft/language-packs, and AppRun, which starts the window program, or the command line:
#   ./diacraft-X.AppImage ARGS...             runs `diacraft ARGS...`
#   ./diacraft-X.AppImage --cli ARGS...       runs `diacraft-cli ARGS...`
#   a link named diacraft-cli to the file     runs `diacraft-cli` with its arguments
# Nothing else is bundled: the programs load the window system, Vulkan and OpenGL libraries from the machine they run on, as the archive's do (its README says which).
# An AppImage mounts itself through FUSE; where FUSE is not there, `--appimage-extract-and-run` runs it with no mount, as the release workflow does, and
# `--appimage-extract` unpacks it into a folder `squashfs-root`.
#
# Uses bash 3.2 syntax like the other scripts.
set -euo pipefail

script=make-appimage.sh
# shellcheck source=packaging/common.sh
source "$(dirname "$0")/../common.sh"

[ $# -eq 3 ] || die "usage: make-appimage.sh NAME OUT_DIR BIN_DIR"
name=$1
out=$2
bin=$3
check_name "$name"
name=$(file_version "$name")
[ -d "$bin" ] || die "no such folder: $bin"
bin=$(cd "$bin" && pwd)
[ -n "${APPIMAGETOOL:-}" ] && [ -f "$APPIMAGETOOL" ] || die "APPIMAGETOOL must be the path of appimagetool"
[ -n "${APPIMAGE_RUNTIME:-}" ] && [ -f "$APPIMAGE_RUNTIME" ] || die "APPIMAGE_RUNTIME must be the path of the type 2 runtime"
# Both made absolute: appimagetool is an AppImage that unpacks itself and runs from a folder of its own, where a path relative to this one means nothing.
appimagetool=$(cd "$(dirname "$APPIMAGETOOL")" && pwd)/$(basename "$APPIMAGETOOL")
appimage_runtime=$(cd "$(dirname "$APPIMAGE_RUNTIME")" && pwd)/$(basename "$APPIMAGE_RUNTIME")
mkdir -p "$out"
out=$(cd "$out" && pwd)

arch=$(programs_arch linux "$bin")
case $arch in
x86_64) appimage_arch=x86_64 ;;
*) appimage_arch=aarch64 ;;
esac
set_version_from_name "$name"

# Where a newer release is found: the latest release of the repository (GitHub's "latest": a pre-release is not one), and this CPU's .zsync file in it, whatever its
# version is. set_repo_url refuses a repository that is not owner/name, so no character of the update information's own (`|`) comes from the name.
set_repo_url
update=""
if [ -n "${DIACRAFT_REPOSITORY:-}" ]; then
    update="gh-releases-zsync|${DIACRAFT_REPOSITORY%%/*}|${DIACRAFT_REPOSITORY#*/}|latest|diacraft-*-linux-$(file_arch linux "$arch").AppImage.zsync"
fi

stage=$(mktemp -d "${TMPDIR:-/tmp}/diacraft-appimage.XXXXXX")
trap 'rm -rf "$stage"' EXIT
# Absolute, since appimagetool is run from $out.
stage=$(cd "$stage" && pwd)
dir=$stage/AppDir
docs=$dir/usr/share/doc/diacraft
install -d -m 755 "$dir/usr/bin" "$dir/usr/share/applications" "$dir/usr/share/icons/hicolor/256x256/apps" "$docs"

install -m 755 "$bin/diacraft" "$bin/diacraft-cli" "$dir/usr/bin/"
# The entry as it is in the other downloads: `Exec=diacraft -- %f`, which AppRun finds in usr/bin. appimagetool wants one at the top of the AppDir, and the icon beside it,
# named as the entry's Icon (app.diacraft); the same two are put where a desktop's own tools look.
install -m 644 "$root/packaging/linux/app.diacraft.desktop" "$dir/app.diacraft.desktop"
install -m 644 "$root/packaging/linux/app.diacraft.desktop" "$dir/usr/share/applications/app.diacraft.desktop"
install -m 644 "$root/assets/branding/diacraft-icon-256.png" "$dir/app.diacraft.png"
install -m 644 "$root/assets/branding/diacraft-icon-256.png" "$dir/usr/share/icons/hicolor/256x256/apps/app.diacraft.png"
ln -s app.diacraft.png "$dir/.DirIcon"
stage_documents "$dir/usr/share"
install -d -m 755 "$dir/usr/share/diacraft"
add_stencils "$bin/stencils" "$dir/usr/share/diacraft/stencils"
add_language_packs "$bin/language-packs" "$dir/usr/share/diacraft/language-packs"
add_licences "$docs"
chmod 644 "$docs"/*
need_licences "$docs"

cat >"$dir/AppRun" <<'APPRUN'
#!/bin/sh
# What the AppImage runs when it starts: the window program, or the command line when it is asked for (see packaging/linux/make-appimage.sh).
set -eu
here=$(dirname "$(readlink -f "$0")")
# The AppImage runtime sets ARGV0 to the name it was started by: a link named diacraft-cli starts the command line.
case "${ARGV0:-}" in
diacraft-cli | */diacraft-cli) exec "$here/usr/bin/diacraft-cli" "$@" ;;
esac
if [ "${1:-}" = "--cli" ]; then
    shift
    exec "$here/usr/bin/diacraft-cli" "$@"
fi
exec "$here/usr/bin/diacraft" "$@"
APPRUN
chmod 755 "$dir/AppRun"
need "$dir/AppRun" "$dir/app.diacraft.desktop" "$dir/app.diacraft.png" "$dir/usr/bin/diacraft" "$dir/usr/bin/diacraft-cli"

file=$out/diacraft-$name-linux-$(file_arch linux "$arch").AppImage
rm -f "$file" "$file.zsync"
# --appimage-extract-and-run: appimagetool is an AppImage itself, and a build machine has no FUSE to mount it. --no-appstream: the package has no AppStream data to check.
# VERSION names the version in the entry the file carries. It is run in $out: with update information it runs zsyncmake, which writes the .zsync file in the folder
# it is in. OWD, which the runtime of a mounted AppImage sets and appimagetool goes back to, is unset so that it stays there.
(cd "$out" && unset OWD && ARCH=$appimage_arch VERSION=$version "$appimagetool" --appimage-extract-and-run --no-appstream ${update:+--updateinformation "$update"} \
    --runtime-file "$appimage_runtime" "$dir" "$file" >&2)
[ -s "$file" ] || die "the AppImage was not written: $file"
# appimagetool only warns when it has no zsyncmake: an AppImage that asks for a .zsync the release does not hold would fail to update for everyone.
if [ -n "$update" ]; then
    [ -s "$file.zsync" ] || die "the .zsync file was not written: $file.zsync (appimagetool writes it with the zsyncmake it carries)"
fi
chmod 755 "$file"
echo "$file"
