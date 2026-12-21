# Shared and group shape masks

16 December 2026 · development changes on 1.2.0. No version bump or publication.

The existing mask ID relationship now has visible target controls. **Chosen layers** exposes independent checkboxes, and **Group** links the source to a folder, with dynamic descendant membership. Reordering source or artwork does not change the link. Affected-layer counts, inherited timeline indicators and Back to artwork use the same routing.

Group membership is indexed once per document evaluation with bounded ancestor walks. Documents without group masks retain a direct-link fast path. Expanded mask artwork is cached per source during evaluation; target geometry remains shared and is clipped only in evaluated output. Nested group masks compose with explicit masks, including Hide inside. Legacy clipping behavior is retained. The common resolver feeds scene rendering and export.

The optional native `mask_folder` field defaults to None for existing projects. Group masks exclude special light/FX/animation tracks, and remain hard geometric masks. Direct assignments to layers already using another explicit mask are protected. Switching a group mask to explicit targets is blocked when that would discard a combined direct mask. Removing or ungrouping a target folder removes its membership; the source can be retargeted.

## Validation

- Full suite: **675 passed, 0 failed, 79 ignored**, 19.30 seconds in the final run. [Log](evidence/TESTS.txt). Ignored manual checks are not counted as passes.
- Clippy all targets: **no new warnings**, 311 existing warnings within the repository budget. [Log](evidence/CLIPPY.txt).
- Explicit capture test: **passed**, both images reviewed. [Log](evidence/CAPTURES.txt).
- Formatting and `git diff --check`: passed.
- Windows release build: **passed**, `cargo build --release --locked`, 2 minutes 42 seconds. Launcher executable updated at `target/release/libretoon.exe`; version remains 1.2.0. [Log](evidence/RELEASE.txt).

New regressions cover shared targets and deletion/undo, source reordering, dynamic nested groups and new/moved members, native roundtrip, animated/inverted nested masks, disabled masks, group-to-explicit conversion and locked layers, transformed groups, raster texture bases and the baked export path. Copied symbols remap their mask's folder reference alongside the folder itself, without changing the source symbol.

The explicit visual test passed and both captures were inspected: [Chosen layers](evidence/chosen-layers.png) and [Group scope](evidence/group-mask.png). The controls appear in the existing Shape mask inspector section; long inspectors retain their normal scrolling. The chosen-layer capture also shows artwork above the source row being masked, proving that adjacency is not required.

See [usage instructions](../../manual/drawing.md#shape-masks).
