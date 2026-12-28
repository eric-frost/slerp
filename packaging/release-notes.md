Slerp adds file manager thumbnails and a viewer for 3D models, textures, game files and images.  Support varies by format.  See the [format reference](https://github.com/eric-frost/slerp/blob/main/docs/formats.md) for limitations.

[Getting started](https://github.com/eric-frost/slerp/blob/main/docs/getting-started.md) | [Viewer guide](https://github.com/eric-frost/slerp/blob/main/docs/viewer.md) | [Report a problem](https://github.com/eric-frost/slerp/issues)

## Changes since 0.2.1

- **Open by default on Windows.**  Applying this setting in File Types opens the Default apps page.  Earlier versions opened the Documents folder instead.
- **Thumbnails on Windows.**  Photoshop, GIMP, Krita, OpenRaster, OpenEXR, SVG, TGA, QOI, JPEG 2000 and other images that Windows cannot preview have Slerp thumbnails by default.  To turn them off, use **Settings > File Types**.
- **Transparent pictures.**  Thumbnails of SVG, QOI and other pictures keep their transparency instead of turning black.  Icon files show their largest picture.
- **File types in Explorer.**  The **Type** column names each format instead of showing "Game or 3D asset".
- **File Types on Windows.**  The list shows the name of the default app and the correct thumbnail provider.
- **Removing the ZIP version.**  `slerp.exe unregister` also stops the background helper.
- **Keyboard.**  **Space** pauses playback after a slider is moved.  **Esc** closes an open dialog on the first press.

## Windows 10 and 11 (x64)

Run `Slerp-Setup-windows-x64.exe`.  It installs Slerp for the current user and adds Explorer thumbnails.  The installer is unsigned.  Edge and Windows may each [display a warning or block installation](https://github.com/eric-frost/slerp/blob/main/docs/troubleshooting.md#windows-blocks-the-installer).

For manual installation, download `Slerp-windows-x64.zip` and follow `README.txt`.

## macOS 11 or later (Apple Silicon)

Open `Slerp-macos-arm64.dmg` and drag Slerp to **Applications**.  Open it once to register Finder thumbnails.  The app is not notarized.  See [Opening Slerp on macOS](https://github.com/eric-frost/slerp/blob/main/docs/troubleshooting.md#opening-slerp-on-macos) if macOS blocks it.

## Linux

Install the `slerp` package for the distribution and processor.  The optional `slerp-qt-plugin` package adds support to Gwenview and Dolphin's Information panel.

| Distribution | x86_64 | ARM64 |
|---|---|---|
| Debian 12+, Ubuntu 22.04+ | `_amd64.deb` | `_arm64.deb` |
| Fedora | `.x86_64.rpm` | `.aarch64.rpm` |
| Arch Linux | `-x86_64.pkg.tar.zst` | Use the tar archive |
| Other distributions | `-linux-x86_64.tar.gz` | `-linux-aarch64.tar.gz` |

See [Linux installation](https://github.com/eric-frost/slerp/blob/main/docs/getting-started.md#linux) for commands.  In Dolphin, run `slerp associate --apply` as the desktop user and restart Dolphin.

## Verifying downloads

`SHA256SUMS` lists the checksums.  The GitHub CLI (version 2.49 or later) can verify the build attestation for a downloaded file.

```sh
gh attestation verify Slerp-Setup-windows-x64.exe --repo eric-frost/slerp
```
