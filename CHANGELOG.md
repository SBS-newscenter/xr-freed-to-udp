# Changelog

One section per release, written from the merges into `main` since the tag
before it.

## v0.2.3 — 2026-12-30

`server.toml` states the version of NCCP it is written for,
`nccp = "1.0.0"`: server-manager then refuses a field spelt wrong and no
longer passes it over. The dashboard itself is as in v0.2.2.

- Issue #13: State NCCP 1.0.0 in the manifest, and mend the README's list of what the host must have (PR #14)

## v0.2.2 — 2026-12-29

The dashboard reaches a host as a release's package: server-manager
installs and updates it and runs it as a unit of the account's own, and
nothing is built on the host. The repository is named `xr-freed-to-udp`,
as the service is.

- Issue #11: Release the dashboard as a package that runs as the account's own unit (PR #12)

## v0.2.1 — 2026-11-29

The dashboard's backend is the Rust binary `xrfd-dashboard`; the Python
backend and the dashboard's Windows setup scripts are removed.

- Issue #3 (2/6): The Rust crate's foundation: the device's messages and the disk history (PR #5)
- Issue #3 (3/6): What the dashboard knows and the snapshot it sends the page, in Rust (PR #6)
- Issue #3 (4/6): The UDP bridge in Rust (PR #7)
- Issue #3 (5/6): The page's server and the service's entry point in Rust (PR #8)
- Issue #3 (6/7): run.sh starts the Rust binary and install.sh builds it (PR #9)
- Issue #3 (7/7): remove the Python backend and the Windows setup scripts (PR #10)

## v0.2.0 — 2026-11-28

The first tagged release.

- Issue #1: Report a silent device on the page and record what the dashboard hears (PR #2)
- Issue #3 (1/2): The design of the dashboard's backend as a Rust binary (PR #4)
