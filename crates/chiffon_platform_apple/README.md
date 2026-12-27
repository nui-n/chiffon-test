# chiffon_platform_apple

The macOS backends for Chiffon share this crate's text rendering, task dispatch and system services,
including Keychain access and display timing. Metal rendering lives in
`chiffon_renderer_metal`.

Applications normally use `chiffon_platform`, which selects the appropriate Apple backend for the target.

[API reference](https://docs.rs/chiffon_platform_apple)
