<p align="center"><img src="https://i.imgur.com/RNhNwtU.png" width="250" alt="LibreToon logo"></p>

<p align="center">
  <a href="https://discord.gg/SVFTGRrzB">
    <img src="https://shieldcn.dev/discord/members/SVFTGRrzB.svg?variant=branded" alt="Discord Members">
  </a>
</p>

# LibreToon

### Made by an animator, for animators.

<p align="center">
  <a href="https://github.com/alvillafm/LibreToon/releases">
    <img src="https://img.shields.io/github/downloads/alvillafm/LibreToon/total" alt="Downloads">
  </a>
  <a href="https://github.com/alvillafm/LibreToon/stargazers">
    <img src="https://img.shields.io/github/stars/alvillafm/LibreToon" alt="Stars">
  </a>
</p>

**LibreToon 1.2.0 — UI & Workflow Edition** is a free, open-source 2D animation application built from scratch in **Rust** for **Windows, macOS and Linux**. Draw with vectors or pixels, animate frame by frame, build reusable character rigs, and composite scenes with cameras, lights and effects in one workspace.

<p align="center"><img src="https://i.imgur.com/0qjDPEz.png" width="1050" alt="LibreToon interface"></p>

**Built with AI. Driven by an animator.** LibreToon is an independent project led by an animator and developed with AI assistance.

> LibreToon is our independent reimagining of what an “Animate 2” could have been: a drawing-first animation workflow with its own Rust implementation. Projects use the native `.ltoon` format. FLA import and export exchange supported artwork and animation; compatibility reports identify omissions and approximations. ActionScript is not supported.

