# chiffon_renderer_d3d11

The Direct3D 11 renderer for [Chiffon](https://chiffon.rs) draws scenes for the
[Windows backend](https://crates.io/crates/chiffon_platform_windows). It manages
graphics devices, textures and the atlas used to draw sprites.

Windows applications get this renderer through
[chiffon_platform](https://crates.io/crates/chiffon_platform). No separate renderer
dependency is needed.

[API reference](https://docs.rs/chiffon_renderer_d3d11)
