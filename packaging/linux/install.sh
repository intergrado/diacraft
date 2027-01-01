#!/bin/sh
# Installs DiaCraft for the current user from the unpacked download's bin/ and share/ folders.
# The programs go in ~/.local/bin. The desktop entry, icons, MIME registration, stencil files, spelling dictionaries and licences go in ~/.local/share.
# Needs no administrator rights.
#
#   ./install.sh              install
#   ./install.sh --uninstall  remove what an install put there
#
# PREFIX (default ~/.local) is the folder the files go under. Choose a prefix different from the unpacked download.
#
# DiaCraft can run during an install. The installer writes the programs to temporary files before moving them into place.
set -eu

here=$(CDPATH= cd -P -- "$(dirname "$0")" && pwd -P)
prefix=${PREFIX:-$HOME/.local}
if [ -d "$prefix" ] && [ "$(CDPATH= cd -P -- "$prefix" 2>/dev/null && pwd -P)" = "$here" ]; then
    echo "install.sh: PREFIX points to the unpacked folder. Choose a different folder." >&2
    exit 1
fi

id=app.diacraft
source_bin=$here/bin
source_share=$here/share
source_entry=$source_share/applications/$id.desktop
source_icon=$source_share/icons/hicolor/256x256/apps/$id.png
source_docs=$source_share/doc/diacraft
source_stencils=$source_share/diacraft/stencils
source_packs=$source_share/diacraft/language-packs
bin=$prefix/bin
entry=$prefix/share/applications/$id.desktop
icon=$prefix/share/icons/hicolor/256x256/apps/$id.png
docs=$prefix/share/doc/diacraft
# The stencil files are named with the digest of their bytes. The installer removes files it supersedes after the programs are in place.
stencil_suffix=.diacraft-stencil
stencils=$prefix/share/diacraft/stencils
# A pack's first line identifies it for removal during install or uninstall.
packs=$prefix/share/diacraft/language-packs
pack_marker="# A separate work under its own licence, shipped beside DiaCraft and not linked into it."
# The licence files of the download: the two licences DiaCraft is offered under, the credits and attributions, and the licences of the crates it is built from.
licences="LICENSE-MIT LICENSE-APACHE NOTICE ATTRIBUTION.md THIRD-PARTY-LICENSES.txt"

# Keep the list of owned resources explicit, so uninstall cannot delete somebody else's MIME types or theme icons.
document_paths() {
    echo "mime/packages/app.diacraft.xml"
    for size in 48 128; do
        for type in diacraft vsdx vssx vstx odg; do
            echo "icons/hicolor/${size}x${size}/mimetypes/app.diacraft-$type.png"
        done
    done
}
# Takes away the stencil files of the stencils folder, but for those the folder $1 holds, and nothing else in it. With "" for $1, none stays.
remove_stencils() {
    for f in "$stencils"/*"$stencil_suffix"; do
        # A pattern that matches nothing stays as it is.
        [ -e "$f" ] || continue
        if [ -n "$1" ] && [ -e "$1/${f##*/}" ]; then
            continue
        fi
        rm -f "$f"
    done
}
# Whether the folder $1 is a pack folder of DiaCraft's.
is_ours() {
    [ -f "$1/pack.toml" ] && [ "$(head -n 1 "$1/pack.toml")" = "$pack_marker" ]
}
# Takes away the pack folders of DiaCraft, but for those the folder $1 holds, and nothing else in the packs folder. With "" for $1, none stays.
remove_packs() {
    for d in "$packs"/*/; do
        d=${d%/}
        is_ours "$d" || continue
        if [ -n "$1" ] && [ -d "$1/${d##*/}" ]; then
            continue
        fi
        rm -rf "$d"
    done
}
# What is being written under a new name: taken away when the script stops.
new=
new_app=
new_cli=
trap 'rm -rf "$new" "$new_app" "$new_cli"' EXIT
trap 'exit 1' HUP INT TERM
# Puts a copy of the file $1 in the place of $2, with the mode $3: written under a new name beside it and renamed over it, so that the file there is replaced whole or not at all.
put() {
    new=$(mktemp "$2.XXXXXX")
    cp "$1" "$new"
    chmod "$3" "$new"
    mv -f "$new" "$2"
    new=
}
refresh_caches() {
    # Refresh the desktop's caches when it has the tools; the menu entry also shows up without them, at the next login.
    if command -v update-mime-database >/dev/null 2>&1; then
        update-mime-database "$prefix/share/mime" >/dev/null 2>&1 || true
    fi
    if command -v update-desktop-database >/dev/null 2>&1; then
        update-desktop-database "$prefix/share/applications" >/dev/null 2>&1 || true
    fi
    if command -v gtk-update-icon-cache >/dev/null 2>&1; then
        gtk-update-icon-cache -q -t "$prefix/share/icons/hicolor" >/dev/null 2>&1 || true
    fi
}

