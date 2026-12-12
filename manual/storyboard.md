# Storyboard and Animatic

## Draw a storyboard

1. Open **Tools → Storyboard**. The regular viewport becomes a sketch editor. Your animation artwork remains separate.
2. Draw a sketch using Brush, Pen, shapes or the Raster Brush. A sketch is held for the complete panel duration.
3. Click **Panel** beside a scene heading to add a blank sketch. Use the copy icon on a card to clone it, then edit the copy independently.
4. Name the panel and set **Frames**. At 24 fps, a 24-frame panel lasts one second.
5. Click a preview to select its panel. Drag a panel body onto another panel to reorder it or move it into another scene. Drag either edge to change its duration; downstream panels ripple to keep the storyboard continuous. Drag a scene header onto another header to reorder scenes.

Scenes contain panels; scene names and order are shared with **Manage Scenes**. Each panel starts a new drawing exposure. Panel duration changes rebuild the animatic exposures, without resizing the animation scenes. Undo restores an edit.

## Add sound and play

Click **Import** to add audio at the playhead. Imports fill an empty unlocked lane, or create a new lane; imported assets also remain in the Library. The soundtrack below the cards uses global animatic frames. Move clips along their rows, drag their edges to trim, and use the track controls to manage playback. Imported sound never lengthens the panels automatically: extend a panel if you want a longer animatic.

**Play Animatic** plays every panel, including panels in later scenes, with this soundtrack. Pause using the same button. Audio remains fixed to global animatic time when you reorder panels, so review sync after editing timing.

**Export Animatic Video** opens the normal export options for the sketch sequence. Choose a video format, resolution and frame range. Video/audio encoding requires FFmpeg. Export while in Storyboard to render sketches and its soundtrack; export from animation to render the finished work instead.

## Use sketches while animating

Click **Return to animation**. The layers you drew in Storyboard are not inserted into your animation or asset library.

Enable **Show storyboard draft** between Shift & Trace and Onion Skin. The translucent sketch follows the current scene's local frame and the accumulated panel durations. For example, if Panel B starts at frame 30 and the animation scene ends at frame 24, Panel B is outside the visible range. Extending the animation scene later reveals it automatically.

Save the `.ltoon` project to keep sketches and audio together with the animation. Storyboard content is native project data; exchange formats such as FLA and SVG do not carry the storyboard editor.

## Timeline, scene colors and voice-over

Panels and sound share one frame ruler and horizontal scroll position. Panel width follows duration. The scrollable timeline also includes the full length of long audio clips, so their far edge can be reached and trimmed without extending the panels. Use Zoom for detailed trims, Fit to see the whole animatic, the scrollbar or Shift+wheel to navigate. Dragging near the viewport edges scrolls further along the timeline.

Each scene has a subtle colored outline around its panels. Select a panel and use the color swatch next to the scene name to customize it; the color is stored in the native project.

**Audio track** creates an empty lane. Import clips or drag library audio onto a lane. Drag clips between lanes to arrange overlapping dialogue, ambience and music; overlapping clips within one lane are protected. Right-click a track header to rename or delete it. Empty audio lanes remain available after moving their clips.

Click **Record** to capture your system's default microphone from the current playhead. The red timer and meter show recording activity; the panels advance visually while recording. **Stop recording** inserts the take as a WAV-backed audio clip on a new Voice track. If the take extends beyond the animatic, the last panel is lengthened to fit. Undo restores the take and duration together. Returning to animation, saving, going Home or closing the app stops and inserts a running take first.

Microphone capture starts only when you click Record. Allow microphone access in your system privacy settings if prompted. Captures are bounded to ten minutes or 64 MiB of WAV data, with the existing animatic frame bounds also applying. The microphone uses the system input device; choose a different default input through your system sound settings. Existing soundtrack playback is stopped during recording to avoid recording speaker output.

The audio-track and voice-recording actions can be assigned shortcuts in Preferences.

## Panel annotations and PDF

Write action, dialogue and camera directions in the notes field directly below each panel in the timeline. Zoom in for narrow panels. Notes follow panels when moved or cloned and are saved with the project.

Click **Export Storyboard PDF**, beside **Export Animatic Video**, to save an A4 document with all scenes, panel sketches, frame ranges, durations and annotations. Long notes continue onto additional pages. PDF export works directly in LibreToon without FFmpeg.
