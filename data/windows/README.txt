Slerp for Windows
=================

Slerp displays 3D models, textures, game files and images.  It also adds thumbnails to Windows Explorer.

Installer
---------

Run Slerp-Setup-windows-x64.exe.  The installer registers Slerp for the current user.  Open the program from the Start menu or select Open with > Slerp in Explorer.

To uninstall, open Settings > Apps, select Slerp and choose Uninstall.  Settings remain in %APPDATA%\Slerp.

ZIP archive
-----------

1. Extract the archive to a permanent folder.  Keep slerp.exe, slerpw.exe and slerp_shell.dll together.
2. Open PowerShell in that folder and run the following command.

   .\slerp.exe register

   The programs are unsigned.  If Windows displays "Windows protected your PC", select More info and then Run anyway.

3. Press F5 in Explorer to refresh thumbnails.  Register again if the folder moves.

To remove the ZIP installation, run the following command before deleting the folder.

   .\slerp.exe unregister

Explorer may keep the thumbnail handler loaded.  Restart Windows Explorer in Task Manager or sign out and back in before replacing or deleting the files.

File types
----------

Open Settings > File Types in Slerp to choose which files receive thumbnails.  Windows controls the default application for each file type under Settings > Apps > Default apps.

Command line
------------

Run these commands from the installation folder.  Substitute a local model for model.glb.

   .\slerp.exe view model.glb
   .\slerp.exe info model.glb
   .\slerp.exe thumbnail 256 model.glb preview.png
   .\slerp.exe --help

Settings are stored in %APPDATA%\Slerp\config.jsonc.

Documentation
-------------

https://github.com/eric-frost/slerp#documentation
