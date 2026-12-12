# Storyboard and Animatic

## Draw a storyboard

1. Open **Tools → Storyboard**. The regular viewport becomes a sketch editor. Your animation artwork remains separate.
2. Draw a sketch using Brush, Pen, shapes or the Raster Brush. A sketch is held for the complete panel duration.
3. Click **Panel** beside a scene heading to add a blank sketch. Use the copy icon on a card to clone it, then edit the copy independently.
4. Name the panel and set **Frames**. At 24 fps, a 24-frame panel lasts one second.
5. Click a preview to select its panel. Drag a panel title onto another title in the same scene to reorder it. Drag a **SCENE** heading onto another heading to reorder scenes.

Scenes contain panels; scene names and order are shared with **Manage Scenes**. Each panel starts a new drawing exposure. Panel duration changes rebuild the animatic exposures, without resizing the animation scenes. Undo restores an edit.

## Add sound and play

Click **Import sound** to add audio. The soundtrack below the cards uses global animatic frames. Move clips along their rows, drag their edges to trim, and use the track controls to manage playback. Imported sound never lengthens the panels automatically: extend a panel if you want a longer animatic.

**Play Animatic** plays every panel, including panels in later scenes, with this soundtrack. Pause using the same button. Audio remains fixed to global animatic time when you reorder panels, so review sync after editing timing.

**Export Animatic** opens the normal export options for the sketch sequence. Choose a video format, resolution and frame range. Video/audio encoding requires FFmpeg. Export while in Storyboard to render sketches and its soundtrack; export from animation to render the finished work instead.

## Use sketches while animating

Click **Return to animation**. The layers you drew in Storyboard are not inserted into your animation or asset library.

Enable **Show storyboard draft** between Shift & Trace and Onion Skin. The translucent sketch follows the current scene's local frame and the accumulated panel durations. For example, if Panel B starts at frame 30 and the animation scene ends at frame 24, Panel B is outside the visible range. Extending the animation scene later reveals it automatically.

Save the `.ltoon` project to keep sketches and audio together with the animation. Storyboard content is native project data; exchange formats such as FLA and SVG do not carry the storyboard editor.