[Download LibreToon](https://github.com/alvillafm/LibreToon/releases) · [Read the Wiki](https://alvillafm.github.io/LibreToon/) · [Start the tutorials](manual/learn/index.md) · [1.2.0 UI & Workflow Edition release notes](docs/RELEASE_NOTES_1.2.0.md)

## 1.2.0 — UI & Workflow Edition

UI & Workflow Edition completes the interface audit while keeping LibreToon's visual style: a more adaptable workspace, clearer drawing and rigging inspectors, consistent icons, a searchable shortcut catalogue and focused keyboard behavior. Animation, Storyboard and Rigging keep separate panel layouts. Color controls remain visible below the scrolling tool rail, with larger regular buttons and compact sizing on shorter screens.

Storyboard PDF export now offers a panel range and an actual first-page preview. Draft opacity is adjustable without changing exported animation. Audio tracks support solo alongside mute and editing locks, with the same audible-track policy for playback and export. Library reference analysis runs on demand in the background and enables referenced/unreferenced filters without scanning the project on each search keystroke.

Plan shots, draw an animatic and animate from your sketches in the same project. **Tools → Storyboard** opens an independent sketch workspace; **Return to animation** restores the animation. Storyboard drawings and sound are stored in the native project, separately from the finished animation.

## Features

### Drawing tools and references

- **Classic Brush, Advanced Vector Brush and Raster Brush**, with pressure-sensitive drawing and erasing, including compatible stylus eraser ends.
- **Vector stabilization and smoothing**, document-pixel stroke widths, variable-width profiles, and an editable pressure-response curve.
- **Raster brush textures and custom tips:** hardness, opacity, texture strength, PNG/JPEG tip import, alpha lock, and reusable presets with `.ltbrush` import/export.
- **Parametric ovals** with editable angular sectors and ring thickness for half circles, rings and ring segments; **Alt-drag** quick copying of selected objects.
- **Centered shape drawing** with Alt, proportional centered drawing with Shift+Alt, and touchpad pan/pinch navigation.
- **Editable rectangle primitives** with linked or independent corner radii; fill and outline follow the same shape before and after saving.
- **Object alignment and center distribution**, relative to the selection, stage or last selected object. **Alt-click with Vector Trim** removes bounded fill regions while preserving outlines.
- **Pen, Node, Line and primitive shape tools**, plus text, erasing and Vector Trim.
- **Fill, Shade and Light brushes** for painting and toon shading, plus canvas pan, zoom and rotation.
- **Editable Shape Masks** with reveal/hide modes, independent keyframes and shape/motion tween animation.
- **Shared and group masks:** choose several artwork layers or an entire timeline group, including nested groups and future members. Group masks combine with existing layer masks; links survive timeline reordering.
- **Independent fill and stroke selection**, object selection, lasso/polygon selection, magic wand, connected-contour selection and clipping masks. Partial selection leaves the source intact until an edit is applied.
- **Symmetry, mirror, perspective guides, rulers, grids and snapping** for drawing and placement.
- **RefTool** for floating visual references and color sampling, plus a **poseable 3D mannequin** with joint rotation controls.
- **Tablet Diagnostics** to inspect pressure, input source and stylus state.
- **Native Wayland tablet input on Linux** through tablet-v2: pen movement, tip contact, pressure, eraser ends and supported barrel buttons. X11/XWayland remains selectable with `LIBRETOON_LINUX_BACKEND=x11`. GNOME hardware validation is pending; see the [Wayland tablet test checklist](docs/WAYLAND_TABLETS.md).

- **Object / Merge drawing modes** with a visible viewport selector, protected local groups without library assets, and non-destructive per-object opacity, brightness and tint.
- **Persistent transform percentages**, Object Selection on G, Ctrl/Cmd+0 to fit the stage and Ctrl/Cmd+Shift+P to hide the right panel.
- **Adaptive compact workspace** for smaller windows, single-row inspector tabs and a Timeline Tools menu. Restore panel sizes from **View → Reset workspace layout**.
- **Configurable document shortcuts:** Ctrl/Cmd+N, O, S, Shift+S, Shift+E and W for New, Open, Save, Save As, Export Video and Close. Shortcut conflicts require an explicit replacement; command search supports arrow-key navigation.
- **Persistent export results** with destination paths, copyable errors and Open File / Open Folder actions. General messages remain available from **View → Last message**.

### Bézier and vector editing

- **Corner, Smooth, Symmetric and Automatic anchors**, saved with the artwork. Keep tangent handles aligned, mirror their lengths, or break their linkage for sharp corners.
- **Multi-node selection and editing:** Shift-click, marquee selection, group dragging, alignment, distribution, and numerical position/rotation/scale controls.
- Insert anchors while preserving the curve, delete nodes with optional curve preservation, and show all handles.
- **Connect, Merge and Break / Open** paths, with explicit separation of combined fills and strokes when needed.
- **Simplify, Expand Stroke and Offset Path** with candidate previews, Apply/Cancel and undo. Expansion and offset produce flattened vector boundaries.

### Color, gradients and painting

- A dedicated **Color panel** with Fill/Stroke targeting, color picker, eyedropper, editable project palettes, themed palette presets, linked colors, favourites and a shared recent-color history (including opacity).
- **Linked vector colors** recolor associated artwork when their swatch changes.
- **Independent fill and stroke opacity**, plus linear/radial gradients for both channels, editable stops and on-canvas gradient placement.
- Eyedropper modes for sampling a **color** or copying a **style**, including sampling imported images and references.
- **Paint Bucket gap-closing modes**, optional region/temporary-bridge preview, and confirmation before applying.
- **Multi-Frame Fill:** paint the current drawing and additional keyframes, or process selected keyframes, with background calculation, progress, cancellation and per-frame results.

### Animation and timeline

- **Frame-by-frame animation, Motion Tweens and Shape Tweens**, with editable timing and compatibility diagnostics for shape interpolation.
- **Continuous tween bars and diamond keys:** move entire spans, drag multiple internal drawing keys, and resize held exposures.
- **Onion skinning with configurable ranges**, **Shift & Trace** for temporary drawing alignment, and transforms across selected keyframes.
- An **editable Exposure Sheet** with layers as columns, keyboard navigation, key/blank-key editing, drawing classifications and timing on ones, twos or threes.
- **Visual animation curves**, including independent progress/easing channels for supported drawing, camera, bone and pin transforms.
- **Graphic symbols** with loop, play-once or single-frame playback, editable instance pivots, and cross-project copying of frames and their resources.
- **Animation Manager** for reusable clips, folders, trimming, speed changes, reverse, looping and ping-pong playback.
- Animation tags/ranges, dedicated rig-controller tracks, and grouped undo for continuous property edits.

### Storyboard and animatic

- **Independent sketch panels inside each scene**, with names, editable frame durations, blank-panel creation and cloning. Draw with the regular vector and raster tools.
- **Proportional shot timeline**, preview thumbnails, draggable panel edges, zoom/fit, horizontal scrolling and edge autoscroll. Move panels between scenes and reorder scenes by dragging their headers. Subtle scene outlines have editable colors. Scene names and order stay linked to **Manage Scenes**.
- **Multitrack animatic audio** with empty-track creation, audio import, waveform clips, dragging between tracks, edge trimming and track controls. **Record voice-over** directly from the default microphone, with an input meter and editable takes. Sound stays at its global animatic time when panels move.
- **Export Storyboard PDF** creates an A4 storyboard with every panel, timing and annotations, including continuation pages for long notes. Edit notes directly beneath each panel in the timeline.
- **Play Animatic** previews the timed panels with sound; **Export Animatic Video** uses the existing video export settings and FFmpeg encoding.
- **Show storyboard draft** beside Onion Skin displays a translucent reference for the current animation scene and frame. Panel durations never extend the animation scene; panels outside its current duration simply remain beyond the playhead.
- Normal animation rendering and export exclude storyboard artwork and its soundtrack. Save, recovery and native `.ltoon` files retain both workspaces.

Storyboard workflow refinements:

- A **full panel notes editor** stays usable at any timeline zoom, with notes preserved in Storyboard PDF. Open from **Panel notes** or click a narrow notes cell.
- **Before/after insertion markers** make panel drops explicit. **Ripple trim** changes following panel timing while audio clips keep their positions.
- **Ctrl/Cmd + wheel** zooms the shared timeline around the cursor; Fit animatic includes all panels and audio. Edge scrolling is limited to active drags.
- **Audio** groups import and track creation. Recording shows its start frame, level and new voice track destination, with a finishing state after Stop. A completed take reports whether the last panel was extended.
- Audio track **mute** affects playback and export; **lock** protects clip editing. Clip settings show frames and seconds. Panel notes and Fit animatic are searchable, configurable actions in **Preferences → Shortcuts**.

Inspector and vector editing refinements:

- Brush width, applicable opacity and smoothing are shown before collapsible tablet, gradient and cap options. Nodes and Width tools prioritize their own controls; text spacing and secondary object settings are collapsible.
- Selected fill/stroke pickers show the artwork's alpha; selection sampling keeps the existing opaque defaults for new painting. Explicit color edits and new vector artwork store straight RGBA without applying alpha twice.
- Mixed style/radius values are identified. Editing one rectangle corner preserves the other corners on each selected rectangle; linked corners explicitly copy the last edited corner. Hovering a radius highlights its corner on the canvas.
- **Preview Delete** highlights the selected geometry, including fragments, without changing artwork. Trim explains stroke versus fill removal and their layer scope; existing red hover previews are preserved.
- **Inspect linked outline** reports missing, ambiguous or changed source references and highlights source paths. Existing relinking and Shift+Bucket recalculation remain available.
- Bucket shows its active-layer frame/keyframe scope. Node controls show open/closed path counts and visual tangent explanations.

### Property Curves

- **Timing / Values tabs** distinguish tween progress from real property values, with contextual guidance for objects, rigging, cameras, lights and effects.
- **Graph navigation:** frame ruler and property units, Fit all / Fit selection, cursor-anchored wheel zoom (Shift: time only, Ctrl: values only), and Alt-drag empty space to pan. Empty-space drag selects keys.
- **Focused graph shortcuts:** Ctrl/Cmd+A, C and V, Delete/Backspace and F to fit. Paste collisions require an explicit Replace existing keys option; rejected moves and retiming display a reason.
- **Absolute value channels** for selected artwork: X/Y position, rotation, scale, opacity, brightness and tint amount. Open from Properties or **Tools → Property Curves**.
- **Bone, Puppet pin, camera, light and FX channels** in the animation graph, alongside existing shared and independent timing curves. Enable an absolute override only for properties you want to edit numerically.
- **Visual Bézier tangent handles**, linked tangents or Alt-drag to break them, plus Hold, Linear and Smooth interpolation.
- **Shift-select and drag multiple keys**, copy keys, paste at the playhead, scale selected key timing and cycle a channel. Invalid key collisions are rejected.
- Object property fields update the active value channel when editing an object driven by Property Curves.
- Storyboard, draft overlay, Property Curves, animatic playback/export and panel creation/duplication are searchable actions with configurable bindings in **Preferences → Shortcuts**. Existing custom bindings are preserved.

### Character rigging

- **Bones and Puppet pins**, on-stage posing, editable rest anchors, rigid or weighted binding, weight visualization, IK constraints and reusable rig poses.
- **Character Symbols**, with or without bones, organize artwork across eight turnaround views. Define view-specific drawings and skeleton setups, and interpolate compatible artwork between drawn views.
- **Rigged Eye layers** with Open, Half closed and Closed states, vertical shape interpolation for eyelids, and horizontal interpolation across character views.
- **Pupil controls** with per-view travel areas, eyelid clipping, and linked or independent gaze controls.
- **Brow controls** with three editable deformation points per eyebrow.
- **Hand layers** with pose states, turnarounds and wrist alignment, plus generic **Slider, Switch and On/Off rigs**. Slider rigs can also be driven by bone angles.
- Floating **Character Rig Controllers**, organized into face, hand and other controls.
- A contextual **rig checklist and Build and test guide**, attachment controls, next-empty-view navigation, and pose testing without generating keys.
- Batch attachment, mirroring across poses/views and renaming; rig copying, preset import/export, and binding diagnostics.

### Dialogue and Lip Sync

- **Manual and automatic Lip Sync** using custom mouth poses, with mouth keys editable on the timeline.
- **Character mouth layers** reuse phoneme keys across turnaround views while keeping view-specific mouth drawings.
- A **Dialogue Lip Sync editor** with waveform, scrubbing, phrase preview, previous/next-key navigation and phrase-range generation.
- Protect manual corrections from regeneration, preserve keys outside the phrase, and open a pose's source drawing directly for editing.

### Scenes, cameras and media

- **Multiple scenes and cameras**, camera motion and focus animation, layer depth, parallax and depth of field.
- Layer folders and composition groups, drawing-order controls, and **Normal, Switch and Solo object folders**.
- **Layer Objects** for inspecting artwork and symbols, range/multiple selection, clipboard actions and ordering.
- A **Media Library** for embedded assets, search by name and resource type (including closed folders), usage inspection and replacement of compatible media.
- Dedicated **audio and video tracks** with placement and trimming, image clipboard paste, and numbered image-sequence import.

### Lighting and post-processing

- **Point, Directional, Ambient, Rim, Rim Shadow and Spot lights**, with receiving-layer controls, surface relief and painted light masks.
- **Projected shadows**, caster/receiver selection, light-following direction and occluder height.
- Spotlight shaping and **gobos**, including blinds, windows, leaves and silhouettes from library symbols.
- **Adjustment layers** with editable timeline spans, keyframes, effect ordering, and targets for artwork below, a layer or a folder.
- **16 post-processing effects:** Hue/Saturation, Color Levels, Bézier Color Curves, Bloom/Glow, Vignette, Color Integration, Gaussian Blur, Lens Blur, Sharpen, Exposure/Contrast, Posterize, Outline, Inner Shadow, Directional Blur, Grain/Paper Texture and RGB Separation.
- Reusable **FX stack and lighting presets**, including `.ltfx` and `.ltlights` import/export.

### Rigging, lighting and effect inspectors

Rig inspectors distinguish skeleton building, rest anchors, weight painting, animated poses and pose tests, including whether changes create keys. Selected bones, parents and pieces remain visible; secondary face controls can be folded away. Light inspectors keep color, intensity, position and range prominent, with shading, patterns, masks and cast shadows in expandable groups. Receiver names and light-key state explain where edits apply.

Effect stacks show their processing order and support both drag reordering and earlier/later buttons, preserving animated effect keys and curve channels. Global viewport switches for lights, effects and camera blur do not change export; a compact indicator restores full preview. The eye on an individual effect enables it for preview and export. The export dialog makes this distinction explicit.

### Viewport and performance

- **WGPU-accelerated lighting and compositing** on compatible hardware, with direct presentation of GPU-resident viewport frames and a compatible fallback rendering path.
- Background geometry preparation, reusable drawing/surface caches and selective preview invalidation to reduce repeated work.
- **Full, 1/2, 1/4 and 1/8 viewport quality**, plus **Auto · Progressive** refinement while paused. Viewport quality does not reduce final export quality.
- **Prepare preview** for scenes, selected ranges or animation tags, with progress reporting and cached playback.
- Configurable **RAM preview cache, GPU image-cache and undo-history budgets** in Preferences. These control their respective caches/estimates rather than total process memory.

Performance varies with scene complexity, hardware and drivers. See the [measurements and reproducible benchmarks](PERFORMANCE.md).

### Project saving and storage

- Compact native **`.ltoon` projects**, shared embedded resources and streamed storage for large projects, without the former aggregate 256 MiB project ceiling.
- Configurable autosave/recovery and incremental versions, optional version retention, and visible **Saving / Saved / Changes / Attention** status with project and recovery paths.
- Background recovery writing, save-conflict detection, atomic publication and coordination between LibreToon instances saving to the same path.
- **Project storage report** with resource sizes, references, unused media and exact duplicates, plus background, undoable cleanup.
- Compatibility with earlier native project formats. Large ZIP64 projects require a reader that supports the newer container.

### Import and export

| Format or asset | Support |
| --- | --- |
| **LibreToon `.ltoon`** | Native editable projects, reusable rigs and practice projects. |
| **Adobe Animate `.fla` / XFL** | Import/export of supported artwork and animation, including supported fill/stroke gradients, with compatibility reporting. |
| **SVG** | Import editable vector paths, shapes, transforms, common gradients and local clones; export vector artwork. |
| **Images and image sequences** | Import stills or numerically ordered sequences with configurable placement, exposure and optional project FPS. |
| **Audio and video** | Import media for dedicated timeline tracks. |
| **PNG sequences and sprite sheets** | Export rendered frames, including PNG-sequence handoff to Toon Boom Studio; configure the sprite-sheet layout. |
| **Animated GIF** | Export with optional transparent background and alpha threshold. |
| **MP4, MKV, AVI and MOV** | Video export, with optional ProRes 4444/4444 XQ transparency for MOV. |

Video and GIF encoding use an external **FFmpeg** installation; the app offers setup for supported platforms. GIF has binary transparency; MOV ProRes 4444 and PNG can preserve partial alpha. Opaque background layers remain visible in transparent exports.

FLA and SVG support covers a subset of their formats. Read the import reports: ActionScript is unsupported, and SVG filters, CSS classes, text, linked images, masks and clipping are not fully reproduced. See the [import/export guide](manual/files.md) for details.

Batch-export scenes or animation tags and save reusable export presets.

### Workspace and platforms

- **Windows, macOS and Linux**, including Intel/Apple Silicon macOS packages and x64/ARM64 Linux AppImage and DEB packages.
- **Command search — Ctrl/Cmd+K**, searchable Preferences, configurable keyboard shortcuts and a contextual **Command Helper**.
- **Shortcut catalogue:** 71 configurable actions alongside tool bindings, searchable by command, chord or family, with unassigned/conflict filters. Groups, node modes/path operations, scene/panel navigation and full-preview restoration are included. Current bindings appear in command menus and relevant helper hints.
- **Shortcut profiles:** import/export versioned JSON containing only key bindings. Imports are reviewed and validated before application; conflicting or invalid profiles leave existing bindings unchanged. Reset explicitly affects shortcuts only. New/reset profiles include Ctrl/Cmd+G / Shift+Ctrl/Cmd+G for local groups and F5–F7 exposure/keyframe commands; existing custom assignments are preserved.
- Light/dark themes, multilingual interface options, resizable panels and floating character controls.
- Home project rows with horizontal scrolling, recent/in-progress projects, and editable examples for animation, rigging, lighting and depth/focus.
- **In-app update checking** and supported installation-update workflows.

[UI audit closure and verification](docs/UI_UX_AUDIT_1.1.0_2026-12-13/CLOSURE_1.2.0.md)

## Learn LibreToon

Browse the [illustrated Wiki](https://alvillafm.github.io/LibreToon/) or the [manual chapters](manual/index.md). The [five progressive tutorials](manual/learn/index.md) include captures, diagrams, animated examples and downloadable projects:

1. [Draw an owl](manual/learn/01-owl.md).
2. [Animate a blink](manual/learn/02-blink.md).
3. [Build a forest with depth and camera movement](manual/learn/03-forest.md).
4. [Light and composite a scene](manual/learn/04-lighting.md).
5. [Build a simple character rig](manual/learn/05-rig.md).

For changes since 0.9.0, read the [1.0.0 release notes](docs/RELEASE_NOTES_1.0.0.md). Developers can also consult the [capability and compatibility matrix](docs/CAPABILITIES.md) and [audit implementation status](docs/AUDIT_IMPLEMENTATION.md).

## Contributions & Feedback

Bug reports, suggestions and contributions are welcome. Open an [issue](https://github.com/alvillafm/LibreToon/issues), submit a pull request, or join the [Discord community](https://discord.gg/SVFTGRrzB).

LibreToon's own code is **MIT-licensed**. See the [license](LICENSE), [third-party notices](assets/THIRD_PARTY_NOTICES.md) and [asset provenance](assets/ASSET_PROVENANCE.md).
