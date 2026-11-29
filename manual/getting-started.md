# Workspace and First Steps

## Find your way around

| Area | What you do here |
| --- | --- |
| Home | Create projects and open recent projects or editable examples |
| Left toolbar | Choose drawing, selection and rigging tools |
| Stage | Draw, select, pose and inspect the camera view |
| Timeline below the stage | Choose layers and frames, edit timing and play |
| Properties | Adjust the active tool or selected item |
| Library / Animation / Color | Reuse assets, clips and colors |

Turn on **Command Helper** beside the timeline to see small hints overlaid in the lower-right corner of the viewport. They follow the active tool and rig mode without resizing the canvas or intercepting drawing gestures. Text switches between light and dark over the stage, with an opposite-color edge for legibility over artwork. The complete gesture reference remains available in Preferences. Keyboard bindings can be changed in **File → Program Preferences → Keyboard Shortcuts**. The same page also includes a searchable **Context commands (fixed gestures)** reference for canvas navigation, playback, the exposure sheet and each tool. These context gestures are listed separately from reassignable tool and action bindings.

![The actual LibreToon workspace with the owl exercise, the left toolbar, the Color inspector and the timeline](assets/images/workspace-color.png)

*The same workspace used in [the owl lesson](learn/01-owl.md), captured headlessly from the real editor. Drawing tools are on the left, the stage is in the middle, Color is on the right, and layers and timing are below.*

## Create a small project

1. Choose **New Project** on Home.
2. Use **File → Document Settings** to set a 1280 × 720 stage. Set 24 fps and a short duration using the timeline controls.
3. Select an unlocked vector layer, marked **V**.
4. Choose a brush, draw a stroke, then undo it to check your input.
5. Use **File → Save As** to save a `.ltoon` project in a folder you recognize.

## Before moving on

Make a small visible edit, save again, and check that the document no longer indicates unsaved changes. Keep your first exercise separate from valuable production files.

Continue with [Draw a Little Owl](learn/01-owl.md).

## Navigating with a touchpad

Two-finger scrolling pans the viewport in both directions; pinching zooms around the pointer. A physical mouse wheel keeps its zoom behaviour, and Ctrl+scroll also zooms. Holding Space and dragging remains available with every drawing tool. These gestures move the editor view, including with the Camera tool active; they do not key or move the scene camera.

In **Program Preferences → Interface → Canvas scrolling**, choose **Automatic** for touchpad/mouse detection, **Pan** to pan with every scroll device, or **Zoom** to zoom with every scroll device. Choose Pan when a driver reports touchpad gestures as mouse-wheel events. Pinch and Ctrl+scroll remain zoom gestures in every mode.
