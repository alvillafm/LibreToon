# Drawing and Color

- **Vector layers (V)** store paths and editable nodes. Choose **Pen** or **Node** to edit a selected path. Alt-click an anchor to convert it to a corner. Alt-drag a handle to adjust it independently.
- **Raster layers (R)** store pixels. Choose a raster brush preset and adjust hardness and opacity in **Properties**.
- Open **Color** and choose **Fill** or **Stroke** before picking a swatch. Edit a linked swatch to recolor its associated vector artwork. Use the eyedropper to sample a reference image loaded with **Tools → RefTool**.
- For several similar drawings, use the **Paint Bucket** and choose a multi-frame mode in **Properties**. Click inside the region to fill. Check the results on each drawing before proceeding.

## Brush stabilization

Vector drawing tools offer **Stabilizer distance** in Properties. Zero keeps the original input. Increasing it makes the brush tip follow behind the pointer; a contrasting guide shows that delay. Distances use document pixels, so zoom does not change the stored brush width or stabilization distance. Releasing the pointer finishes at its final position. Smoothing and pressure response remain separate controls.

## Editing Bézier paths

Select a vector path, then choose **Node** or **Pen**. The floating toolbar and **Properties** offer four anchor types:

| Type | Handle behavior |
| --- | --- |
| Corner | Handles move independently; useful for sharp corners. |
| Smooth | Handles stay aligned, with independent lengths. |
| Symmetric | Handles stay aligned with equal lengths. |
| Automatic | Tangents follow neighboring anchors automatically. |

**Shift-click** anchors to add or remove them from the selection. Drag a selection box to select several anchors, then drag any selected anchor to move the group. **Ctrl/Cmd+A** selects all anchors on the selected paths. Enable **All handles** to display every handle.

**Alt-drag** a handle to break its linkage. Double-click a segment to insert an anchor while preserving the exact curve. **Delete** removes the selected anchors; **Preserve curve** attempts to retain the silhouette when bridging the remaining anchors. Press **Escape** during a drag to cancel it.

In Properties, **Connect** joins two compatible open stroke endpoints. **Merge** joins them at a shared position. **Break / Open** splits an open path at an interior anchor or opens a closed contour. Splitting a filled open path preserves its original fill as a separate element. **Separate fill / stroke** explicitly separates a combined shape when needed; ordinary node edits keep combined fills and strokes together.

Expand **Align and distribute** or **Transform selected nodes** to align or distribute anchors and apply a numerical translation, rotation or scale. **Simplify** opens a preview with a pixel tolerance and an option to preserve corners. Review the cyan candidate contour, then choose **Apply** or **Cancel**. Higher tolerances can change the silhouette, so inspect important corners before applying.

Anchor types are saved in `.ltoon` projects. Older projects infer their initial handle behavior from the stored geometry.

## Gradient outlines

Select a vector path and open **Properties → Gradient**. Choose **Stroke**, enable **Gradient**, and edit its color stops, opacity, linear/radial type and rotation. Choose **Fill** to edit the fill gradient independently. The same options apply to new paths when a vector drawing tool is active.

With Selection or Transform active, choose the desired Fill/Stroke channel and drag the gradient endpoints on the canvas to reposition it. Applying a solid stroke color replaces the stroke gradient. Native projects preserve both gradients; image/video exports render them, and SVG export converts gradient strokes into filled outline geometry.

## Preview bucket regions

In Paint Bucket properties, enable **Preview region and gap bridges**, then click the region. The background worker prepares a candidate without changing the document. Cyan shows the candidate boundary; orange shows temporary endpoint bridges where applicable. Choose **Apply** to commit or **Cancel** to leave the drawing unchanged. For multiple frames, select a result row to inspect that frame. Gap bridges never alter the original outlines. Closed stroke silhouettes can form barriers without endpoint bridges.

## Editable rectangle corners

Choose **Rectangle** and open **Rectangle corners** in Properties. **Link corners** keeps all four radius fields synchronized; disable it to edit each corner independently. The 2×2 field layout matches the rectangle itself. The reset icon returns the corners to square.

