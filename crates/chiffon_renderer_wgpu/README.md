# chiffon_renderer_wgpu

This renderer draws [Chiffon](https://chiffon.rs) scenes with [wgpu](https://wgpu.rs/).
The Linux and browser backends use it to render windows and canvases.
The `headless-renderer` feature also supports drawing to an offscreen texture
on native targets.

Applications normally use [chiffon_platform](https://crates.io/crates/chiffon_platform)
to select a backend rather than constructing the renderer directly.

[API reference](https://docs.rs/chiffon_renderer_wgpu)
