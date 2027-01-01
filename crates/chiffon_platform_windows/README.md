# chiffon_platform_windows

The Windows backend for Chiffon manages Win32 windows, input, the clipboard and native dialogs.
It uses DirectWrite for text and `chiffon_renderer_d3d11` for drawing.

Applications normally use `chiffon_platform`,
which enables Direct3D 11 and the Windows application manifest.
