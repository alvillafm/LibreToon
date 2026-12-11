# Animation workspace implementation status

Working tree, 11 December 2026. This is an incomplete implementation, not a release announcement.

## Available in this increment

- Absolute drawing/object channels for position X/Y, rotation, scale X/Y, opacity, brightness and tint amount.
- Per-channel Hold, Linear, Smooth and Hermite/Bezier interpolation, numeric tangent slopes, key insertion at the playhead, graph dragging and key removal.
- Property curves window opened from selected object Properties. Legacy timing curves remain independent.
- Storyboard view selected from the timeline header; scene cards, vector previews, notes, scene order, movie scrubbing and access to scene editing.
- Native storage of channel data and scene notes.

## Required before calling the requested feature set complete

- Expand absolute channels to bones, pins, cameras, lights and FX with a shared property registry.
- Visual linked/broken tangent handles, multi-key selection, copy/paste, time scaling and extrapolation/cycles.
- Per-property diamond buttons and expandable channel rows in the main timeline.
- Remap channels when copying objects/frames across documents, duplicating rigs and exporting compatible formats.
- Storyboard shot in/out ranges distinct from scene timing, ripple trimming, panel duration editing and draggable shot bars.
- Global audio tracks, explicit shot/audio linking, synchronized ripple edits and matching export scheduling.
- Media-aware thumbnails, robust cache invalidation for all rig/media changes, more visual QA and performance measurements.

The current storyboard uses existing scene duration and existing scene playback/export. It does not silently retime or trim artwork.
