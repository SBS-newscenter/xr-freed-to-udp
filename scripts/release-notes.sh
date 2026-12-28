#!/usr/bin/env bash
#
# Print a release's text: the section of the changelog its tag heads. The
# release's workflow runs it before it builds anything, so a tag that says
# another version than the server's manifest, or a version the changelog has
# no section for, ends the run there and no package is made.
#
#   scripts/release-notes.sh TAG VERSION CHANGELOG
#
#   TAG        the tag being released, as written: v0.2.1
#   VERSION    the version dashboard/server/Cargo.toml names: 0.2.1
#   CHANGELOG  the changelog to read: CHANGELOG.md
#
# A section opens with its heading, `## v0.2.1 — 2026-11-29`, and ends at the
# next line that begins `## `. The lines between are printed as they stand.
#
# Exits 1, with one line on stderr, when TAG is not `v` followed by VERSION,
# which is checked before CHANGELOG is opened, or when CHANGELOG has no
# section for TAG, or one with nothing but blank lines; 2 on a wrong call or
# a CHANGELOG that cannot be read.
set -euo pipefail

die() {
  local status="$1"
  shift
  printf 'release-notes.sh: %s\n' "$*" >&2
  exit "${status}"
}

# Print the lines of TAG's section in CHANGELOG; refuse a section that is
# missing or holds nothing but blank lines.
print_section() {
  local tag="$1"
  local changelog="$2"
  local -a lines=()
  local inside=0
  local has_text=0
  local line
  while IFS= read -r line || [[ -n "${line}" ]]; do
    if ((inside)) && [[ "${line}" == "## "* ]]; then
      break
    elif ((inside)); then
      lines+=("${line}")
      if [[ "${line}" =~ [^[:space:]] ]]; then has_text=1; fi
    elif [[ "${line}" == "## ${tag} — "* ]]; then
      inside=1
    fi
  done <"${changelog}"

  if ((!has_text)); then
    die 1 "${changelog} has no section for ${tag}, headed '## ${tag} — <date>' and holding text"
  fi
  printf '%s\n' "${lines[@]}"
}

main() {
  if (($# != 3)); then
    die 2 "usage: scripts/release-notes.sh TAG VERSION CHANGELOG"
  fi
  local tag="$1"
  local version="$2"
  local changelog="$3"
  if [[ "${tag}" != "v${version}" ]]; then
    die 1 "the tag ${tag} is not v${version}, the version the server's manifest names"
  fi
  if [[ ! -f "${changelog}" || ! -r "${changelog}" ]]; then
    die 2 "cannot read the changelog ${changelog}"
  fi
  print_section "${tag}" "${changelog}"
}

main "$@"