After drawing, switch to **Selection**, select the rectangle and edit the same controls at the top of Properties. Fill and stroke share the generated boundary, so both follow the change. These settings survive saving/reopening and affine movement, rotation and scaling. Old square rectangle primitives can also be rounded. Arbitrary paths and older rounded paths are not automatically inferred as primitives.

Direct node edits that change the primitive's boundary make it an ordinary editable path: the corner controls stop applying so they cannot overwrite your node edits. Radius edits are grouped into one undo gesture. Adjacent radii are limited proportionally to avoid overlapping arcs.

## Fills that follow several strokes

Enable **Paint Bucket → Link fill to outline**, then click inside the region. A single closed path keeps its fill directly on the path. Regions bounded by several separate strokes retain references to those strokes in the native project. Existing bucket fills in multiple-stroke regions can be linked by clicking them with this option enabled.

After completing a node, handle or outline edit, the linked region is rebuilt automatically. Color, linked swatch, gradient and drawing order are preserved. The boundary change and rebuilt fill share one undo step; held exposures use the updated drawing too. Recalculation happens after edits, never during playback or viewport rendering.

If the boundary is opened, deleted, ambiguous, or splits into several separate regions, the last valid fill is kept and a status message explains that its outline needs restoring. Close the boundary again to update it. Links reference strokes in the same drawing/layer; they are not a cross-layer live-paint system. Old fills are not automatically linked until you enable the option and paint them again.

## Rejoin a separated fill and outline

Selecting or dragging artwork does not create a link. If a closed outline and its fill have already become separate, select **both** in the same layer, then choose **Properties → Link fill and outline**. The outline is the reference: the fill snaps to its boundary, keeping the fill color/gradient and the outline's stroke style. They become one editable shape and move together. Undo restores the two original objects.

New rectangle primitives keep their fill and stroke together when selected. **Separate fill / stroke** remains available in the node tools for deliberate independent editing. Bucket linking also replaces an existing bucket fill inside a closed outline, without requiring it to match that outline's nodes exactly.

## Shape masks

Select the artwork layer, then click **Shape mask** beside Clipping Mask in the timeline's layer toolbar. Its icon is a circle inside a square with corner points. Choose **Rectangle mask** or **Ellipse mask**. LibreToon adds a linked **Shape mask · [layer name]** row above the artwork and selects it for transformation.

In Properties, **Reveal inside** keeps artwork inside the mask; **Hide inside** cuts a hole through it. **Enable mask** bypasses the modifier without deleting its shapes. **Edit mask** and **Back to artwork** switch between the two linked rows. The green mask boundary is an editing guide and is not exported. Masks are geometric and have hard boundaries; opacity/feathered mattes are not part of this tool.

Resize/move the initial mask with Transform, use **Edit mask nodes** for its Bézier handles, or **Draw new mask** to replace the current drawing with a custom Pen path. **Add rectangle**, **Add ellipse** and **Add path** add shapes to the same mask; their occupied areas combine. Close a custom Pen path to make a filled masking region.

The mask has ordinary drawing exposures and keyframes. Add a key on its row, move or reshape the mask there, and use Motion Tween or Shape Tween between compatible keys. You can move keys, resize exposures and reorder the row through the normal timeline workflow. These changes preserve the original artwork. **Remove mask** releases its targets; undo restores the relationship. Native projects retain the shapes, keys, mode and enabled state. Export uses the same geometric clipping as the scene.

The **Shape mask** properties also choose its targets:

- **Chosen layers:** check each artwork layer to share this mask with several layers. They need not be adjacent or immediately below the source. Uncheck a layer to release it. Each layer has one directly assigned shape mask; an existing different assignment is identified and cannot be overwritten accidentally.
- **Group · [name]:** affect every artwork layer in that timeline folder and its subfolders. Layers added or moved into it inherit the mask; moving them out removes that inherited effect. The source mask row is not clipped by itself. Lights, adjustment layers and other special tracks are excluded.

