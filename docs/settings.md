# Settings

## File types

Open **Settings > File Types**.  Search by name or extension, then select a format or category.

| Setting | Effect |
|---|---|
| Thumbnails | Request previews from Slerp in the file manager and Qt image plugin. |
| Open by default | Request Slerp as the application for opening a file.  Windows requires confirmation in Default apps. |

These choices are independent.  For example, Slerp can preview an FBX file while double-clicking it still opens a modelling program.  Most common image formats keep the desktop's own thumbnails by default.  In Windows, Slerp also previews images that Windows does not support, such as Photoshop and OpenEXR files.

The [format reference](formats.md) lists the defaults.  Some file managers give their own providers priority.  See [missing thumbnails](troubleshooting.md#files-open-but-thumbnails-are-missing).

### Command-line examples

```sh
slerp associate --list
slerp associate --thumbnails off dds retro --dry-run
slerp associate --default on glb vrm
```

Remove `--dry-run` to apply the thumbnail change.  The last command requests Slerp as the default viewer for GLB and VRM files.

On KDE, `slerp associate --replace-kde on dds` disables the competing plugin in Dolphin.  This affects [other image formats](troubleshooting.md#dolphin) as well.  Use `--replace-kde off dds` to restore it.

### Restoring previous settings

`slerp associate --reset` restores the previous desktop settings where Slerp still controls them.  It preserves later changes by other programs.  The saved choices remain in `file-types.jsonc`.  Run `slerp associate --apply` to apply them again.

On Linux, run the reset command before uninstalling to undo custom file associations.  Restart Dolphin after changing its preview settings.

## Configuration files

Slerp stores `config.jsonc` and `file-types.jsonc` in the following folders.

| Platform | Folder |
|---|---|
| Linux | `$XDG_CONFIG_HOME/slerp` or `~/.config/slerp` |
| Windows | `%APPDATA%\Slerp` |
| macOS | `~/Library/Application Support/Slerp` |

All settings are optional.  For example, this `config.jsonc` uses the integrated GPU for thumbnails and closes the viewer process with its last window.  It also disables the background viewer on Linux.

```json
{
  "gpu": "integrated",
  "viewerKeepAliveSeconds": 0,
  "viewerWithHelper": false
}
```

## Defaults

| Key | Default | Purpose |
|---|---|---|
| `gpu` | `"auto"` | Graphics adapter for thumbnails. |
| `viewerGpu` | `"auto"` | Graphics adapter for the viewer. |
| `helperIdleSeconds` | `120` | Seconds the thumbnail helper stays loaded after its last request. |
| `viewerKeepAliveSeconds` | `30` | Linux and macOS only.  Seconds the viewer stays loaded after its last window closes.  Set to `0` to disable. |
| `viewerWithHelper` | `true` | Linux only.  Keep a viewer ready while the thumbnail helper runs. |
| `animationLibraries` | `[]` | Paths to files in **Animation > Add Animations From**. |
| `volumeMemoryMb` | `1024` | Memory budget in MB for volumes.  Larger volumes load a slice at a time. |
| `imageMemoryMb` | `512` | Memory budget in MB for decoded animation frames.  Additional frames are decoded again as needed. |
| `minecraftTextures` | `""` | Find a local game or resource pack.  Use `"none"` for built-in colours or provide a path to a game JAR, resource pack ZIP or unpacked pack. |
| `viewerAntialiasing` | `4` | Samples per pixel for 3D scenes.  Use `1` to disable, or `4` or `8` where supported. |

On Linux and macOS, **Settings > Stay Loaded After Closing** controls the viewer delay.  On Linux, **Get Ready While Browsing** can keep the viewer running independently of that delay.

### Graphics adapters

Use `"auto"` for the desktop adapter.  On Linux, use `"integrated"`, `"discrete"`, `"software"` or part of an adapter name to request a specific device.  On Windows and macOS, integrated and discrete request low power and high performance, respectively.  Windows also supports software rendering through WARP.

### Environment variables

| Variable | Overrides |
|---|---|
| `SLERP_GPU` | `gpu` |
| `SLERP_VIEWER_KEEP_ALIVE` | `viewerKeepAliveSeconds` |
| `SLERP_VOLUME_MEMORY_MB` | `volumeMemoryMb` |
| `SLERP_IMAGE_MEMORY_MB` | `imageMemoryMb` |
| `SLERP_MINECRAFT_TEXTURES` | `minecraftTextures` |

A running helper or viewer may retain its settings until it exits.  `WGPU_BACKEND` selects a graphics API on platforms with multiple backends.

[Command line](command-line.md) | [Troubleshooting](troubleshooting.md) | [README](../README.md)
