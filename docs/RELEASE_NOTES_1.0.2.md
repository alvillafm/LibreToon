# LibreToon v1.0.2

This update focuses on vector drawing, precise positioning and everyday workflow improvements.

## Alignment and drawing order

- Added **Align** controls in Properties: align left, centre, right, top, middle or bottom, and distribute centres horizontally or vertically.
- Choose the **selection**, **stage** or **last selected object** as the alignment reference.
- **Ctrl/Cmd + [ / ]** moves selected objects backward or forward within their layer. Add **Shift** to send them to the back or bring them to the front.
- Ordering shortcuts are configurable in Preferences. Existing custom assignments are preserved, and clearing a shortcut keeps it disabled after restarting.

## Precise keyboard positioning

- Use the **arrow keys** with selection tools or Free Transform to move selected artwork by **1 document pixel**.
- Hold **Shift** to move **10 pixels** at a time. The step remains consistent at any zoom level.
- Holding an arrow key produces one undo gesture.
- Focused text fields and other keyboard controls keep their own arrow behaviour. Shift & Trace and pose-preview modes are protected from unintended artwork edits.

## Shapes and corner controls

- Hold **Alt** while dragging to create rectangles, ellipses, polygons/stars and lines **from their centre**.
- **Shift + Alt** also maintains proportions, or constrains line angles.
- **Ctrl/Cmd** temporarily bypasses snapping during shape creation. Alt-drag duplication with selection tools is unchanged.
- Rectangle corner radii now use a compact **2×2 layout** matching the actual corners, with corner icons, linked or independent values, and reset.

## Partial selection and Vector Trim

- Area selection now works on **linked fill/stroke shapes and parametric rectangles and ovals**.
- Use Selection, Lasso or Polygon Selection to mark an area, then delete, move or edit the selected fragment. **Ctrl/Cmd + drag** starts a selection box inside existing artwork.
- Selecting alone preserves the original primitive. Editing commits ordinary path fragments; Undo restores the original shape and its parameters. Unaffected artwork, gradients and original stroke sections are retained, without adding outlines along newly cut fill edges.
- **Alt-click with Vector Trim** removes a bounded fill region on the active layer while preserving outlines.
- Enable **Remove fill regions** in Vector Trim Properties to keep that mode active. Regular stroke trimming remains available.

## Add outlines to existing shapes

- Added an **Add stroke** button near the top of Properties for selected fill-only vector shapes.
- The new outline uses the current stroke colour, width and profile while preserving the fill, its gradient and primitive parameters.
- Mixed selections keep their existing outlines unchanged. Added solid stroke colours are registered in Linked Colors.
- Fixed linked fills losing an added outline when their source boundary changes; stroke colour, width and width profile are retained.

## Touchpad navigation

- Two-finger touchpad scrolling pans the viewport; pinch gestures and **Ctrl+scroll** zoom around the pointer.
- Automatic mode retains mouse-wheel zoom. Navigation also works with the Camera tool without modifying scene camera animation.
- Added **Automatic, Pan and Zoom** scroll modes under **Program Preferences → Interface → Canvas scrolling**, including an override for drivers that report touchpad gestures as mouse-wheel events.
- **Space + drag** and middle-button panning remain available.

## Command Helper and shortcut reference

- Replaced the Command Helper window with a **small text overlay in the lower-right corner of the viewport**.
- The overlay does not resize the canvas or intercept drawing input. Text switches between light and dark across the stage edge, with a contrasting edge for readability over artwork.
- Expanded and corrected tool hints, including rigging modes, shape modifiers and keyboard positioning.
- Preferences now includes a **searchable context-command reference** alongside reassignable shortcuts. Search accepts combinations such as `Ctrl+D` or `Ctrl + D`.
- Updated the manual and in-app help for the new workflows.

## Credits

- Added **Wond3rBoy** to the tester credits. Thank you for the detailed testing and workflow feedback!

## Verification

- **569 automated Rust tests passed**, with no new Clippy warnings.
- Additional headless visual checks cover the revised corner controls and Add stroke interface.
