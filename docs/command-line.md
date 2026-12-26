# Command line

[Installation](getting-started.md) | [Viewer](viewer.md) | [File types](settings.md#file-types) | [Building](building.md)

These examples use [RobotExpressive.glb](https://raw.githubusercontent.com/mrdoob/three.js/r180/examples/models/gltf/RobotExpressive/RobotExpressive.glb) from the [viewer example](getting-started.md#first-model).  Run them in the folder containing the file.

```sh
slerp info RobotExpressive.glb
slerp render RobotExpressive.glb robot.png --size 800
slerp contents list RobotExpressive.glb
slerp contents extract RobotExpressive.glb Animations/Dance --out clips
```

The model contains 14 animation clips.  These commands render `robot.png` and save the selected animation with its model in `clips/Animations/Dance.glb`.

## Executable

| Platform | Command |
|---|---|
| Linux | `slerp` |
| Windows PowerShell | `& "$env:LOCALAPPDATA\Programs\Slerp\slerp.exe"` |
| macOS | `/Applications/Slerp.app/Contents/MacOS/Slerp` |

Replace `slerp` in the examples with the command for the installation.  Quote paths that contain spaces.  Use `slerp --help` or add `--help` to a command for its options.

## Opening and inspecting files

```text
slerp [FILE]
slerp view [FILE] [--class NAME]
slerp info FILE [--part NAME]
slerp formats
slerp contents list FILE [--flat]
```

`view` opens the viewer.  The optional `--class` sets the X11 window class or Wayland application ID.  `info` prints file properties.  For a file with multiple parts, select one by name, for example `slerp info freedoom2.wad --part MAP07`.

`formats` lists file types.  `contents list` prints a tree of items.  Add `--flat` for tab-separated paths, sizes, kinds and output formats.

## Rendering

```text
slerp thumbnail SIZE INPUT OUTPUT.png
slerp render INPUT OUTPUT.png [--size N] [--state FILE] [--content]
```

`thumbnail` fits the image within a square of the specified size in pixels.  `render` produces a single frame at 512 pixels by default.  Both can use a saved preview.  Pass `--content` to `render` to draw the file contents when available.

To reproduce a view, choose **File > Copy View State** in the viewer and paste the result into `view.jsonc`.  This records the camera, animation time, selected part and other display settings.

```sh
slerp render RobotExpressive.glb pose.png --state view.jsonc
```

## Extracting items

```text
slerp contents extract FILE [ITEM...] --out DIR [--format FORMAT]
    [--centre] [--skeleton-only] [--markers] [--max-total BYTES] [--force]
```

Use the paths from `contents list`.  Names, folders and quoted patterns such as `"Sprites/TROO*"` also work.  Matching ignores case.  Omit the items to extract everything.

| Option | Effect |
|---|---|
| `--out DIR` or `-o DIR` | Create the destination if needed. |
| `--format auto` | Choose an output for each item.  See [default outputs](viewer.md#extracting-files). |
| `--format raw` | Keep the original bytes when available. |
| `--format FORMAT` | Version 0.1.0 also accepts `png`, `exr`, `wav`, `mid`, `wad` and `glb` for compatible items. |
| `--centre` | Centre an exported model at the origin. |
| `--skeleton-only` | Save an animation with its skeleton and omit the meshes. |
| `--markers` | Include empty archive markers such as `S_START`. |
| `--max-total BYTES` | Limit total output.  The default is 1,000 times the input size or 1 GiB, whichever is larger. |
| `--force` | Replace existing files.  By default extraction preserves them. |

## Conversion

**[Release 0.1.0](https://github.com/eric-frost/slerp/releases/tag/v0.1.0)** writes 3D scenes as GLB regardless of the output filename.  Use a `.glb` extension.  Choose a new output path because `convert` replaces an existing file.

```text
slerp convert INPUT OUTPUT.glb [--part NAME] [--centre] [--png]
```

`--png` converts embedded pictures to PNG.  By default Slerp preserves the original images where possible.

```sh
slerp convert RobotExpressive.glb centred.glb --centre
slerp convert freedoom2.wad map.glb --part MAP01
```

### Source builds after 0.1.0

Check `slerp convert --help`.  Builds with `--pictures` select the output format by extension.

```text
slerp convert INPUT OUTPUT [--part NAME] [--centre]
    [--pictures stored|png|ktx2] [--ktx2 uastc|etc1s]
```

| Output | Contents |
|---|---|
| `.glb` | Scene hierarchy, meshes, materials, skins and animation.  Unsupported features may be approximated. |
| `.obj`, `.stl`, `.ply` | Geometry at rest, without materials or animation.  PLY retains vertex colours.  STL uses millimetres with Z up. |
| `.png`, `.jpg`, `.webp`, `.exr`, `.hdr` | Images and textures, subject to source data and format limits. |
| `.ktx2`, `.dds` | Textures with layers, cube faces and regenerated mip levels. |

For GLB output, `--pictures stored` keeps compatible images.  Use `--pictures png` in place of the older `--png`.  Use `--pictures ktx2` to compress eligible images.  The default KTX2 codec is UASTC.  ETC1S produces smaller files for 8-bit images.

These builds also accept `--pictures` and `--ktx2` with `contents extract`.  Additional extraction formats are `jpeg`, `webp`, `hdr`, `ktx2`, `dds`, `obj`, `stl` and `ply`.

## Desktop integration

```text
slerp associate --list [--tsv]
slerp associate --thumbnails on|off FORMAT...
slerp associate --default on|off FORMAT...
slerp associate --replace-kde on|off FORMAT...
slerp associate --apply
slerp associate --reset
```

Use a format ID, extension, MIME type, category or `all`.  Add `--dry-run` to preview a change.  `--tsv` prints one tab-separated row per format.  See [file types and reset behaviour](settings.md#file-types) before replacing a KDE plugin.

On Windows, `slerp register` and `slerp unregister` manage [Explorer integration](platforms.md#windows-zip).  File managers start `slerp helper` automatically.  For `formats --write` and `formats --check`, see [generated files](building.md#generated-files).

[README](../README.md)
