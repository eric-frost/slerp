# Viewer guide

[Open a sample model](getting-started.md#first-model) | [Game levels](#game-levels) | [Animation](#character-animation) | [Extraction](#extracting-files) | [Scans](#mri-and-ct-scans) | [3D printing](#3d-printing) | [Shortcuts](#shortcuts)

Slerp selects a view based on the file.  **Controls** adjusts the view.  **Inspector** lists properties of the entire file.  **Contents** lists the individual objects, images and other parts.

Drag a tab by its title to move it.  **View > Reset Panel Layout** restores the original layout.

## 3D models

Drag to rotate the model.  Double-click a point on the model to rotate around that point.  Hold **Shift** and drag to pan.  Scroll to zoom.

In **Contents**, hover over an object to highlight it.  Select it to view it separately.  The checkboxes show or hide objects.  Select **Whole scene** to return to the model.

![Individual objects in a chess set, with the white queen outlined](images/viewer-contents.webp)

## Game levels

Open a Quake `.bsp` map or a Doom `.wad` file.  The view starts at the player position.  For a WAD with several maps, select a map in **Controls**.

1. Click the view to look around with the mouse.  Press **Esc** to release it.
2. Use **W**, **A**, **S** and **D** to move.  Use **Q** to descend and **E** to ascend.  Hold **Shift** to move faster.
3. Press **Tab** to switch between first-person and orbit views.

A Doom add-on may need a base WAD for its textures.  Keep the files together.  Slerp displays the [initial state of the map](formats.md#levels-and-maps) without running game scripts.

![LibreQuake level viewed from the player position](images/viewer-level.webp)

## Character animation

Select a clip under **Controls > Animation > Clips**.  **Space** pauses and resumes playback.  While paused, use the comma and period keys to step backward and forward one frame.

To apply animation from another file, open the character first.  Select **Animation > Add Animations from File** and choose the file containing the clips.  Slerp matches joints by name and can adapt motion between compatible humanoid skeletons.  **Foot IK** helps keep the feet in place when the characters have different leg lengths.

The [sample robot](getting-started.md#first-model) includes a 3.33-second **Dance** clip.  The **Morph Targets** sliders change its expression during playback.

![RobotExpressive playing the Dance clip](images/viewer-animation.webp)

## Extracting files

Open a [game archive](formats.md#game-archives), Doom WAD or model and select **Contents**.

1. Search by name or path.  Select an item to preview it.
2. Choose **Extract** and select a destination folder.  With no selection, **Extract All** exports the entire file.
3. To copy an item directly to a file manager, use **Ctrl+C** and paste it into the destination folder.  Dragging items out of the viewer also works on Windows, macOS and Wayland.

| Selected item | Default output |
|---|---|
| Embedded image with its original data | Original image file |
| Doom sprite or texture | PNG |
| Floating-point image without an original image file | OpenEXR |
| Mesh, object, collection or animation clip | GLB |
| Doom DMX sound or MUS music | WAV or MIDI |

Some items, such as camera settings and individual facial expressions, can only be inspected.  Extraction leaves the source file unchanged.  See [command-line extraction](command-line.md#extracting-items) for batch operations.

## MRI and CT scans

For a volume such as a NIfTI file, select **Axial**, **Coronal** or **Sagittal** under **Volume**.  Scroll through the slices or move the slice slider.  Drag with the right mouse button to adjust brightness and contrast.

For a DICOM series, keep the images together and open one file.  The viewer lists the series in slice order.  CT presets adjust the display for tissues such as lung or bone.  Patient details in the tag list are hidden by default.  The image itself can still contain identifying text.

![Axial slice of the TemplateFlow MNI152 brain template](images/viewer-volume.webp)

## 3D printing

Open the slicer's `.gcode` or `.bgcode` file to inspect the printer's path.  An STL file shows the model before slicing.

Move **Print > Layers** to inspect the print up to a given layer.  Select **Only this layer** to isolate one pass.  Use the feature checkboxes to show or hide walls, infill, supports and travel moves.  **Inspector** shows the estimated print time and filament use when the slicer records them.

![A 642-layer G-code file with the outer wall in orange and supports in green](../site/img/screens/gcode.webp)

## Images and textures

Select a layer, channel or cube face under **Controls**.  A mip level is a lower-resolution copy of a texture.  Select a level to check its detail.  The **Contents** panel can also extract a cube map as a panorama.

For an HDR image, adjust exposure.  For FITS or XISF, **Stretch** adjusts the visible brightness range.  Drop an image onto an open colour lookup table to preview the effect on that image.

## Saving and reloading

**File > Open Recent** lists the last 10 files.  **Clear List** empties it.

**File > Save Screenshot** saves the current view.  **File > Save as GLB** saves the 3D scene, including added animation clips.  Some features change during conversion.  For example, Gaussian splats become coloured points.  See [conversion options](command-line.md#conversion).

Slerp watches the open file and related files such as textures.  Press **F5** to reload or enable **View > Always Reload**.  Reloading preserves the camera and the position in the current animation when possible.

## Shortcuts

| Action | Shortcut |
|---|---|
| Open a file | Ctrl+O |
| Previous or next file | Alt+Left or Alt+Right |
| Fit the model or picture | F |
| Reset the view | Home |
| Front, side or top view | 1, 3 or 7.  Hold Ctrl for the opposite side. |
| Switch between perspective and orthographic views | 5 |
| Previous or next animation | `[` or `]` |
| Show or hide panels | F9 |
| Full screen | F11 |
| Save a screenshot | Ctrl+Shift+S |
| Copy view settings for [rendering](command-line.md#rendering) | Ctrl+Shift+C |
| All shortcuts | F1 |

Click the view or press **Esc** if a panel has keyboard focus.

[Image credits](../site/img/CREDITS.md) | [Settings](settings.md) | [Troubleshooting](troubleshooting.md) | [README](../README.md)
