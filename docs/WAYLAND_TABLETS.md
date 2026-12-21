# Native Wayland tablets

Included in **LibreToon 1.2.0 — UI & Workflow Edition**. Implementation began on 16 December 2026. Use a package built from the final source; executables built before this change do not acquire the fix automatically. Real-tablet validation remains pending as described below.

## Input path

The Linux backend binds `zwp_tablet_manager_v2` on the **same Wayland display connection and root surface as winit**. A separate reader uses libwayland's synchronized prepare/read operations, a private event queue and a bounded action queue; it wakes egui when input arrives. It never opens a second unrelated Wayland connection or reads the socket directly. Native Wayland remains selected by winit by default; detecting a pressure device no longer switches to XWayland.

Tool events are grouped at protocol frame boundaries. Position, pressure, tip and barrel buttons are injected into egui before UI processing. Surface logical coordinates are divided by egui's UI zoom; compositor display scaling is not applied twice. Vector brush samples pair each queued movement with its pressure instead of applying the last packet to every movement. Raster painting uses the pressure associated with its sampled pointer position.

- Tip: primary button. `BTN_STYLUS`: secondary. `BTN_STYLUS2`: middle.
- Pressure-capable tools normalize the protocol's 0–65535 pressure. Tools without that capability use the existing constant-width behavior.
- Eraser tool type uses the existing temporary eraser behavior.
- Proximity-out, removal, focus loss and queue overflow release injected buttons. Mouse input clears retained pen samples.
- The cursor-shape protocol supplies a tablet cursor where available. Otherwise a small contrasting software cursor follows the pen. Hidden brush cursors remain hidden.
- Queues, tool counts and pending button events are bounded. Overload cancels contact rather than retaining a pressed button.
- Shutdown stops and joins the reader before the root window/display is destroyed. Only protocol objects created by this backend are destroyed; the borrowed winit display and surface remain owned by eframe.

The design was informed by [PhotoCraft PR #21410](https://github.com/storytold/photocraft/pull/21410). The implementation here integrates with LibreToon's existing pressure, brush, raster and eraser paths. Dependency versions already present in Cargo.lock are reused; Windows and macOS native input backends are retained.

## Scope and limitations

The backend follows the root application window, including its egui panels and dialogs. Native operating-system file dialogs and other native windows are outside this root-surface input path. Tablet pad express keys, touch strips/rings, tilt, rotation and a configurable barrel-button mapping are not implemented by this change. Mouse/touchpad handling remains with winit.

**GNOME/Mutter with a real tablet is not yet validated.** Static Linux compilation and simulated input tests cannot establish compositor behavior, driver pressure quality, physical latency or cursor parity on actual hardware. KDE hardware testing is also pending for LibreToon; PhotoCraft's reported results are not evidence of testing this application.

## GNOME hardware acceptance checklist

Record the exact LibreToon build/commit, Fedora/GNOME version, tablet model, driver and packaging method. Use a build containing this change.

1. Launch normally on GNOME/Wayland, with no backend override. Check `echo "$XDG_SESSION_TYPE"`. Confirm the application stays native Wayland. Open Preferences → Tablet Diagnostics: contact should report **Wayland tablet-v2**, and light/heavy contact should change pressure.
2. Draw slow, fast and short strokes with Classic Brush, Advanced Vector Brush (pressure enabled) and Raster Brush. Check increasing/decreasing pressure, clean stroke ends, dots and no full-width spikes. Undo/redo and save/reopen the drawings.
3. Use hover, click, drag, secondary barrel button and middle barrel button in the canvas, timeline and menus. Check Alt/Shift/Ctrl combinations and the eraser end if the device has one.
4. Leave/re-enter the window with the tip or barrel button down; unplug/replug the tablet; change focus while drawing. Contact must end without stuck drawing, panning or buttons. Resume normal mouse drawing and confirm it has constant width and no eraser state.
5. Test 100%, 150% and 200% desktop scaling, LibreToon UI zoom, maximized/resized windows and moving between differently scaled monitors. Cursor, click and stroke must coincide. Check both the system tablet cursor and brush outline.
6. Open native file dialogs and return. Close the application during hover/contact and verify it exits without hanging. Test idle CPU usage and long drawing sessions.
7. If distributing a sandboxed build, repeat in that actual package with native Wayland enabled; testing an unpackaged executable does not validate its sandbox permissions.

Report which items passed, with any failures and tablet diagnostics. Do not mark native GNOME support hardware-verified before completing these checks.

## Diagnostic backend overrides

Native Wayland can be requested explicitly:

```bash
LIBRETOON_LINUX_BACKEND=wayland ./libretoon
```

To compare against the existing XInput path when XWayland and `DISPLAY` are available:

```bash
LIBRETOON_LINUX_BACKEND=x11 ./libretoon
```

Use the actual executable path/name for the installed package. The X11 override cannot create an X server or grant a sandbox X11 access.

## Automated validation

Results are recorded in [the implementation report](WAYLAND_TABLETS_VALIDATION.md). Tests exercise the protocol mapping and egui/brush integration on the host. A cross-target `cargo check` verifies Linux code and tests but does not link or execute a Linux binary.
