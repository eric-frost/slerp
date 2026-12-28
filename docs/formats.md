# Supported formats

<!-- format-list: intro -->
Slerp lists 206 formats in 16 categories.  File manager thumbnails are enabled by default for 171, for 17 more in Windows and for 5 more in macOS.

<!-- /format-list -->

Run `slerp formats` for the installed version or `slerp associate --list` to check the active file associations.

**Thumbnails** describes Slerp's default setting.  **On** and **off** can be changed in [Settings > File Types](settings.md#file-types).  **On in Windows** and **on in Windows and macOS** apply to images that those systems cannot preview without Slerp.  **None** means Slerp cannot provide a file manager thumbnail for that type.  [Desktop restrictions](troubleshooting.md#files-open-but-thumbnails-are-missing) may still apply.

An *italic extension* is shared by several formats.  Slerp checks the file contents to identify it.  For [saved previews](#documents-with-stored-previews), Slerp reads only the image embedded by the original application.

[Models](#3d-models) | [Point clouds](#point-clouds-and-splats) | [Scenes](#scenes-and-projects) | [Levels](#levels-and-maps) | [Materials](#materials) | [Textures](#textures) | [Sprites](#sprites-and-tile-maps) | [Images](#images) | [Retro graphics](#retro-computer-art) | [Palettes](#palettes-and-colour-tables) | [CAD](#drawings-and-cad) | [Previews](#documents-with-stored-previews) | [Archives](#game-archives) | [Toolpaths and GPS](#toolpaths-and-gps-tracks) | [Medical](#medical-images) | [Scientific](#scientific-data)

<!-- format-list: 3D models -->
## 3D models

| Format | Files | Thumbnails |
|---|---|---|
| glTF binary model (GLB) | `.glb` | on |
| glTF model | `.gltf` | on |
| VRM avatar | `.vrm` | on |
| VRM animation | `.vrma` | none |
| Wavefront OBJ model | `.obj` | on |
| STL model | `.stl` | on |
| Autodesk FBX model | `.fbx` | on |
| COLLADA model | `.dae` | on |
| PLY model, point cloud or splats | `.ply` | on |
| USD scene | `.usda` `.usdc` `.usd` | on |
| USDZ package | `.usdz` | on |
| MagicaVoxel model | `.vox` | on |
| Minecraft schematic or structure | `.schem` `.litematic` `.nbt` `.schematic` | on |
| Roblox model | `.rbxm` `.rbxmx` | on |
| Quake or Half-Life model (MDL) | `.mdl` | on |
| Source engine model (MDL) | `.mdl` | on |
| Quake II model (MD2) | `.md2` | on |
| Quake III model (MD3) | `.md3` | on |
| MetaHuman DNA rig | `.dna` | on |
| 3MF model | `.3mf` | on |
| OFF mesh | `.off` | on |
| 3D Studio mesh (3DS) | `.3ds` | on |
| DirectX model (.x) | `.x` | on |
| VRML world | `.wrl` `.vrml` `.wrz` | on |
| X3D scene | `.x3d` `.x3dz` `.x3dv` `.x3dvz` | on |
| Draco geometry | *`.drc`* | on |
| MikuMikuDance model (PMX) | `.pmx` | on |
| MikuMikuDance model (PMD) | `.pmd` | on |
| MikuMikuDance motion (VMD) | `.vmd` | none |
| Doom 3 model (MD5) | `.md5mesh` | on |
| Doom 3 animation (MD5) | `.md5anim` | none |
| Inter-Quake Model (IQM) | `.iqm` | on |
| Inter-Quake Export (IQE) | `.iqe` | on |
| Source engine model source (SMD) | `.smd` | on |
| Unreal skeletal mesh (PSK) | `.psk` `.pskx` | on |
| Unreal animation set (PSA) | *`.psa`* | none |
| Blockbench model | `.bbmodel` | on |
| 3ds Max scene | `.max` | on |
| SketchUp model | `.skp` | on |
| Maya scene | *`.ma`* *`.mb`* | on |

<!-- /format-list -->

### Models and scenes

**glTF and GLB.**  Slerp reads glTF 2.0, including meshopt and Draco compression, quantized meshes and Basis textures.  Keep external buffers and images in their original folders.  Standalone Draco files can contain meshes or point clouds.

**USD.**  Slerp reads text and binary layers, USDZ packages, point instances and UsdSkel animation.  This includes skeletons, skinning and blend shapes.

**SketchUp.**  The thumbnail can use the saved preview.  The viewer opens the model itself.

**Blockbench.**  Slerp reads cubes, meshes, embedded textures, animations and Blockbench 5 armatures.

### Maya and 3ds Max

Neither format requires the original application.  Check **Inspector** for unsupported modifiers, external references and objects that exist only as construction history.

| Format | Geometry and animation | Materials and textures |
|---|---|---|
| Maya ASCII and binary | Stored meshes, UV sets, normals, vertex colours and common primitives.  Skinned meshes use the current pose or the bind pose for constraint-driven joints. | Lambert, Blinn, Phong, Standard Surface, Arnold Standard Surface, OpenPBR and StingrayPBS.  Slerp looks beside the scene and in `sourceimages`. |
| 3ds Max | Editable Mesh and Editable Poly, standard primitives, TurboSmooth and MeshSmooth.  Slerp preserves the object hierarchy and transforms. | Standard, Physical and Multi/Sub-Object materials with bitmap textures.  Objects without materials use their wire colour. |

Maya thumbnails are rendered from the scene.  3ds Max files can supply a saved preview.

### Characters and animations

Open the model first to [apply a separate animation](viewer.md#character-animation).

| Format | Supported features and related files |
|---|---|
| VRM and MetaHuman | VRM 0.x and 1.0 avatars.  MetaHuman DNA includes head and body meshes with RigLogic face controls. |
| Quake and Half-Life | MDL, MD2 and MD3.  Keep external skins beside the model. |
| Source MDL | Versions 44 to 49 require the matching `.vvd` and `.vtx` files.  Materials come from the game's `materials` folder or VPK archives.  The viewer exposes skins, body groups, facial controls and animation sequences. |
| MikuMikuDance | PMX 2.0/2.1 and PMD models with VMD motion and face animation.  SDEF and QDEF use linear skinning.  Toon ramps, sphere maps, outlines, physics and inverse kinematics are omitted. |
| Doom 3 | Keep `.md5anim` files beside the `.md5mesh` model. |
| Inter-Quake and SMD | IQM and IQE include their animations.  SMD reference models use animation files in the same folder. |
| Unreal ActorX | Keep PSA animation sets beside PSK or PSKX models.  Extra UVs, normals and morph targets are supported.  Vertex colours are omitted. |

### Minecraft

Slerp reads Sponge schematics (versions 1 to 3), Litematica regions, structure block NBT files and MCEdit schematics with pre-1.13 block IDs.  Common block shapes are approximate.  Very large builds use less detail in thumbnails.

The viewer uses a local game or resource pack when available.  Otherwise it assigns colours by block type.  See [Minecraft texture settings](settings.md#defaults).  **Inspector** lists block counts.

### Roblox

Models and places open offline.  Slerp reads binary and XML files, including older XML `.rbxl` files.  Places open at the spawn location.

The viewer draws parts, terrain, water and locally stored mesh geometry.  For server-only meshes it uses a collision shape or a box.  Online decals and textures are omitted.  **Inspector** lists the object counts and approximations.

<!-- format-list: Point clouds and splats -->
## Point clouds and splats

| Format | Files | Thumbnails |
|---|---|---|
| Gaussian splats (.splat) | `.splat` | on |
| Compressed Gaussian splats (SPZ) | `.spz` | on |
| PlayCanvas splats (SOG) | `.sog` | on |
| LAS or LAZ lidar point cloud | `.las` `.laz` | on |
| E57 laser scan | `.e57` | on |
| PCD point cloud | `.pcd` | on |
| PTS point cloud | `.pts` | on |
| PTX laser scan | `.ptx` | on |

<!-- /format-list -->

Gaussian splat support includes 3DGS PLY with spherical harmonics, SuperSplat compressed PLY, SPZ versions 1 to 4 and PlayCanvas SOG.  Slerp samples large splat files to limit memory use.  A PLY file can also hold a conventional mesh or point cloud.

<!-- format-list: Scenes and projects -->
## Scenes and projects

| Format | Files | Thumbnails |
|---|---|---|
| Godot scene | `.tscn` `.scn` `.escn` | on |
| Unity scene or prefab | `.unity` `.prefab` | on |
| Blender file | `.blend` `.blender` | on |

<!-- /format-list -->

**Blender.**  Slerp reads Blender 2.4 through 5.x.  Thumbnails can use Blender's saved preview.  The viewer loads the active scene, collections, instances, materials and packed or external images.  Supported modifiers include Mirror, Array, Subdivision Surface, Solidify, Triangulate, Weld, Edge Split and Smooth by Angle.

**Godot.**  Keep the scene in its project.  Slerp resolves `res://` paths from the folder containing `project.godot`.  It reads text and binary scenes, mesh resources and nested scenes.

**Unity.**  Scenes and prefabs require text serialization.  Use **Project Settings > Editor > Asset Serialization > Force Text** when saving the project.  Keep the `.meta` files under `Assets` so Slerp can locate models and materials.  Terrain and constructive solid geometry subtraction are omitted.

<!-- format-list: Levels and maps -->
## Levels and maps

| Format | Files | Thumbnails |
|---|---|---|
| Roblox place | `.rbxl` `.rbxlx` | on |
| Quake or Half-Life map (BSP) | `.bsp` | on |
| Doom WAD | `.wad` | on |
| Doom resource archive (PK3) | `.pk3` `.ipk3` `.pke` | on |
| Doom resource archive (PK7) | `.pk7` `.ipk7` | on |
| Quake or Half-Life map source (.map) | *`.map`* | on |
| Hammer map source (VMF) | `.vmf` | on |

<!-- /format-list -->

**Quake and Half-Life.**  BSP files include baked lighting.  Editor files from TrenchBroom, J.A.C.K. and Radiant can use textures from WAD archives.  Hammer VMF files support displacements and VTF textures from local files or VPK archives.

**Doom.**  WAD files can contain Doom, Hexen and UDMF maps.  The [viewer](viewer.md#game-levels) opens the first map at the player start.  The thumbnail shows a title screen or an automap.  For an add-on WAD, put the base WAD beside it or set `DOOMWADDIR` or `DOOMWADPATH`.  On Linux, Slerp also checks `/usr/share/games/doom`.

**GZDoom.**  PK3 and PK7 support includes TEXTURES, ANIMDEFS, MAPINFO and GLDEFS.  The viewer draws slopes, 3D floors, coloured light, fog, translucent walls and sky boxes.  Maps show their initial state.  Scripts and models are omitted, portals remain open and dynamic lights appear as markers.

**Roblox.**  See [Roblox models and places](#roblox).

<!-- format-list: Materials -->
## Materials

| Format | Files | Thumbnails |
|---|---|---|
| MaterialX material | `.mtlx` | on |
| Godot material or mesh resource | `.tres` | on |
| Substance material | `.sbsar` | on |

<!-- /format-list -->

MaterialX, USD and Godot materials appear on a sphere or as a saved preview.  For Substance archives, Slerp displays the embedded icon.  It does not evaluate the procedural material.

<!-- format-list: Textures -->
## Textures

| Format | Files | Thumbnails |
|---|---|---|
| KTX 2 texture | `.ktx2` | on |
| KTX texture | `.ktx` | on |
| ASTC texture | `.astc` | on |
| DirectDraw Surface texture (DDS) | `.dds` | on |
| Quake or Half-Life texture WAD | `.wad` | on |
| XNA or MonoGame texture (XNB) | `.xnb` | on |
| Blizzard texture (BLP) | `.blp` | on |
| PowerVR texture (PVR) | `.pvr` | on |
| Ericsson ETC texture (PKM) | `.pkm` | on |
| Build engine tiles (ART) | `.art` | on |

<!-- /format-list -->

**KTX2.**  Slerp reads Zstandard, zlib and Basis Universal data, including ETC1S, UASTC LDR and HDR, XUASTC and XUBC7.

**DDS and ASTC.**  DDS support includes legacy and DX10 headers, BC1 through BC7, BC6H and video formats such as YUY2, UYVY, NV12 and P010.  The [texture viewer](viewer.md#images-and-textures) displays 3D ASTC textures one slice at a time.

**Game textures.**  XNB support includes textures and sprite fonts with LZX or LZ4 compression.  Slerp reads Blizzard BLP1 and BLP2, PowerVR PVR versions 1 to 3, ETC textures and WAD2 or WAD3 packs.  Keep `PALETTE.DAT` beside Build engine ART files for the original colours.

<!-- format-list: Sprites and tile maps -->
## Sprites and tile maps

| Format | Files | Thumbnails |
|---|---|---|
| Aseprite sprite | `.aseprite` `.ase` | on |
| Tiled map | `.tmx` `.tmj` | on |
| LDtk project or level | `.ldtk` `.ldtkl` | on |
| Quake or Half-Life sprite (SPR) | `.spr` | on |
| Quake II sprite (SP2) | `.sp2` | on |
| libGDX or Spine texture atlas | `.atlas` | on |
| TexturePacker sprite sheet data | `.tpsheet` | on |
| Pyxel Edit document | `.pyxel` | on |
| Piskel sprite | `.piskel` | on |

<!-- /format-list -->

**Aseprite, Piskel and Pyxel Edit.**  The viewer plays Aseprite tags and Piskel animations at their recorded frame rate.  Aseprite groups and tilemap layers, Pyxel Edit blend modes and layer opacity are supported.

**Tiled and LDtk.**  Tiled supports orthogonal, isometric, staggered and hexagonal maps, object layers and external tilesets.  LDtk thumbnails show the world.  The viewer opens individual levels, including IntGrid, tile, auto-tile and entity layers.

**Sprite sheets.**  Keep the source image beside its atlas or descriptor.  Slerp outlines and lists the sprites in libGDX, Spine, TexturePacker and Aseprite sheets.

<!-- format-list: Images -->
## Images

| Format | Files | Thumbnails |
|---|---|---|
| 16-bit greyscale PNG (heightmaps and masks) | *`.png`* | on |
| Heightmap PNG (named \*_height.png, \*_disp.png and so on) | `*.height.png` `*_height.png` `*-height.png` `*.heightmap.png` `*_heightmap.png` `*-heightmap.png` `heightmap.png` `*_displacement.png` `*-displacement.png` `*_disp.png` `*_disp_*.png` `*.r16.png` | on |
| Radiance HDR image | `.hdr` `.pic` | on |
| DPX film scan | `.dpx` | on |
| Cineon film scan | `.cin` `.cineon` | on |
| Netpbm PAM image | `.pam` | on |
| farbfeld image | `.ff` | on |
| JPEG XR image | `.jxr` `.wdp` `.hdp` | on |
| GIF image | `.gif` | off |
| Animated PNG | `.apng` | on in Windows |
| WebP image | `.webp` | off |
| TIFF image | `.tif` `.tiff` | off |
| Windows icon or cursor | `.ico` `.cur` | off |
| Netpbm image (PBM, PGM, PPM, PNM) | `.pbm` `.pgm` `.ppm` `.pnm` | on in Windows |
| JPEG 2000 image | `.jp2` `.jpg2` `.jpx` `.jpf` `.j2c` `.jpc` `.j2k` | on in Windows |
| JPEG XL image | `.jxl` | off |
| AVIF image | `.avif` `.avifs` | off |
| HEIF or HEIC image | `.heic` `.heif` `.hif` *`.heics`* | off |
| PNG image | `.png` | off |
| JPEG image | `.jpg` `.jpeg` `.jpe` | off |
| BMP image | `.bmp` `.dib` | off |
| TGA image | `.tga` | on in Windows |
| PCX image | `.pcx` | on in Windows |
| Photoshop document | `.psd` `.psb` | on in Windows |
| GIMP image | `.xcf` `.xcf.gz` `.xcf.bz2` | on in Windows and macOS |
| Krita document | `.kra` `.krz` | on in Windows and macOS |
| OpenRaster image | `.ora` | on in Windows and macOS |
| OpenEXR image | `.exr` | on in Windows |
| QOI image | `.qoi` | on in Windows and macOS |
| Apple icon | `.icns` | on in Windows |
| SGI image | `.sgi` `.rgb` *`.rgba`* *`.bw`* *`.int`* *`.inta`* | on in Windows |
| X pixmap (XPM) | `.xpm` | on in Windows and macOS |
| X bitmap (XBM) | `.xbm` | on in Windows |

<!-- /format-list -->

### Photographs and animation

JPEG, PNG, WebP and TIFF images follow their EXIF orientation.  Slerp converts supported colour profiles, including Display P3, Adobe RGB and Rec. 2020, to sRGB.

GIF, animated PNG, WebP, JPEG XL and AVIF support playback and frame stepping.  **Space** pauses playback.  Use the comma and period keys to step through a paused animation.  The [image cache setting](settings.md#defaults) limits memory use.

**AVIF and HEIC.**  AVIF support includes image sequences, grids, alpha, 8 to 12 bits per channel and HDR.  HEIC requires the system's libheif.

**JPEG XR.**  Slerp reads greyscale, RGB, RGBA, packed and tiled files, including half-precision scRGB screenshots from Windows.

**Other images.**  ICO, CUR and Apple ICNS files can contain several image sizes.  Netpbm support includes P1 through P6 and 8-bit or 16-bit PAM.  SGI images can be uncompressed or run-length encoded.

### Layered images

| Format | Display and limitations |
|---|---|
| Photoshop | PSD and PSB at 1, 8, 16 or 32 bits.  Slerp uses the saved composite when available and can rebuild it from layers, masks and groups.  CMYK conversion ignores colour profiles. |
| GIMP | XCF through GIMP 3, including gzip and bzip2 files.  Groups, masks, layer offsets, blend modes and composite spaces are supported. |
| OpenRaster | The merged image, a composite of the layer stack or the saved thumbnail, in that order. |
| Krita | The merged picture or saved preview, with the layer list. |

### HDR and film

**OpenEXR.**  Select a part or layer and adjust exposure in the viewer.  Slerp supports scan lines, tiles, mip levels and compressed images, including PIZ, B44 and DWA.  Deep images are unsupported.

**Radiance and heightmaps.**  Slerp maps HDR values to the display range.  It scales 16-bit greyscale heightmaps to the range of values in the image.

**DPX and Cineon.**  DPX supports both byte orders, 8 to 16 bits, packed and filled words, RGB, RGBA, luma and chroma.  Cineon uses 10-bit printing density.  **Inspector** lists metadata such as frame position, slate and time code.

<!-- format-list: Retro computer art -->
## Retro computer art

| Format | Files | Thumbnails |
|---|---|---|
| Atari ST DEGAS picture | `.pi1` `.pi2` `.pi3` `.pc1` `.pc2` `.pc3` | on |
| Atari ST NEOchrome picture | `.neo` | on |
| Atari ST Tiny Stuff picture | `.tn1` `.tn2` `.tn3` `.tny` | on |
| Commodore 64 Koala Painter picture | `.koa` `.kla` | on |
| Commodore 64 Art Studio picture | `.art` `.aas` | on |
| Commodore 64 Doodle picture | `.dd` `.jj` | on |
| Commodore 64 hires bitmap | `.hir` `.hpi` `.ocp` | on |
| ZX Spectrum screen | *`.scr`* | none |
| Amstrad CPC screen | *`.scr`* | none |
| MSX screen dump | `.sc2` `.sc5` `.sc6` `.sc7` `.sc8` `.sc12` `.sr5` `.sr6` `.sr7` `.sr8` `.sr12` `.s12` `.srs` | on |
| Apple II hi-res picture | `.hgr` | on |
| Apple II double hi-res picture | `.dhr` | on |
| Atari 8-bit picture | `.mic` `.g15` `.gr15` `.gr9` `.gr8` | on |
| BBC Micro screen dump | `.bbc` | on |
| ANSI art | `.ans` | on |
| PICO-8 cartridge | `.p8` | on |
| TIC-80 cartridge | `.tic` | on |
| Amiga IFF picture | `.iff` `.ilbm` `.lbm` | on |

<!-- /format-list -->

Slerp preserves the original pixel proportions.  For files without headers, the extension and exact file size determine the format.

| System | Formats and dependencies |
|---|---|
| Atari ST and 8-bit | DEGAS, compressed DEGAS, NEOchrome, Tiny Stuff, MIC and G15 |
| Commodore 64 | Koala Painter, Art Studio, Doodle and high-resolution bitmaps |
| ZX Spectrum and Amstrad CPC | Standard and Timex Spectrum screens.  CPC uses a neighbouring `.pal` file to determine the mode where available.  Both use `.scr` and have no file manager thumbnails. |
| MSX | Modes 2, 5, 6, 7, 8 and 12.  Keep the `.pl5` palette with the image. |
| Apple II and BBC Micro | Apple high and double high resolution, BBC screen dumps |
| Amiga | IFF ILBM and PBM, including HAM, Extra Half-Brite, masks and true colour |

**ANSI art.**  Slerp uses an 8x16 CP437 font and reads iCE colours, cursor movement and SAUCE metadata.

**PICO-8 and TIC-80.**  The thumbnail shows the cartridge label or cover.  Without one, it shows the sprite sheet.

<!-- format-list: Palettes and colour tables -->
## Palettes and colour tables

| Format | Files | Thumbnails |
|---|---|---|
| Colour lookup table (Cube) | `.cube` | on |
| Colour lookup table (3DL) | `.3dl` | on |
| Adobe Swatch Exchange palette (.ase) | `.ase` | on |
| Photoshop swatches (.aco) | `.aco` | on |
| Adobe colour table (.act) | `.act` | on |
| GIMP palette (.gpl) | `.gpl` | on |
| Krita palette (.kpl) | `.kpl` | on |
| JASC palette (.pal) | *`.pal`* | on |
| RIFF palette (.pal) | *`.pal`* | on |
| Hex colour list (.hex) | `.hex` | on |
| Procreate swatches | `.swatches` | on |

<!-- /format-list -->

**Lookup tables.**  The preview shows the same photograph with and without the colour adjustment.  Drop another image into the viewer to apply the table to that image.

**Palettes.**  The thumbnail shows a grid of swatches.  The viewer lists each colour by name and hexadecimal value, with CMYK, Lab or HSB values when present.  Click a value to copy it.

<!-- format-list: Drawings and CAD -->
## Drawings and CAD

| Format | Files | Thumbnails |
|---|---|---|
| AutoCAD drawing (DXF) | `.dxf` | on |
| Rhino model (3DM) | `.3dm` | on |
| Windows Metafile (WMF) | `.wmf` `.wmz` | on |
| Enhanced Metafile (EMF) | `.emf` `.emz` | on |
| Macintosh PICT picture | `.pict` `.pct` `.pict1` `.pict2` | on |
| PDF document | `.pdf` | off |
| Adobe Illustrator drawing | `.ai` | on |
| Encapsulated PostScript (EPS) | `.eps` `.epsi` `.epsf` | on in Windows |
| PostScript document | `.ps` | off |
| SVG drawing | `.svg` `.svgz` `.svg.gz` | on in Windows |

<!-- /format-list -->

### CAD

**AutoCAD DXF.**  Slerp reads text and binary drawings from R10 onward.  Supported elements include curves, hatches, dimensions, text, nested blocks, layers and meshes.  Flat drawings redraw at each zoom level and offer light or dark paper.  Drawings with depth open as 3D scenes.  [DWG files](#documents-with-stored-previews) show saved previews only.

**Rhino.**  Slerp loads the render meshes stored in 3DM versions 2 to 9, including block instances, layers and materials.  Files saved without meshes open as a preview when available.

### Vector graphics and documents

**Metafiles.**  Slerp displays WMF, EMF, EMF+, compressed WMZ and EMZ, and Macintosh PICT versions 1 and 2.  Text uses a system font or a built-in stroke font.

**SVG and PDF.**  The viewer redraws pages at each zoom level.  For a multi-page PDF, use the page selector, arrow keys or **Page Up** and **Page Down**.  Files that require an opening password are unsupported.

**Illustrator.**  PDF-compatible AI files open as artboards.  Older PostScript files follow the EPS rules.

**EPS and PostScript.**  EPS files can include a TIFF, Windows Metafile, EPSI or XMP preview.  Without a preview, EPS requires a local Ghostscript installation.  PostScript always requires Ghostscript.

<!-- format-list: Documents with stored previews -->
## Documents with stored previews

| Format | Files | Thumbnails |
|---|---|---|
| Unreal Engine asset | `.uasset` | on |
| Cinema 4D scene | `.c4d` | on |
| ZBrush tool, project or document | `.ztl` `.zpr` `.zbr` | on |
| Procreate artwork | `.procreate` | on |
| Affinity document | `.afphoto` `.afdesign` `.afpub` `.af` | on |
| Sketch document | `.sketch` | on |
| Figma file | `.fig` | on |
| Clip Studio Paint illustration | `.clip` | on |
| Paint.NET image | `.pdn` | on |
| InDesign document | `.indd` | on |
| Adobe XD document | `.xd` | on |
| FreeCAD document | `.fcstd` | on |
| CorelDRAW drawing | `.cdr` `.cdt` `.cmx` | on |
| Visio drawing | `.vsd` `.vss` `.vst` `.vsdx` `.vsdm` `.vstx` `.vssx` | on |
| AutoCAD drawing | `.dwg` | on |
| Autodesk DWF or DWFx file | `.dwf` `.dwfx` | on |
| SolidWorks part, assembly or drawing | `.sldprt` `.sldasm` `.slddrw` | on |
| Autodesk Inventor file | `.ipt` `.iam` `.idw` `.ipn` | on |
| Autodesk Revit project or family | `.rvt` `.rfa` `.rte` | on |
| Solid Edge part, assembly or draft | `.psm` `.dft` *`.par`* *`.asm`* | on |
| Autodesk Fusion design | `.f3d` | on |
| Apple Keynote, Pages or Numbers document | `.key` `.pages` `.numbers` | on |
| Paint Shop Pro image, frame or tube | `.pspimage` `.pspframe` `.psptube` *`.psp`* *`.tub`* *`.pfr`* | on |
| Pixelmator Pro document | *`.pxd`* | on |
| PaintTool SAI document | `.sai` `.sai2` | on |

<!-- /format-list -->

**Preview only.**  Slerp displays an image stored in the file.  It cannot reconstruct the original model, layers or document from that image.  A file saved without a preview may show no image.  Open the file from Slerp if the desktop does not offer **Open with**.

| Application | Coverage |
|---|---|
| Cinema 4D, ZBrush and Unreal Engine | Cinema 4D R13 or later, ZBrush tools and projects, Unreal asset thumbnails |
| AutoCAD and Autodesk DWF | DWG R13 onward.  DWF and DWFx can include a separate image for each sheet. |
| SolidWorks and Fusion | SolidWorks parts, assemblies and drawings in both the older OLE and newer record formats.  Fusion archives with deflate or Zstandard compression. |
| CorelDRAW and Visio | CorelDRAW 7 through X7 and later files that retain the X7 layout.  Visio previews can contain metafiles. |
| Figma and Pixelmator Pro | Local Figma copies and Pixelmator's Quick Look image |
| Apple iWork | Keynote, Pages and Numbers from iWork '09 and the 2013 generation onward |
| Paint Shop Pro and PaintTool SAI | Paint Shop Pro 5 through 2023.  SAI thumbnails and the merged SAI 2 canvas when present. |

<!-- format-list: Game archives -->
## Game archives

| Format | Files | Thumbnails |
|---|---|---|
| Quake PAK archive | `.pak` | on |
| id Tech 4 archive (PK4) | `.pk4` | on |
| Godot package (PCK) | *`.pck`* | on |
| Valve package (VPK) | `.vpk` | on |
| Build engine group file (GRP) | `.grp` | on |
| Unity package | `.unitypackage` | on |

<!-- /format-list -->

Open **Contents** to [preview or extract individual entries](viewer.md#extracting-files).  Quake PAK, Godot PCK, Valve VPK and Build GRP thumbnails show a selection of images from the archive.  Unity packages list assets under their original project paths.

Keep split VPK files together.  Slerp reads VPK versions 1 and 2 and unencrypted Godot PCK versions 1 to 4.  See [levels and maps](#levels-and-maps) for Doom archives.

<!-- format-list: Toolpaths and GPS tracks -->
## Toolpaths and GPS tracks

| Format | Files | Thumbnails |
|---|---|---|
| G-code toolpath | `.gcode` `.gco` *`.g`* *`.gc`* *`.nc`* *`.ngc`* *`.tap`* *`.cnc`* | on |
| Binary G-code | `.bgcode` | on |
| GPS track (GPX) | `.gpx` | on |
| Garmin activity (TCX) | `.tcx` | on |
| Activity file (FIT) | `.fit` | on |
| Map data (KML or KMZ) | `.kml` `.kmz` | on |
| GeoJSON | `.geojson` `.geo.json` | on |

<!-- /format-list -->

**3D printing and CNC.**  G-code thumbnails use the largest embedded slicer image or a rendering of the toolpath.  The [print viewer](viewer.md#3d-printing) displays individual layers and features, including travel moves.  Mill and laser files show cuts.  Binary G-code support includes deflate, heatshrink and MeatPack.

**Tracks.**  The thumbnail shows the route from above.  The viewer shows the route in 3D with an elevation profile.  Select elevation, speed, heart rate, cadence or power to colour the route when the data is present.  The viewer works offline without map tiles.

<!-- format-list: Medical images -->
## Medical images

| Format | Files | Thumbnails |
|---|---|---|
| DICOM medical image | `.dcm` *`.dicom`* | on |
| NIfTI medical volume | `.nii` `.nii.gz` | on |
| Analyze or NIfTI header (.hdr beside an .img) | *`.hdr`* | on |
| MetaImage volume | `.mha` `.mhd` | on |
| NRRD volume | `.nrrd` `.nhdr` | on |

<!-- /format-list -->

**DICOM.**  Slerp reads CT, MR, X-ray, ultrasound and colour images.  It recognizes files without extensions and can open a DICOMDIR index.  Supported encodings include explicit and implicit VR, deflate, uncompressed pixels, RLE, JPEG, JPEG-LS and JPEG 2000.  Video transfer syntaxes are unsupported.

The [scan viewer](viewer.md#mri-and-ct-scans) steps through a series in slice order, plays multi-frame images and offers CT window presets.  The tag list hides patient details by default.

**Volumes.**  NIfTI-1 and NIfTI-2 support includes gzip compression and paired headers and images.  Keep Analyze `.hdr` and `.img` files together.  MetaImage headers require their referenced `.raw` or `.zraw` data.  NRRD supports raw, gzip, bzip2 and text data.

Use the volume controls to change planes, select a time point, display a maximum intensity projection or inspect a voxel value.  Larger volumes load one plane at a time according to [volumeMemoryMb](settings.md#defaults).

<!-- format-list: Scientific data -->
## Scientific data

| Format | Files | Thumbnails |
|---|---|---|
| FITS astronomy image | `.fits` `.fit` `.fts` `.fits.fz` `.fit.fz` `.fts.fz` | on |
| PixInsight image (XISF) | `.xisf` | on |
| NumPy array | `.npy` `.npz` | on |
| OME-TIFF microscopy image | `.ome.tif` `.ome.tiff` `.ome.btf` `.ome.tf2` `.ome.tf8` | on |
| BigTIFF image | `.btf` `.tf2` `.tf8` | on |
| Aperio whole-slide image (SVS) | `.svs` | on |
| Hamamatsu whole-slide image (NDPI) | `.ndpi` | on |
| Leica whole-slide image (SCN) | `.scn` | on |
| HDF5 data | `.h5` `.hdf5` `.hdf` *`.he5`* | on |
| NetCDF data | `.nc` | on |
| MATLAB v7.3 data | *`.mat`* | on |

<!-- /format-list -->

**Arrays.**  NumPy supports numeric arrays in C or Fortran order, including images and stacks.  Object arrays and pickled data are refused.  Slerp reads classic NetCDF, 64-bit NetCDF, CDF-5, NetCDF-4 and HDF5, including MATLAB v7.3.  Some HDF5 layouts and chunk indexes are unsupported.

**Microscopy.**  Slerp reads TIFF stacks, tiled images, BigTIFF, OME-TIFF and ImageJ hyperstacks.  Keep companion files together.  The viewer supports Aperio, Hamamatsu, Leica, Philips and generic pyramidal slides.  The thumbnail comes from the smallest level.  Other levels, labels and overview images appear as separate parts.  CZI, LIF, ND2, MIRAX, VSI and BIF are unsupported.

**Astronomy.**  FITS and XISF open on the first image.  Other images appear in the part selector.  Three planes display as colour.  Other plane counts appear as layers.  FITS support includes Bayer mosaics, scaling, blank values and Rice, gzip, PLIO or HCOMPRESS tile compression.  XISF supports zlib, LZ4, LZ4HC and Zstandard.

The **Stretch** controls adjust the brightness range for faint detail.  Choose Linear, Auto, Asinh or Log and set the black and white points.  The viewer remembers the settings for each format.

[Viewer guide](viewer.md) | [Troubleshooting](troubleshooting.md) | [README](../README.md)
