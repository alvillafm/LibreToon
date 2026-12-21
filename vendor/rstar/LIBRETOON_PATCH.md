# LibreToon security backport

Upstream: rstar 0.12.2, georust/rstar commit `c8c5bf9e41468281d030869d409e3f67f1aaf5b7`, crate checksum `421400d13ccfd26dfa5858199c30a5d76f9c54e0dba7575273025b43c5175dbb`.

The upstream `src/` files are unchanged. Only the normalized Cargo manifest changes:

- Package build metadata: `0.12.2+libretoon.1` identifies this local derivative.
- Internal `heapless` dependency: `0.8` → `0.9.4`, resolving RUSTSEC-2026-0574 through RUSTSEC-2026-0582.

This keeps geo 0.33.1 and rstar's geometry/index implementation unchanged. The backport is selected by the root `[patch.crates-io]`; the root Cargo.lock pins its dependencies. Cargo.toml.orig is the unmodified upstream manifest, not the build manifest. Replace this patch with an appropriate upstream maintenance release when available.

Original MIT and Apache-2.0 licenses are included from the pinned upstream commit. Root application tests cover the geo paths; no claim is made that every upstream benchmark or optional feature was run. Modern Rust may expose upstream lifetime-style warnings that registry builds previously capped.