The **Affected layers** count and mask indicators in the timeline show the current scope. Group masks combine with direct masks and masks inherited from other parent groups. Reveal/Hide, disabling and animated mask drawings apply to the whole scope. To retain those combinations, switching to Chosen layers is disabled when it would discard another layer's mask. Otherwise switching back keeps the current group members as explicit targets.

The source row keeps its own folder transform and timeline. Put it in the target group if it should follow that group's transform, or keep it outside for an independent masking window. Deleting/ungrouping the target folder removes that group membership; the source remains editable and its scope can be reassigned. Native projects save the group link; FLA/XFL uses the existing baked geometric projection rather than promising editable group-mask parity.

## Oval primitives, half circles and rings

Choose **Ellipse** and open **Oval primitive** in Properties. **Start angle** and **End angle** define a clockwise sector; angles crossing 360° wrap around. Equal start/end angles mean a full oval. **Inner radius** is a percentage of the outer oval: zero gives a solid sector, a positive value gives a ring or ring segment. Presets create a full oval, half circle or ring.

After creating an oval, select it with Selection/Transform to edit the same parameters. Fill and stroke follow the boundary together. Parameters survive native saving/reopening and affine movement/rotation/scaling. Unmodified classic four-node ellipses are also recognized. Direct node edits that change the parametric boundary turn it into an ordinary path; the controls stop applying rather than overwriting your artwork. Parameter changes during one inspector gesture share one undo step.

## Alt-drag quick copy

With **Selection**, **Object Selection** or **Transform**, hold **Alt** before dragging an object's body to duplicate it and move the copy. Multiple selected objects can be copied together. The originals stay in place; the copies remain selected. **Shift** still constrains movement to one axis. A click without movement creates no copy. **Esc** cancels the copying gesture, and one Undo removes the completed copy/move. The clipboard is unchanged.

This shortcut applies to object movement. Alt keeps its existing tangent, transform-handle and rigging meanings in the relevant tools. Symbol copies are new instances of the same source symbol; copied rig bindings get new instance identities. Partial selections copy the selected fragments without cutting the original paths.

## Align objects

Select whole objects with Selection/Object Selection or Transform, then use **Properties → Align**. Six icon buttons align left edges, horizontal centers, right edges, top edges, vertical centers or bottom edges. To match the top-left corners of two objects, select both and click **Align left**, then **Align top**.

**Align to** chooses the combined selection bounds, the document stage, or the last selected object. The last object remains stationary in that reference mode. Stage alignment also works with one selected object. Two additional buttons distribute the horizontal or vertical centers of three or more objects. Alignment uses geometric bounds; stroke thickness is not added to them. Locked/hidden objects are not moved. Each alignment/distribution click takes one undo step and preserves editable artwork, symbols and primitive parameters.

## Remove fill regions with Vector Trim

With **Vector Trim**, hold **Alt** and click inside a closed region to remove its fill. Alternatively, enable **Remove fill regions** in its Properties. The hovered region is previewed in red. Normal clicks keep the existing stroke-segment trimming behavior.

For a cup handle, draw the outer and inner closed shapes on the same layer, activate that layer, then Alt-click inside the smaller shape. The region is removed from overlapping vector fills on that layer, including the fill underneath the smaller shape, leaving a genuinely transparent hole. The original outlines and Bézier handles remain intact. Other layers, locked artwork, images and symbol instances are not cut by this mode.

A fill-region cut produces ordinary vector fill paths, independently editable from the preserved outlines. Gradient placement and linked colors are retained. Unbounded exterior regions are rejected; no gap-closing is applied. One Undo restores all fills affected by the click. Native saving and image/video export preserve the resulting hole.

## Drawing shapes from their centre

With Rectangle, Ellipse, Polygon/Star or Line, hold **Alt** while dragging to keep the starting point at the centre. **Shift+Alt** also constrains proportions (or snaps a line to 45°). The modifiers can be changed during the drag. **Ctrl/Cmd** temporarily bypasses snapping while creating shapes. Alt-drag with Selection or Transform still duplicates objects.

