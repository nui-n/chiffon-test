# chiffon_platform_web

The WebAssembly backend for Chiffon runs one top-level window
in a browser canvas. It prefers WebGPU and falls back to WebGL2.

Use [chiffon_platform](https://crates.io/crates/chiffon_platform) for `web_init` and
`application`. To request a specific graphics backend, use
`application_with_web_backend` with a `WebBackendPreference`.

[Browser example](https://github.com/fractal-arts/chiffon/tree/main/crates/chiffon_platform_web/examples/hello_web) · [API reference](https://docs.rs/chiffon_platform_web)
