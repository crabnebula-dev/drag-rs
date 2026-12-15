---
"drag": patch
---

Drag files from network shares, from FUSE-backed volumes, from paths over `MAX_PATH` and with reserved names such as `CON` on Windows. Absolute paths are no longer canonicalized: `dunce` keeps the verbatim `\\?\` form for network paths, for paths over `MAX_PATH` and for reserved names, which the shell's namespace parser cannot read, and it fails outright on rclone, Cryptomator and WinFsp volumes. A verbatim path handed in by a caller is converted before it is parsed.
