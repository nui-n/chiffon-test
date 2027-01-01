# chiffon_renderer_d3d11

The Direct3D 11 renderer for Chiffon draws scenes for the Windows backend.
It manages graphics devices, textures and the atlas used to draw sprites.

Windows applications get this renderer through `chiffon_platform`.
No separate renderer dependency is needed.
