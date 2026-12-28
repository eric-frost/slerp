# Troubleshooting

[Installation](getting-started.md) | [File types](settings.md#file-types) | [Format reference](formats.md)

## Windows blocks the installer

Slerp's installer is unsigned.  If SmartScreen displays "Windows protected your PC", check that the file came from the [Slerp release page](https://github.com/eric-frost/slerp/releases/latest).  Select **More info** to review the program name.  Choose **Run anyway** only if the source is trusted.

[Smart App Control](https://support.microsoft.com/en-us/windows/security/threat-malware-protection/smart-app-control-frequently-asked-questions) or an organization policy may block the installer without offering that option.

## Opening Slerp on macOS

The Mac app is signed locally and has no Apple notarization.  If macOS cannot verify the developer, first [check the download](#checking-a-download).  For a trusted copy, try opening the app once, then select **System Settings > Privacy & Security > Open Anyway** beside Slerp.  Confirm when prompted.  See [Apple's instructions](https://support.apple.com/en-us/102445).

## Checking a download

Each [release](https://github.com/eric-frost/slerp/releases/latest) includes `SHA256SUMS`.  Compare the checksum for the downloaded file with its entry in that list.  The GitHub CLI can also verify that the project's release workflow built the file.  Replace the filename below with the download to verify.

```sh
gh attestation verify Slerp-Setup-windows-x64.exe --repo eric-frost/slerp
```

## Files open but thumbnails are missing

1. Enable previews in the file manager and use a large icon size.
2. Check **Settings > File Types** in Slerp.  Search for the extension and check the thumbnail setting.  The default application is a separate choice.
3. Check the [format reference](formats.md).  For example, an animation file may need a model before it can be displayed.
4. Follow the steps for the file manager below.

### Dolphin

Run `slerp associate --apply` as the current user, then restart Dolphin.  Check **Settings > Interface > Previews** for Slerp.

KDE's own plugins take precedence for DDS, Blender and 3MF.  **Settings > File Types** can disable the corresponding KDE plugin.  This affects every format that plugin handles.  For example, disabling the image plugin for DDS also affects PNG, GIF and WebP.  Review the other formats first.

The [Qt plugin](qt-plugin.md) controls the Information panel separately.  Restart Dolphin after installing it.

### GNOME Files

For a manual installation, use the `/usr` prefix.  The thumbnail service has limited access to the system.  Install Mesa's Vulkan drivers for software rendering.  The service cannot read neighbouring files, so a model may appear without its external textures.

### Windows Explorer

Press **F5** to refresh the folder.  After an upgrade, Explorer may still have the previous thumbnail handler loaded.  Restart **Windows Explorer** in Task Manager or sign out and back in.  For a ZIP installation, [register the program](platforms.md#windows-zip) again if its folder has moved.

### Finder

Open Slerp once.  Check **System Settings > General > Login Items & Extensions > Quick Look** for the Slerp extension.

Finder keeps its own providers for GLB, OBJ, STL, USD and [several other formats](platforms.md#finder).  A GLB file may show a generic icon even when the viewer opens it correctly.  Use an FBX file to check the Slerp extension.

## The thumbnail differs from the viewer

Slerp can use the preview saved by the original application.  The viewer loads the model itself when the format permits it.  The [saved preview formats](formats.md#documents-with-stored-previews) contain the only image Slerp can display for those files.

## Parts of a model are missing

Keep a glTF file with its `.bin` file and texture folders.  An OBJ may need an `.mtl` file and the images it references.  Open Godot and Unity scenes from their project folders.  Check the [format notes](formats.md) for external files and unsupported features.

## An image or document will not open

HEIC requires the system's libheif.  PostScript and EPS without a saved preview require Ghostscript.  Slerp cannot open a PDF that requires a password.

## Keyboard shortcuts stop working

A panel control can take keyboard focus.  Click the main view or press **Esc** to return focus.  Press **F1** for shortcuts.  Use **View > Reset Panel Layout** to restore the original tabs.

## Reporting a problem

Report security problems [privately](../SECURITY.md).  [Open an issue](https://github.com/eric-frost/slerp/issues) with the operating system, Slerp version, file type and steps to reproduce the problem.  For thumbnail problems, name the file manager and indicate whether the file opens in the viewer.  Share only files and screenshots suitable for a public issue.  Medical images can contain identifying information in the pixels as well as in the metadata.

[README](../README.md)
