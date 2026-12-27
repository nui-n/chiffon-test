# chiffon_platform_windows

The Windows backend for [Chiffon](https://chiffon.rs) manages Win32 windows,
input, the clipboard and native dialogs. It uses DirectWrite for text and
[chiffon_renderer_d3d11](https://crates.io/crates/chiffon_renderer_d3d11) for drawing.

Applications normally use [chiffon_platform](https://crates.io/crates/chiffon_platform),
which enables Direct3D 11 and the Windows application manifest.

[Getting started](https://chiffon.rs/get-started) · [API reference](https://docs.rs/chiffon_platform_windows)
