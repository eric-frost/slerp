# Qt 6 image plugin

The optional `slerp-qt-plugin` package lets Gwenview and Dolphin's Information panel display Slerp files.  Dolphin's [folder thumbnails](getting-started.md#dolphin) work independently.

## Installation

Install the plugin package for the same Slerp version, distribution and processor as the [main Linux package](getting-started.md#linux).  Use the same package manager with the plugin filename.  Restart Dolphin and Gwenview.

## Previews

| File | Display |
|---|---|
| KTX2, KTX, ASTC, PVR and other textures | Full-size image with transparency.  Cube maps appear as a cross. |
| Aseprite, Tiled, LDtk, FITS, XISF and other supported images | A still image at the requested size |
| 3D models, scenes, levels, point clouds and materials | A 36-frame rotation in applications that support animation.  Materials appear on a sphere. |

The plugin leaves formats such as DDS, HDR, OpenEXR, TGA and PSD to existing Qt plugins.  A PNG heightmap opens as a regular PNG.  The plugin respects the thumbnail choices in [File Types](settings.md#file-types).

The first frame comes from the thumbnail cache or Slerp's helper.  A request for a second frame starts the full rotation.  Applications that request only one frame receive a still image.

## Building the plugin

Install CMake, a C++ compiler and the Qt 6 development files.  On Debian and Ubuntu, the packages include `qt6-base-dev` and `libgl-dev`.  Run these commands from the repository root.  Adjust `SLERP_EXECUTABLE` to the installed path.

```sh
cmake -S qt -B build-qt -DCMAKE_BUILD_TYPE=Release \
  -DSLERP_EXECUTABLE=/usr/local/bin/slerp
cmake --build build-qt --target slerp_qimage
sudo cp build-qt/plugins/imageformats/slerp_qimage.so \
  "$(qtpaths6 --query QT_INSTALL_PLUGINS)/imageformats/"
```

Qt loads the plugin from its own image formats directory.  On Ubuntu 22.04, `qtpaths6` may be in `/usr/lib/qt6/bin`.  Restart applications after installing the plugin.

## Testing

[The test program](../qt/tests/check.cpp) supports `selftest`, `read`, `movie` and `bench`.  Set `QT_PLUGIN_PATH=build-qt/plugins` to test the build directory.  Set `QT_LOGGING_RULES=slerp.qimage.debug=true` to log read failures.

[Building Slerp](building.md) | [README](../README.md)
