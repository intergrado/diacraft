#!/usr/bin/env bash
# Chooses the commit that deploy-site.yml (the website by hand) builds, checking what a person typed as the tag before anything uses it. The first job of the workflow
# runs it in a checkout of main with main's whole history and every tag. It writes three lines for the later jobs, which take them from there and not from the input:
#
#   commit=<the commit to build>
#   name=<the tag, or dev-<7 characters of the commit>>     DIACRAFT_BUILD_GIT, as release.yml names a build
#   year=<the year of the commit>                          DIACRAFT_BUILD_YEAR
#
#   packaging/deploy-site-source.sh
#
# Environment:
#   TAG             empty (main's head), or a release tag vMAJOR.MINOR.PATCH (not a pre-release), whose commit is on main and whose version is the one of Cargo.toml there
#   GITHUB_SHA      the head of main that the run was started on
#   GITHUB_OUTPUT   the file the workflow reads to give the three values to the later jobs
set -euo pipefail
export LC_ALL=C

: "${GITHUB_SHA:?}" "${GITHUB_OUTPUT:?}"
tag=${TAG-}

fail() {
    echo "::error::$1"
    exit 1
}

if [ -z "$tag" ]; then
    commit=$GITHUB_SHA
    name="dev-${GITHUB_SHA::7}"
else
    # The whole text must be the tag: nothing before, nothing after, no second line. What was typed is printed quoted (%q), so that it cannot write a command of the runner.
    if ! [[ $tag =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
        fail "$(printf '%q' "$tag") is not a release tag: it is vMAJOR.MINOR.PATCH with no suffix, or empty for the head of main"
    fi
    commit=$(git rev-parse --verify --quiet "refs/tags/$tag^{commit}") || fail "there is no tag $tag in this repository"
    git merge-base --is-ancestor "$commit" "$GITHUB_SHA" || fail "the commit of $tag is not on main"
    # --version prints the version of Cargo.toml, and the pages' download buttons name it: it must be the tag's.
    manifest=$(git show "$commit:Cargo.toml") || fail "there is no Cargo.toml at $tag"
    have=$(awk '/^\[workspace\.package\]/ {f=1; next} /^\[/ {f=0} f && /^version[[:space:]]*=/ {gsub(/^[^"]*"|"[^"]*$/, ""); print; exit}' <<<"$manifest")
    [ "$have" = "${tag#v}" ] || fail "Cargo.toml says version '$have' at $tag"
    name=$tag
fi

# The year of the commit, not of today: a build of one commit is the same build every time (apps/diacraft/build_info.rs).
year=$(git log -1 --format=%cs "$commit" | cut -c1-4)
case $year in [0-9][0-9][0-9][0-9]) ;; *) fail "cannot read the year of the commit" ;; esac

{
    echo "commit=$commit"
    echo "name=$name"
    echo "year=$year"
} >>"$GITHUB_OUTPUT"
echo "Building $name at $commit"
