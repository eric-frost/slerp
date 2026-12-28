# Slerp

Slerp is a free, open source viewer for 3D models, textures, game files and images.  It adds thumbnails to Windows Explorer, macOS Finder and Linux file managers.  It reads about **200 formats**.

**Download for [Windows](https://github.com/eric-frost/slerp/releases/latest/download/Slerp-Setup-windows-x64.exe), [macOS](https://github.com/eric-frost/slerp/releases/latest/download/Slerp-macos-arm64.dmg) or [Linux](docs/getting-started.md#linux)**  |  [Installation](docs/getting-started.md)  |  [Supported formats](#supported-formats)  |  [Online documentation](https://github.com/eric-frost/slerp#documentation)

| Dolphin without Slerp | The same folder with Slerp |
|---|---|
| ![A folder of 28 files, most with generic icons](site/img/filemanager/before.webp) | ![Thumbnails of models, scans, game assets and a 3D print in the same folder](site/img/filemanager/after.webp) |

## Getting started

Install Slerp for [Windows](docs/getting-started.md#windows), [macOS](docs/getting-started.md#macos) or [Linux](docs/getting-started.md#linux).  The Windows installer is unsigned.  The Mac app requires Apple Silicon and is not notarized.

Open a model with **Open With > Slerp**.  Drag to rotate it and scroll to zoom.  Press **F1** for keyboard shortcuts.

[Download the sample robot](https://raw.githubusercontent.com/mrdoob/three.js/r180/examples/models/gltf/RobotExpressive/RobotExpressive.glb) and select **Dance** under **Controls > Animation > Clips**.  The [sample model](docs/getting-started.md#first-model) includes 14 animations and three facial expressions.

## Viewer

| [Game levels](docs/viewer.md#game-levels) | [Character animation](docs/viewer.md#character-animation) |
|---|---|
| ![First-person view of a LibreQuake level](docs/images/viewer-level.webp) | ![The robot playing the Dance clip](docs/images/viewer-animation.webp) |
| Walk through Quake and Doom maps in first person. | Play a model's animations or apply clips from another file. |
| **[MRI and CT scans](docs/viewer.md#mri-and-ct-scans)** | **[3D printing](docs/viewer.md#3d-printing)** |
| ![Axial slice of a brain MRI](docs/images/viewer-volume.webp) | ![G-code preview of a bust with its supports in green](site/img/screens/gcode.webp) |
| Scroll through slices and adjust the brightness and contrast. | Inspect the toolpath, infill and supports one layer at a time. |

**[Game archives and model contents](docs/viewer.md#extracting-files)**

The **Contents** panel lists the files in a game archive and the parts of a model.  Select a sprite, texture, mesh or animation to preview it.  **Extract** saves the selection to a folder without changing the original file.

![The Contents panel lists the individual pieces of a chess set and highlights the white queen](docs/images/viewer-contents.webp)

## Supported formats

Support varies by format.  For example, Slerp opens a SketchUp model in 3D, but a SolidWorks file shows only its saved preview.  The [format reference](docs/formats.md) lists extensions, thumbnail defaults and limitations.

| Category | Formats |
|---|---|
| [3D models](docs/formats.md#3d-models) | glTF, GLB, OBJ, FBX, STL, 3MF, PLY, USD, USDZ, COLLADA, 3DS, 3ds Max, SketchUp, Maya, DirectX `.x`, VRML, X3D, OFF, Draco, MagicaVoxel, Blockbench, Minecraft, Roblox |
| [Characters and animation](docs/formats.md#3d-models) | VRM, VRMA, MetaHuman DNA, Quake, Half-Life and Source MDL, MD2, MD3, Doom 3 MD5, IQM, IQE, SMD, Unreal PSK and PSA, MikuMikuDance PMX, PMD and VMD |
| [Point clouds and splats](docs/formats.md#point-clouds-and-splats) | Gaussian splats (PLY, SPLAT, SPZ, SOG), LAS, LAZ, E57, PCD, PTS, PTX |
| [Scenes](docs/formats.md#scenes-and-projects) | Blender, Godot, Unity scenes and prefabs |
| [Levels](docs/formats.md#levels-and-maps) | Quake and Half-Life BSP, Doom WAD, GZDoom PK3 and PK7, MAP, Hammer VMF, Roblox places |
| [Game archives](docs/formats.md#game-archives) | Quake PAK, id Tech 4 PK4, Godot PCK, Valve VPK, Build GRP, Unity packages |
| [Materials](docs/formats.md#materials) | MaterialX, Godot TRES, Substance SBSAR previews |
| [Textures](docs/formats.md#textures) | KTX, KTX2, Basis Universal, DDS, ASTC, WAD2, WAD3, XNB, BLP, PVR, PKM, ART |
| [Sprites and maps](docs/formats.md#sprites-and-tile-maps) | Aseprite, Tiled TMX and TMJ, LDtk, Piskel, Pyxel Edit, SPR, SP2, libGDX, Spine, TexturePacker |
| [Images](docs/formats.md#images) | PNG, APNG, JPEG, JPEG 2000, JPEG XL, JPEG XR, WebP, GIF, TIFF, BMP, TGA, PCX, ICO, CUR, AVIF, HEIF, HEIC, QOI, ICNS, SGI, PBM, PGM, PPM, PNM, PAM, farbfeld, XPM, XBM |
| [Painting and film](docs/formats.md#images) | Photoshop PSD and PSB, GIMP XCF, Krita, OpenRaster, OpenEXR, Radiance HDR, DPX, Cineon, 16-bit PNG heightmaps |
| [Retro graphics](docs/formats.md#retro-computer-art) | Amiga IFF, Atari ST (DEGAS, NEOchrome, Tiny Stuff), Atari 8-bit, Commodore 64 (Koala Painter, Art Studio, Doodle, hires), ZX Spectrum, Amstrad CPC, MSX, Apple II, BBC Micro, ANSI art, PICO-8, TIC-80 |
| [Palettes and colour tables](docs/formats.md#palettes-and-colour-tables) | CUBE, 3DL, ASE, ACO, ACT, GPL, KPL, PAL, HEX, Procreate swatches |
| [Drawings and CAD](docs/formats.md#drawings-and-cad) | DXF, Rhino 3DM, PDF, Illustrator, EPS, PostScript, SVG, WMF, EMF, PICT |
| [Toolpaths and tracks](docs/formats.md#toolpaths-and-gps-tracks) | G-code, binary G-code, GPX, TCX, FIT, KML, KMZ, GeoJSON |
| [Medical images](docs/formats.md#medical-images) | DICOM, NIfTI, Analyze, MetaImage, NRRD |
| [Scientific data](docs/formats.md#scientific-data) | FITS, XISF, NumPy, HDF5, MATLAB v7.3, NetCDF, OME-TIFF, BigTIFF, Aperio SVS, Hamamatsu NDPI, Leica SCN |
| [Saved previews only](docs/formats.md#documents-with-stored-previews) | DWG, DWF, DWFx, SolidWorks, Inventor, Revit, Solid Edge, Fusion, FreeCAD, Cinema 4D, ZBrush, Unreal UAsset, CorelDRAW, Visio, Procreate, Affinity, Sketch, Figma, Clip Studio Paint, Paint.NET, Paint Shop Pro, Pixelmator Pro, PaintTool SAI, InDesign, Adobe XD, Keynote, Pages, Numbers |

## Documentation

[Getting started](docs/getting-started.md) | [Viewer guide](docs/viewer.md) | [Troubleshooting](docs/troubleshooting.md) | [Command line](docs/command-line.md) | [Settings](docs/settings.md) | [Building](docs/building.md) | [Architecture](ARCHITECTURE.md)

## About

Slerp is an early release.  Most testing has been on KDE Plasma, a Windows 11 virtual machine and one Mac.  [Report a bug](https://github.com/eric-frost/slerp/issues) with the Slerp version, operating system and steps to reproduce it.  Include a sample file only if it is suitable for public sharing.  Report security problems [privately](SECURITY.md).

I vibe coded Slerp.  I described the features and AI coding agents wrote all the code and tests.

Slerp is available under the [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE) licence, at your option.  Unless stated otherwise, contributions are licensed under the same terms.  See [third-party notices](THIRD-PARTY.md).

The screenshots include work by Eric Chadwick and Glen Fox ([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)) and a CT image from [LIDC-IDRI](https://doi.org/10.7937/K9/TCIA.2015.LO9QL9SX) (Armato et al., [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/)).  [Image credits and sources](site/img/CREDITS.md).
