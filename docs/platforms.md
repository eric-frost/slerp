# Windows and macOS integration

[Standard installation](getting-started.md) | [Troubleshooting](troubleshooting.md) | [Building from source](building.md)

## Windows installer

The installer places Slerp in `%LOCALAPPDATA%\Programs\Slerp`.  It adds a Start menu shortcut, registers Explorer thumbnails and adds Slerp to **Open with** for the current user.  The installer and uninstaller accept `/VERYSILENT` for unattended use.

## Windows ZIP

1. Download [Slerp-windows-x64.zip](https://github.com/eric-frost/slerp/releases/latest/download/Slerp-windows-x64.zip).  Extract the files into a permanent folder.
2. Open PowerShell in that folder and run `.\slerp.exe register`.  No administrator rights are required.
3. Refresh Explorer with **F5**.  Register again if the folder moves.

Keep these three files together.

| File | Purpose |
|---|---|
| `slerp.exe` | Viewer and command line |
| `slerpw.exe` | Opens the viewer without a console window |
| `slerp_shell.dll` | Explorer thumbnail handler |

Explorer sends the file path to a helper process.  The helper can read related files, such as the images referenced by a model.  It exits after two idle minutes by default.  **Alt+P** opens the preview pane.

## Finder

Open Slerp once to register the Quick Look thumbnail extension.  Finder can then request thumbnails for files such as FBX, VRM, MagicaVoxel, KTX2 and Quake maps.

macOS reserves glTF, GLB, OBJ, STL, PLY, COLLADA, USD, KTX, ASTC, DDS, Radiance HDR and PNG for its own thumbnail providers.  The Slerp extension cannot replace those providers.  Quick Look also limits the extension to the selected file, so external textures may be missing from a preview.

Use **Get Info > Open with** to choose an application for a file type.  **System Settings > General > Login Items & Extensions > Quick Look** controls the thumbnail extension.

## Updates and removal

Run `slerp associate --reset` before removal to [restore previous file associations](settings.md#restoring-previous-settings).  Use the [executable path](command-line.md#executable) for the platform.

| Installation | Update | Remove |
|---|---|---|
| Windows installer | Run the new installer.  Sign out and back in if Explorer retains the old handler. | Open **Settings > Apps**, select Slerp and choose **Uninstall**. |
| Windows ZIP | Run `.\slerp.exe unregister`.  Restart Explorer, replace the files and register again. | Run `.\slerp.exe unregister` before deleting the folder. |
| macOS disk image | Quit Slerp.  Replace the app in **Applications** and open it once. | Move Slerp from **Applications** to the Trash. |
| Linux packages | Install the updated packages.  Repeat the [Dolphin setup](getting-started.md#dolphin) for new formats. | Remove `slerp` and the optional `slerp-qt-plugin` with the package manager. |
| Linux tar archive | Run the new installer with the original prefix. | Run `sudo ./install.sh --uninstall` from the extracted archive.  Include `--prefix /usr` if used at installation. |

On macOS, removing the app leaves its settings in `~/Library/Application Support/Slerp` and the extension's data in `~/Library/Containers/com.slerp3d.Slerp.Thumbnails`.

[README](../README.md)
