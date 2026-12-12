# Property Curves

## Animate an object's values

1. Select one drawing object and open **Property curves** in Properties, or **Tools → Property Curves**.
2. Choose a property, such as **Position X**, **Rotation** or **Opacity %**.
3. Click **Key at playhead** at two or more frames. Change values in the graph or its numerical rows.
4. Choose **Hold**, **Linear**, **Smooth** or **Bezier**.

These channels store actual values, unlike the existing easing graph, which controls progress between drawing keys. Unkeyed properties keep their existing behavior. For an object with value channels, changing its transform or appearance fields updates the channel at the current frame.

## Shape the curve

Click a key to select it. **Shift-click** selects several; drag them together to move their timing and values while retaining spacing. Moves that collide with unselected keys are rejected.

In **Bezier**, drag the white handles. **Link tangents** keeps their slopes aligned; **Alt-drag** breaks the link. The **In / Out** fields provide numerical slopes. Tangent slopes are value units per frame.

Use **Copy keys** and **Paste at playhead** to transfer selected keys. **Time % → Scale selected time** scales around the earliest selected key; 200% doubles their spacing. Slopes are adjusted to preserve the retimed shape. A collision cancels the scale operation.

Enable **Cycle** to repeat the channel after its final key. Without Cycle the final value is held.

## Rig, camera, light and FX values

Select a bone, Puppet pin, camera, light or adjustment layer, then open **Tools → Property Curves**. Choose the corresponding target tab in the animation graph. Open **Property values · absolute channels**, choose a property and enable **Animate this property with values**.

This seeds the channel from the segment's endpoint values. Add keys and edit its tangents using the same graph widget. Other properties continue to use their existing shared or independent timing curves.

Available channels include bone translation, rotation, scale and stretch; Puppet pin X/Y; camera X/Y, angle and zoom; light position, radius, intensity, angle, elevation, falloff, relief, shadow, cone and softness; FX numeric parameters and colors, including level controls. Color-curve node topology remains editable in the existing Color Curves effect editor.

Object channels use scene-local frames. Camera value channels use the camera timeline; bone, pin, light and FX overrides are relative to the selected animation segment. Values and tangents are stored in native projects; interchange formats may approximate or omit them, so retain the native `.ltoon` master.
