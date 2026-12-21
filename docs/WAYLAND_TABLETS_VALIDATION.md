# Wayland tablet implementation · validation

16 December 2026. See [behavior, limitations and the GNOME hardware checklist](WAYLAND_TABLETS.md).

## Changes under test

- `src/tablet_wayland.rs`: Linux-only reader sharing the root window's libwayland connection, protocol object ownership, bounded delivery, cursor handling and shutdown.
- `src/tablet_wayland_events.rs`: protocol-frame mapping, action queue, coordinate conversion, modifiers, pressure samples and injected-button cancellation. The same mapping is tested on Windows.
- `src/tablet.rs`, `src/main.rs`: initialization, pre-egui input hook, diagnostics and shutdown; existing Windows Ink/WinTab, AppKit and XInput paths are retained.
- `src/canvas.rs`, `src/raster.rs`: select the pressure packet associated with a sampled pen position.
- Cargo dependencies reuse versions already locked. No project-format or release-version change.

## Checks

- **Full Windows regression suite:** 669 passed, 0 failed, 78 ignored, 22.36 seconds in the final run. The ignored manual benchmarks/visual checks were not counted as passes. [Log](WAYLAND_TABLETS_EVIDENCE_2026-12-16/TESTS.txt).
- **Windows Clippy, all targets:** no new warnings; 311 existing warnings remain within the repository's warning budget. [Log](WAYLAND_TABLETS_EVIDENCE_2026-12-16/CLIPPY_WINDOWS.txt).
- **Linux cross-target Clippy, all targets:** successful full-application and test type check; no warnings or errors in the new Wayland modules. Existing diagnostics elsewhere were retained. [Result](WAYLAND_TABLETS_EVIDENCE_2026-12-16/LINUX_CHECK.txt).
- **Formatting and whitespace:** `cargo fmt --all -- --check` and `git diff --check` passed.
- **Windows release build:** successful `cargo build --release --locked`, 3 minutes 20 seconds. The launcher executable `target/release/libretoon.exe` is updated; FileVersion/ProductVersion remain 1.2.0. [Log](WAYLAND_TABLETS_EVIDENCE_2026-12-16/RELEASE_WINDOWS.txt).

The Linux cross-target checks run on Windows with the Rust Linux standard library. ALSA's generated Rust declarations are type-checked with an **ALSA-only pkg-config metadata shim** in `target/qa/wayland-cross-check/pkg-config-alsa.cmd`; no actual Linux ALSA library is present or linked. This enables checking the full Linux application and test sources, including eframe's real input/shutdown APIs. It does **not** constitute a native Linux executable build or execution test.

## Automated coverage

- Ordered protocol-frame motion and pressure, tip and both barrel buttons, eraser type and release on leave.
- Foreign surfaces, invalid coordinates, tools without pressure capability, and missing initial position.
- Focus loss, queue overflow and mouse use after pen hover, without retained pen pressure or stuck injected buttons.
- Modifier propagation, repeated positions and UI zoom conversion.
- Pressure packets drive LibreToon's actual brush-width profile.
- Injected pointer events traverse the real egui canvas, create vector artwork with pressure, and can be undone. Coalesced movements are included in this regression.

## Still to validate physically

**GNOME/Mutter + a real tablet is pending**, including Fedora 45 from the report. The same applies to KDE and other compositors for this LibreToon implementation. No physical pen-pressure, latency, eraser, cursor or multimonitor claim is inferred from simulated events or from PhotoCraft's tests. The full acceptance checklist is in [WAYLAND_TABLETS.md](WAYLAND_TABLETS.md#gnome-hardware-acceptance-checklist).

Native Linux linking/packaging and a launch in the actual distributed package also remain to be verified in the Linux environment. The existing Linux packaging workflow runs `cargo test --locked` and the release build; no workflow has been triggered or published by this change.
