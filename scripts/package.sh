#!/usr/bin/env bash
#
# Make the dashboard's package, the one file a release carries, from which
# server-manager installs the service on ts5-server.
#
#   scripts/package.sh TAG PROGRAM PAGE OUT_DIR
#
#   TAG      the release's tag as written, vMAJOR.MINOR.PATCH
#   PROGRAM  the built server, dashboard/server/target/release/xrfd-dashboard
#   PAGE     the built page, dashboard/frontend/dist
#   OUT_DIR  the folder the package is written into, made when missing
#
# Writes OUT_DIR/<repository>-TAG-linux-x86_64.tar.gz, <repository> being the
# repository's name as server.toml states it, and prints its path. The archive
# holds one folder, named as the file without .tar.gz, and in it:
#
#   xrfd-dashboard              the server
#   dashboard/frontend/dist/    the page, every file of PAGE
#   dashboard/setup/            what starts the server, and root's one step
#   server.toml, README.md, CHANGELOG.md
#   VERSION                     the tag, on one line
#
# The page and dashboard/setup/ stand where the repository has them, so the
# server finds the page from the top folder of either. dashboard/setup/ is the
# files git tracks there, so nothing the tree gained by hand is packed. A
# folder is mode 755, a file 755 where the tree's is executable and 644
# otherwise, and every entry belongs to uid and gid 0: the account that built
# it means nothing on a host.
#
# The server is refused when it asks for a C library newer than Debian 13's,
# which is ts5-server's: there it would not start.
#
# Exits 2 on a wrong call, a tag of another shape, a program that is not a
# file or a page with no index.html; 1 when the server is refused or a file
# cannot be read or written. The package is assembled in a hidden folder
# inside OUT_DIR and moved into place whole, so a failure leaves none there.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
readonly ROOT
# The C library of Debian 13, ts5-server's system.
readonly GLIBC_CEILING=2.41

# The folder the package is assembled in. Global, not local to main: the EXIT
# trap runs after main has returned, when main's locals are gone.
STAGE=""

die() {
  local status="$1"
  shift
  printf 'package.sh: %s\n' "$*" >&2
  exit "${status}"
}

remove_stage() {
  if [[ -n "${STAGE}" ]]; then
    rm -rf -- "${STAGE}"
  fi
}

# The repository's name: what follows the slash in server.toml's `repository`.
repository_name() {
  local line
  while IFS= read -r line; do
    if [[ "${line}" =~ ^repository\ *=\ *\"[A-Za-z0-9._-]+/([A-Za-z0-9._-]+)\" ]]; then
      printf '%s\n' "${BASH_REMATCH[1]}"
      return
    fi
  done <"${ROOT}/server.toml"
  die 1 "${ROOT}/server.toml names no repository as OWNER/NAME"
}

# Refuse a program that asks for a version of the C library newer than the
# ceiling. Versions are compared as numbers, so GLIBC_2.9 is older than
# GLIBC_2.41.
check_c_library() {
  local program="$1"
  local needs
  local line
  local -a versions=()
  needs="$(readelf --version-info --wide -- "${program}" 2>&1)" ||
    die 1 "cannot read the versions the program ${program} asks for: ${needs##*$'\n'}"
  while IFS= read -r line; do
    if [[ "${line}" =~ Name:\ GLIBC_([0-9]+(\.[0-9]+)+) ]]; then
      versions+=("${BASH_REMATCH[1]}")
    fi
  done <<<"${needs}"
  local newest
  newest="$(printf '%s\n' "${GLIBC_CEILING}" "${versions[@]}" | sort -V | tail -n 1)"
  if [[ "${newest}" != "${GLIBC_CEILING}" ]]; then
    die 1 "the program ${program} asks for GLIBC_${newest}, newer than ${GLIBC_CEILING}, Debian 13's: it would not start on the host"
  fi
}

# Copy the files named on standard input, NUL between them, from FROM into TO
# by the same paths, each with the mode the package gives it.
copy_files() {
  local from="$1"
  local to="$2"
  local path
  local mode
  while IFS= read -r -d '' path; do
    mode=0644
    if [[ -x "${from}/${path}" ]]; then mode=0755; fi
    install -D -m "${mode}" -- "${from}/${path}" "${to}/${path}" ||
      die 1 "cannot copy ${from}/${path}"
  done
}

# Fill TOP, the package's one folder.
fill() {
  local top="$1"
  local tag="$2"
  local program="$3"
  local page="$4"
  install -d -m 0755 -- "${top}" || die 1 "cannot make ${top}"
  install -m 0755 -- "${program}" "${top}/xrfd-dashboard" ||
    die 1 "cannot copy the program ${program}"
  (cd -- "${page}" && find . -type f -print0) | copy_files "${page}" "${top}/dashboard/frontend/dist" ||
    die 1 "cannot copy the page ${page}"
  git -C "${ROOT}" ls-files -z --error-unmatch -- dashboard/setup | copy_files "${ROOT}" "${top}" ||
    die 1 "cannot copy the files git tracks in ${ROOT}/dashboard/setup"
  install -m 0644 -- "${ROOT}/server.toml" "${ROOT}/README.md" "${ROOT}/CHANGELOG.md" "${top}/" ||
    die 1 "cannot copy the repository's files from ${ROOT}"
  printf '%s\n' "${tag}" >"${top}/VERSION" || die 1 "cannot write ${top}/VERSION"
  # The mode of a folder install -D makes on the way is 755 in one system's
  # coreutils and the caller's umask in another's.
  find "${top}" -type d -exec chmod 0755 -- {} + || die 1 "cannot set the folders' mode"
  chmod 0644 -- "${top}/VERSION" || die 1 "cannot set the mode of ${top}/VERSION"
}

main() {
  if (($# != 4)); then
    die 2 "usage: scripts/package.sh TAG PROGRAM PAGE OUT_DIR"
  fi
  local tag="$1"
  local program="$2"
  local page="$3"
  local out_dir="$4"
  if [[ ! "${tag}" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    die 2 "the tag '${tag}' is not vMAJOR.MINOR.PATCH"
  fi
  if [[ ! -f "${program}" ]]; then
    die 2 "the program '${program}' is not a file"
  fi
  if [[ ! -f "${page}/index.html" ]]; then
    die 2 "the page '${page}' holds no index.html: it is not built"
  fi
  check_c_library "${program}"

  local name
  name="$(repository_name)-${tag}-linux-x86_64"
  mkdir -p -- "${out_dir}" || die 1 "cannot make ${out_dir}"
  trap remove_stage EXIT
  STAGE="$(mktemp -d "${out_dir}/.package.XXXXXX")" || die 1 "cannot make a folder in ${out_dir}"
  fill "${STAGE}/${name}" "${tag}" "${program}" "${page}"

  tar --create --gzip --file "${STAGE}/${name}.tar.gz" --directory "${STAGE}" \
    --sort=name --owner=0 --group=0 --numeric-owner "${name}" ||
    die 1 "cannot write the archive of ${name}"
  mv -- "${STAGE}/${name}.tar.gz" "${out_dir}/${name}.tar.gz" ||
    die 1 "cannot move the archive into ${out_dir}"
  printf '%s\n' "${out_dir}/${name}.tar.gz"
}

main "$@"
