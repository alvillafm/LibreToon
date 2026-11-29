# LibreToon 1.0.2

Changes since 1.0.1.

## Drawing and selection

- Hold Alt to draw rectangle, ellipse, polygon/star and line shapes from their centre; Shift+Alt keeps proportions or constrains line angles.
- Ctrl/Cmd temporarily bypasses snapping during shape creation. Alt-drag duplication with selection tools is unchanged.
- Rectangle corner controls use a compact 2×2 arrangement matching the shape's corners, with linked or independent radii and reset.
- Partial area selection now works on linked fill/stroke shapes and parametric rectangles/ovals. Selecting alone preserves their parameters; editing commits ordinary path fragments. Delete, movement and undo retain the unaffected artwork, gradients and original stroke sections.

## Navigation and interface

- Two-finger touchpad scrolling pans the viewport; pinch gestures and Ctrl+scroll zoom at the pointer. Mouse wheels retain zoom behaviour.
- Navigation does not modify scene camera animation.
- Interface preferences offer Automatic, Pan and Zoom scroll modes for devices whose drivers do not identify the input source.
- Command Helper is now a small paint-only overlay in the viewport's lower-right corner. It does not resize the canvas or capture drawing input. Light/dark text follows the stage edge, with an opposite-color edge for legibility over artwork.
- Preferences lists searchable fixed context gestures alongside reassignable shortcuts, including current shape and navigation commands.
- Added Wond3rBoy to the tester credits.

## Keyboard positioning and existing shapes

- Arrow keys nudge selections by one document pixel; Shift+arrows moves ten. Key repeats are grouped into one undo gesture, independent of zoom.
- Ctrl/Cmd+[ and Ctrl/Cmd+] move objects backward/forward within their layer; adding Shift sends them to the back/front. Defaults migrate without overwriting custom bindings or re-enabling subsequently cleared shortcuts.
- Properties now offers Add stroke for existing fill-only shapes, preserving fills, gradients and primitive parameters. Mixed selections keep existing outlines unchanged.
- Linked fills retain an added outline, including its width profile, when their source boundary changes.
