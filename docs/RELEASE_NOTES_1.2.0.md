# LibreToon 1.2.0 — UI & Workflow Edition

This release refines the interface and everyday animation workflow, keeps LibreToon's visual style, and adds shared/group shape masks and native Wayland tablet input. Changes below are relative to 1.1.0.

## Workspace and navigation

- More adaptable panels, a compact timeline and stable inspector tabs.
- Separate panel layouts for Animation, Storyboard and Rigging, with one action to restore the workspace.
- Larger regular tool buttons, readable section labels and a compact rail on short displays. Color controls stay visible below the tool list.
- Clearer contextual states, keyboard focus outlines, accessible button names and help available from keyboard focus.
- Short success messages dismiss automatically; important file errors and export results remain available, including destination and recovery actions.

## Drawing and inspectors

- Common controls appear first; secondary brush, tablet, typography and object options are collapsible.
- Clear separation between settings for new artwork and edits to selected artwork.
- Mixed style values and transparency are displayed correctly. Opening a picker does not change the artwork.
- Individual rectangle-corner edits preserve other radii; hovering a radius identifies its corner on the canvas.
- Optional selection-deletion preview, clearer trim modes and layer scope, linked-outline diagnostics and source highlighting.
- Clear Object/Merge drawing state, local groups and protection from merge drawing.

## Animation, Storyboard and audio

- Property Curves separates timing from actual values, with graph navigation, units, tangent handles and focused editing shortcuts.
- Storyboard panels, scene groups, ripple trimming, notes and audio use clearer controls and shared navigation.
- Audio solo works alongside mute and editing locks. Playback and export use the same solo/mute policy.
- Storyboard PDF export offers a panel range and a preview rendered by the actual PDF page layout.
- Adjustable storyboard-draft opacity affects the viewport only.

## Rigging, lighting and effects

- Explicit skeleton, rest-anchor, weight-painting, animated-pose and pose-test states.
- Selected bone, parent and pieces are easier to identify; secondary face controls are collapsible.
- Basic light controls stay prominent; shading, patterns, masks and cast shadows are expandable.
- Light receivers and keyframe behavior are explained in context.
- Effects show their processing order and support drag reordering or earlier/later buttons, preserving animated keys and curve channels.
- Viewport-only light/FX/blur switches are clearly distinguished from output settings.

## Shortcuts, resources and appearance

- 71 configurable actions alongside tool shortcuts, with family, unassigned and conflict filters.
- Versioned shortcut-profile import/export, reviewed before application and validated atomically.
- Local grouping, node operations, scene/panel navigation and full-preview restoration are included in command search and preferences.
- New/reset defaults include Ctrl/Cmd+G, Ctrl/Cmd+Shift+G and F5–F7 exposure/keyframe commands. Existing custom assignments are preserved.
- Clearer color controls, library search/type filters and background reference analysis with referenced/unreferenced filters.
- Distinct icons for properties, scenes, clips, trim, PDF, exposure sheet, keyboard, performance, width, Puppet pins and characters.
- Example thumbnails distinguish preparation, queued work and unavailable previews; examples explain what they demonstrate.

## Shared and group shape masks

- Share one shape mask with several chosen artwork layers, independently of their position in the timeline.
- Target an entire timeline group, including nested groups and layers added or moved into it later.
- Combine inherited group masks with existing layer masks. Reveal/Hide, enabled state and animated mask drawings apply to the whole scope.
- See affected-layer counts and inherited mask indicators. Undo, native saving and symbol copying preserve the relationships.
- Removing an orphaned mask that is the last layer now restores a blank editable layer and remains undoable.

## Linux tablet input

- Added native Wayland tablet-v2 input for pen movement, tip contact, pressure, eraser ends and supported barrel buttons.
- Coalesced vector movements retain their associated pressure. Focus loss, leaving the surface, unplugging and queue overflow release injected buttons.
- Native tablet cursor support with a software fallback. X11/XWayland remains selectable with `LIBRETOON_LINUX_BACKEND=x11`.
- **Real-tablet validation on GNOME/Mutter is still pending.** Root-window support is implemented; tablet pad controls, tilt and rotation are outside this change. See the [hardware checklist](WAYLAND_TABLETS.md).

## Reliability and security hardening

- Hardened Windows update-path validation: reserved device aliases and prohibited filename characters are rejected before extraction writes begin. Existing traversal and duplicate-path protections are retained.
- Updated serde_json, url, rustix and retired dependency versions. A minimal rstar dependency backport upgrades heapless while retaining the geometric source code. RustSec reports no registered vulnerabilities or unsound advisories in the final lockfile.
- Four maintenance advisories remain in font/Linux portal dependencies; they are disclosed in the release review and are not suppressed.
- The release name is consistent across the window title, Credits, version information, Windows product metadata and macOS package information: **LibreToon 1.2.0 — UI & Workflow Edition**.
- Existing bounded media decoding, data-only SVG/FLA handling, native archive checks and update integrity checks remain in place.

## Compatibility

- Existing native projects remain readable. The new audio-solo field defaults to off in older files.
- Drawing geometry, fill/stroke separation, width profiles and existing animation models are preserved.
- FLA and SVG retain their documented compatibility limits; unsupported features are not represented as fully supported.
- No updates are published automatically by this change.

## Validation

Final review, test evidence and remaining platform checks: [1.2.0 release review](RELEASE_1.2.0_REVIEW.md). The [UI/UX audit closure](UI_UX_AUDIT_1.1.0_2026-12-13/CLOSURE_1.2.0.md) maps the 60 findings to their implementation batches.