if [ "${1:-}" = "--uninstall" ]; then
    rm -f "$bin/diacraft" "$bin/diacraft-cli" "$entry" "$icon"
    for f in $(document_paths); do
        rm -f "$prefix/share/$f"
    done
    refresh_caches
    for f in $licences; do
        rm -f "$docs/$f"
    done
    remove_stencils ""
    remove_packs ""
    # Only if it is empty: a folder that holds something else stays.
    rmdir "$docs" 2>/dev/null || true
    rmdir "$stencils" "$packs" "$prefix/share/diacraft" 2>/dev/null || true
    echo "DiaCraft removed from $prefix"
    exit 0
fi
if [ $# -ne 0 ]; then
    echo "usage: install.sh [--uninstall]" >&2
    exit 2
fi

need_file() {
    if [ ! -f "$1" ]; then
        echo "install.sh: $1 is missing: run this script from the unpacked folder" >&2
        exit 1
    fi
}
for f in "$source_bin/diacraft" "$source_bin/diacraft-cli" "$source_entry" "$source_icon"; do
    need_file "$f"
done
for f in $licences; do
    need_file "$source_docs/$f"
done

for f in $(document_paths); do
    [ -f "$source_share/$f" ] || { echo "install.sh: missing share/$f" >&2; exit 1; }
done
# The stencil files: the folder and at least one file in it, looked at before anything is put in place.
[ -d "$source_stencils" ] || { echo "install.sh: $source_stencils is missing: run this script from the unpacked folder" >&2; exit 1; }
found=
for f in "$source_stencils"/*"$stencil_suffix"; do
    if [ -e "$f" ]; then
        found=yes
    fi
done
[ -n "$found" ] || { echo "install.sh: $source_stencils holds no stencil file: run this script from the unpacked folder" >&2; exit 1; }
# The dictionaries: looked at before anything is put in place.
found=
for d in "$source_packs"/*/; do
    if [ -f "${d}spelling.dic" ]; then
        found=yes
    fi
done
[ -n "$found" ] || { echo "install.sh: $source_packs holds no dictionary: run this script from the unpacked folder" >&2; exit 1; }
for f in $(document_paths); do
    # `-D`, which makes the folders of a file, is GNU's `install` alone: they are made first, with the rights 755 that `-D` gives them whatever the caller's umask.
    (umask 022 && mkdir -p "$prefix/share/${f%/*}")
    install -m 644 "$source_share/$f" "$prefix/share/$f"
done

mkdir -p "$bin" "$prefix/share/applications" "$prefix/share/icons/hicolor/256x256/apps" "$docs" "$stencils" "$packs"
# What the programs read goes in first.
for f in "$source_stencils"/*"$stencil_suffix"; do
    put "$f" "$stencils/${f##*/}" 644
done
# Each pack folder is made whole under a new name before it takes the place of the one there is.
for d in "$source_packs"/*/; do
    d=${d%/}
    pack=$packs/${d##*/}
    new=$(mktemp -d "$pack.XXXXXX")
    cp -R "$d/." "$new/"
    find "$new" -type d -exec chmod 755 {} +
    find "$new" -type f -exec chmod 644 {} +
    if is_ours "$pack"; then
        rm -rf "$pack"
    fi
    if [ -d "$pack" ]; then
        # A folder of this name that is not DiaCraft's: the files go into it.
        cp -R "$new/." "$pack/"
        rm -rf "$new"
    else
        mv "$new" "$pack"
    fi
    new=
done
put "$source_icon" "$icon" 644
for f in $licences; do
    put "$source_docs/$f" "$docs/$f" 644
done
# Both programs are written under new names before either takes the old one's place. A rename works on a program that runs, where a copy over it is refused (Text file busy).
new_app=$(mktemp "$bin/diacraft.XXXXXX")
new_cli=$(mktemp "$bin/diacraft-cli.XXXXXX")
cp "$source_bin/diacraft" "$new_app"
cp "$source_bin/diacraft-cli" "$new_cli"
chmod 755 "$new_app" "$new_cli"
mv -f "$new_app" "$bin/diacraft"
mv -f "$new_cli" "$bin/diacraft-cli"
# The entry starts the program by the full path it was installed to, so it works when ~/.local/bin is not on the desktop's PATH.
new=$(mktemp "$entry.XXXXXX")
sed "s|^Exec=diacraft |Exec=\"$bin/diacraft\" |" "$source_entry" >"$new"
chmod 644 "$new"
mv -f "$new" "$entry"
new=
# What an older download left goes now: the programs that were there read it until they were replaced.
remove_stencils "$source_stencils"
remove_packs "$source_packs"

refresh_caches

echo "DiaCraft installed in $prefix"
case ":$PATH:" in
*":$bin:"*) ;;
*) echo "Add $bin to your PATH to run diacraft and diacraft-cli from a terminal." ;;
esac
