# Getting started

[Download Slerp](https://github.com/eric-frost/slerp/releases/latest) for [Windows](#windows), [macOS](#macos) or [Linux](#linux).  The viewer works independently of file manager thumbnails.

## Windows

Windows 10 or 11, x64.

1. Download [Slerp-Setup-windows-x64.exe](https://github.com/eric-frost/slerp/releases/latest/download/Slerp-Setup-windows-x64.exe).
2. Run the installer.  The installer is unsigned.  Edge and Windows may each [display a warning](troubleshooting.md#windows-blocks-the-installer) before it runs.
3. Select **Launch Slerp** on the last page, or open Slerp later from the Start menu or with **Open with > Slerp** in Explorer.

The installer adds Explorer thumbnails and installs Slerp for the current user.  It requires no administrator rights.  For manual installation, see the [Windows ZIP instructions](platforms.md#windows-zip).

## macOS

macOS 11 or later on Apple Silicon.  Intel Macs are unsupported.

1. Download [Slerp-macos-arm64.dmg](https://github.com/eric-frost/slerp/releases/latest/download/Slerp-macos-arm64.dmg).
2. Open the disk image and drag Slerp to **Applications**.
3. Open Slerp from **Applications**.  The app is not notarized, so macOS blocks the first launch.  Close the message.
4. Select **System Settings > Privacy & Security > Open Anyway** beside Slerp.  Confirm and enter an administrator password.  See [Opening Slerp on macOS](troubleshooting.md#opening-slerp-on-macos) for details.

The first launch registers the Quick Look extension.  Finder reserves some formats for its own thumbnail providers, including GLB and STL.  These files still open in Slerp.

## Linux

Download the `slerp` package for the distribution and processor.  The separate [Qt plugin](qt-plugin.md) adds support to Gwenview and Dolphin's Information panel.  It is optional for file manager thumbnails.

| Distribution | Intel or AMD 64-bit | ARM 64-bit |
|---|---|---|
| Debian 12+, Ubuntu 22.04+ | `_amd64.deb` | `_arm64.deb` |
| Fedora | `.x86_64.rpm` | `.aarch64.rpm` |
| Arch Linux | `-x86_64.pkg.tar.zst` | Use the tar archive |
| Other distributions | `-linux-x86_64.tar.gz` | `-linux-aarch64.tar.gz` |

Run the matching command in the download folder.  These examples use the x86_64 packages from [version 0.2.3](https://github.com/eric-frost/slerp/releases/tag/v0.2.3).  Substitute the downloaded filename for other versions or processors.

**Debian and Ubuntu**

```sh
sudo apt install ./slerp_0.2.3-1_amd64.deb
```

**Fedora**

```sh
sudo dnf install ./slerp-0.2.3-1.x86_64.rpm
```

**Arch Linux**

```sh
sudo pacman -U ./slerp-0.2.3-1-x86_64.pkg.tar.zst
```

**Other distributions**

Extract the tar archive.  In the extracted folder, run `sudo ./install.sh` to install under `/usr/local`.  For GNOME Files, use `sudo ./install.sh --prefix /usr` so the thumbnail service can access the program.  Install the Vulkan loader (`libvulkan1` or `vulkan-loader`) and a Vulkan driver.  Mesa's software driver can render 3D thumbnails without a GPU.

### Dolphin

Run this command once per user, then restart Dolphin.  Repeat after an update that adds formats.

```sh
slerp associate --apply
```

GNOME Files, Nemo, Caja, Thunar and PCManFM-Qt normally detect the thumbnailer automatically.

## First model

1. Download [RobotExpressive.glb](https://raw.githubusercontent.com/mrdoob/three.js/r180/examples/models/gltf/RobotExpressive/RobotExpressive.glb) (~500 KB).  Open it in Slerp.  Finder on macOS shows a generic icon for GLB files.  To check Finder thumbnails, download [Samba Dancing.fbx](https://raw.githubusercontent.com/mrdoob/three.js/r180/examples/models/fbx/Samba%20Dancing.fbx) (~3.7 MB).
2. Drag the model to rotate it.  Scroll to zoom.  Press **Home** to reset the view.
3. In **Controls > Animation > Clips**, select **Dance**.  The robot starts dancing.  Press **Space** to pause or resume.
4. Expand **Morph Targets** and adjust **Angry** or **Surprised** to change the expression.

![RobotExpressive with Dance selected in the animation controls](images/viewer-animation.webp)

The sample is by Quaternius, with edits by Don McCurdy.  See [image credits](../site/img/CREDITS.md).

[Viewer guide](viewer.md) | [Troubleshooting](troubleshooting.md) | [Updates and removal](platforms.md#updates-and-removal) | [README](../README.md)
