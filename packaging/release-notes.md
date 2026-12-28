Slerp adds file manager thumbnails and a viewer for 3D models, textures, game files and images.  Support varies by format.  See the [format reference](https://github.com/eric-frost/slerp/blob/main/docs/formats.md) for limitations.

[Getting started](https://github.com/eric-frost/slerp/blob/main/docs/getting-started.md) | [Viewer guide](https://github.com/eric-frost/slerp/blob/main/docs/viewer.md) | [Report a problem](https://github.com/eric-frost/slerp/issues)

## Changes since 0.2.0

- **Windows installer.**  Microsoft Defender reported the 0.2.0 installer as a trojan and deleted it.  This was a false detection caused by the installer's compression, which has changed.
- **Uninstalling on Windows.**  The uninstaller also deletes the recent file list, caches and temporary files.
- **Keyboard.**  **Space** pauses and **Home** resets the view after a clip is selected in the list.  **Esc** closes an open dialog.
- **Contents.**  Names stay visible in a narrow panel.  The type and triangle count are hidden first and appear in a tooltip.
- **File Types.**  On Windows, the list shows Slerp for files that open in Slerp without a chosen default app.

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
