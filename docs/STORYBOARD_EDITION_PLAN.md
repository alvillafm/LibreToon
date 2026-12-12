# Storyboard Edition 1.1.0 — implementation and verification

Implemented in the working tree on 11 December 2026. Release executable: `target/release/libretoon.exe`.

## Storyboard

Tools opens an isolated sketch workspace with scene headings and panel cards. Panels have independent drawings, names, durations, blank creation and cloning. Scene and panel title dragging reorders them; panels reorder within their scene. Manage Scenes and Storyboard share scene identity, names and order. The regular drawing tools edit the panel exposure.

Storyboard sound uses separate global tracks and shared embedded assets. Clips can move and trim along the soundtrack. Panel reordering leaves globally timed sound fixed. Play Animatic previews the sketch timeline; Export Animatic exports its drawings and sound using the existing export worker and FFmpeg. Return to animation restores the original animation context. A draft toggle beside Onion Skin draws a translucent scene-local reference without changing animation duration or final exports.

Native save/recovery assembles both contexts. Sketch folders, vector data, raster tiles and audio references are retained. Duplication remaps drawing identifiers while retaining shared geometry until edited. Ordinary animation key commands cannot alter panel timing accidentally. Thumbnail drawing is limited to visible cards and uses the bounded render cache.

## Property Curves

Absolute object transform/appearance channels and value overrides for bone, Puppet pin, camera, light and FX animation use a shared graph editor. It supports visual linked/broken Bézier tangents, Hold/Linear/Smooth interpolation, multi-key dragging, copy/paste, time scaling and cycling. Object property fields update driven values for a single selected object. Camera value channels use one clock across multiple camera pose segments. Legacy easing remains active for properties without overrides.

FX channels include numeric values, colors and level controls; Color Curves node topology remains in its existing effect editor. Curve metadata survives native saving and supported copy/remap operations. Interchange formats are not a replacement for the native project master.

## UI and documentation

Storyboard, draft display, Property Curves, animatic playback/export and panel creation/duplication are searchable, configurable actions. Context gestures are listed in Preferences and Command Helper. App manifest, lockfile, About text and title identify 1.1.0 / Storyboard Edition. README, release notes and two new manual chapters describe the available workflows; the Wiki navigation includes both chapters.

## Verification

- `cargo test --locked`: 592 passed, 0 failed, 67 opt-in tests ignored.
- Opt-in Storyboard integration/visual group: 4 passed, including real MP4 export followed by decoding to verify frame count, panel transitions and nonzero audio.
- Headless UI captures inspected for Storyboard cards, soundtrack and Property Curves; card layout corrected after inspection.
- Native project round-trip, sketch/animation isolation, panel durations and clone independence, Undo, Manage Scenes synchronization, global audio separation, key collision rejection, rig channel endpoints/cycles and camera value clocks are covered by regression tests.
- Clippy warning-budget gate: no new warnings; existing baseline remains unchanged.
- `cargo fmt --all -- --check` and `git diff --check`: passed.
- `cargo build --release --locked`: passed.
- README/manual relative links and manifest/lockfile version consistency: passed.

Evidence is in `target/qa/storyboard-edition-*.log`, `target/qa/storyboard-edition.png`, `target/qa/property-curves.png` and `target/qa/storyboard-animatic-test.mp4`. The MkDocs package was not installed in the local Python runtime, so the complete website was not rebuilt locally; changed Markdown links were checked directly.

## 12 December refinement

The card strip is now a proportional shot timeline sharing a ruler and scroll position with multitrack audio. Panel edges ripple duration changes; panel bodies move within or between scenes. Scene frames have native custom colors. Zoom, fit, scrollbars and drag autoscroll support long animatics. Empty audio tracks remain available after moving clips. Track render clipping is isolated per row.

Voice-over capture uses CPAL on a worker, with input metering, bounded mono PCM and embedded WAV takes. Saving, returning, Home and window close finalize a running take. A take that outlasts the animatic extends its final panel; the insertion and timing undo together. macOS packaging declares microphone usage. Hardware capture is not exercised by automated tests; conversion, native persistence and take insertion use synthetic PCM fixtures.

Refinement regression results: 600 Rust tests passed (67 opt-in tests ignored in the general run); the Storyboard opt-in group passed 8 tests, including headless captures and encoded video/audio checks. Thirteen packaging tests passed, including the macOS microphone-usage declaration. The Clippy budget reports no new warnings. Evidence: `target/qa/storyboard-timeline-tests-complete.log`, `storyboard-timeline-integration.log`, `storyboard-native-packaging.log` and `storyboard-timeline-clippy-complete.jsonl`.