Rectangle corner radii are arranged in a **2×2 grid** matching their physical corners. Hover the corner icons or fields for their names. Enable **Link corners** to change all four together, or disable it to edit them independently. This works before and after creating a rectangle.

## Cutting an arbitrary area

Use **Selection**, **Lasso** or **Polygon Selection** to select only part of vector artwork, then press **Delete**. With Selection, begin the box outside artwork, or hold **Ctrl/Cmd** to start a box inside an object. Object Selection deliberately selects whole objects and connected shapes.

An area selection can include linked fills/outlines and rectangle or oval primitives. Selecting alone preserves the source. Deleting, moving or recolouring the selected fragment commits the cut and turns the affected pieces into ordinary editable paths; their original gradients and stroke sections are retained. Newly cut fill edges do not receive an extra outline. Undo restores the original primitive and its parameters. Symbol instances and text remain whole objects; enter a symbol to edit its artwork.

## Fine positioning and ordering

With a selection tool or Free Transform active, press an **arrow key** to move the selection by one document pixel, or **Shift+arrow** for ten pixels. Zoom does not change the step. Holding an arrow produces one undo gesture; focused text fields and other keyboard controls keep their own arrow behaviour.

**Ctrl/Cmd+[** sends the selected objects backward by one position within their layer; **Ctrl/Cmd+]** brings them forward. Add **Shift** to send them to the back or bring them to the front. Change these bindings in **Program Preferences → Keyboard shortcuts**. Existing custom assignments take precedence during the one-time default migration.

## Adding an outline to an existing fill

Select a vector shape and choose **Properties → Stroke → Add stroke**. It uses the current stroke color, width and profile, preserving the fill, its gradient and any rectangle/oval parameters. Existing outlines in a mixed selection retain their style. The new outline follows linked-fill boundary updates, and one Undo restores the fill-only shape.


## Object Drawing and Merge Drawing

The **Drawing mode** buttons in the drawing tool Properties choose how new vector artwork interacts with existing fills:

- **Object** (default) keeps each new shape independent. Overlapping shapes hide each other according to their drawing order; they do not erase each other. No symbol or library asset is created.
- **Merge** is destructive painting. New fills replace covered areas of unprotected artwork; compatible same-color fills can become one region. Intersecting primitives may become ordinary editable paths. Undo restores the previous geometry. Existing outlines are retained.

Changing modes affects new drawing. Select older artwork and enable **Protect from merge drawing** to keep it independent, or disable that option to allow future Merge painting to cut it. Fill Brush, Shade Brush, Light Brush and Bucket keep their specialized painting behaviour.

Use **Object Selection (G)** to move one protected object without selecting its touching neighbours. Use **Group / Ungroup** in Properties for a local group on the same layer, without adding anything to the Library. Selection and Object Selection can move a group together. Area selection and node editing remain available for intentional geometry edits.

## Object appearance

Select a whole vector object, symbol or local group and open **Properties → Appearance**:

- **Opacity** fades the artwork.
- **Brightness** darkens toward black or brightens toward white.
- **Tint** chooses a color; **Tint amount** mixes it with the original colors.
- **Reset appearance** restores the original colors and opacity.

These adjustments leave original fills, strokes, gradient stops and linked palette colors intact. Multiple selected objects receive only the controls you change. Appearance values interpolate between motion or shape tween keys. The controls apply to vector artwork and symbols; raster/video effects remain separate.

## Transform values and workspace space

Object scale and rotation retain a persistent reference through subsequent edits and native saves. A finished scale edit therefore remains visible as its resulting percentage instead of resetting to 100%. Partial area selections become ordinary path fragments only when transformed; Undo restores the original primitive.

**Ctrl/Cmd+0** fits and centres the stage and resets viewport rotation. It does not edit an animated camera. **Ctrl/Cmd+Shift+P** hides or restores the right panel. The viewport toolbar also has a panel toggle, and **View → Properties panel** restores it at any time. All three new tool/action bindings are configurable in Preferences.
