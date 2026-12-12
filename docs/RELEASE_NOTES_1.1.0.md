# LibreToon 1.1.0 · Storyboard Edition

Changes since v1.0.2. Plan, sketch, record and refine your animation in one project.

## Storyboard workspace

- Open an independent sketch editor from **Tools → Storyboard**.
- Organize multiple sketch panels within each scene, name them and set their frame durations.
- Create blank panels, clone existing panels and reorder panels or scenes by dragging their titles.
- Keep scene identity, names and order synchronized with Manage Scenes.
- Import, record and edit multiple animatic audio tracks, preview with **Play Animatic** and render video/audio with **Export Animatic Video**.
- Added per-panel annotations below the storyboard clips, with project persistence, cloning and undo.
- Fixed PDF export after adding or retiming unsaved storyboard panels; export now uses current workspace layers.
- Added **Export Storyboard PDF** beside **Export Animatic Video**, including every scene, panel, timing and annotation with automatic pagination.
- Unified the Storyboard tool and draft icons with a drawn-character frame symbol.
- Return using **Return to animation**, with a timeline icon.
- Toggle **Show storyboard draft** beside Onion Skin to draw over a translucent sketch reference.
- Save both workspaces in `.ltoon`; finished animation exports exclude storyboard artwork and audio.

## Drawing and object workflow

- Add **Object** and **Merge** drawing modes: preserve overlapping objects or merge/cut unprotected artwork.
- Group artwork locally without creating symbols or filling the asset library.
- Add non-destructive per-object **opacity, brightness and tint**, including animation support.
- Keep scale percentages consistent after editing, reselecting and saving objects.
- Correct closed-stroke joins on rectangles and corner handling with mirrored axes or different drawing directions.
- Add **G** for Object Selection, **Ctrl/Cmd+0** to fit the stage and **Ctrl/Cmd+Shift+P** to show/hide Properties.

## Property Curves

- Edit absolute drawing transform and appearance values.
- Add value overrides for bone, pin, camera, light and FX animation channels, preserving legacy easing for other properties.
- Edit visual Bézier tangents, link their slopes or break them with Alt-drag.
- Select and drag multiple keys, copy/paste keys, scale selected timing and cycle channels.
- Update driven object values directly from Properties.

## Integration and reliability

- Add configurable actions for Storyboard, draft display, Property Curves, animatic playback/export and panel creation/duplication.
- Update contextual Command Helper hints and shortcut descriptions.
- Preserve sketch resources, raster tiles, folders, shared drawing data and separate audio when saving or recovering projects.
- Protect panel timing against ordinary animation keyframe commands and oversized edits.
- Update the app version, title, README and user manual for Storyboard Edition.

FFmpeg is required for encoded video/audio exports. Storyboard and absolute channel metadata are native project features; keep a `.ltoon` master when exchanging artwork through other formats.

## Storyboard timeline refinement

- Replace fixed-size cards with proportional shot clips on a shared frame ruler with audio.
- Trim panel durations by dragging either edge, drag panels between scenes and reorder scene headers.
- Add subtle scene frames with native, customizable colors.
- Add zoom, fit, horizontal scrolling and edge autoscroll, including clip drags across the viewport.
- Create empty audio lanes and move audio clips between lanes while retaining empty lanes for reuse.
- Add a dedicated storyboard-draft icon, visually distinct from Shift & Trace.
- Record voice-over from the default microphone with a timer and input meter; keep takes as editable embedded WAV clips. Extend the final panel when required and undo the insertion and timing together.
- Add configurable audio-track and recording actions and update Command Helper gestures.
