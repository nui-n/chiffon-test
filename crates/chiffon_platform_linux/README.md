# chiffon_platform_linux

The Linux and FreeBSD backend for Chiffon creates windows,
handles input and draws through `chiffon_renderer_wgpu`.

For applications, enable `wayland`, `x11` or both on
`chiffon_platform` rather than depending
on this crate directly.

The backend also runs headless apps on illumos, without `wayland` or `x11`.
