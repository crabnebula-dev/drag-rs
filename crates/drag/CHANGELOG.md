# Changelog

## [2.2.0]

- [`af41fdd`](https://github.com/crabnebula-dev/drag-rs/commit/af41fddf5661ba26068929f6cb5c7401f0ade0f1) ([#99](https://github.com/crabnebula-dev/drag-rs/pull/99) by [@mwo-dk](https://github.com/crabnebula-dev/drag-rs/../../mwo-dk)) Build on FreeBSD, DragonFly BSD, NetBSD and OpenBSD: the GTK backend, which `Cargo.toml` already pulls in for those targets, is now also selected for them.
- [`93c3b7f`](https://github.com/crabnebula-dev/drag-rs/commit/93c3b7f5bbf9a2ce2a6a0233ea20fc4905125b1f) ([#104](https://github.com/crabnebula-dev/drag-rs/pull/104) by [@armaxri](https://github.com/crabnebula-dev/drag-rs/../../armaxri)) Fix drags never dropping on Linux by passing the mouse button number instead of `GDK_BUTTON1_MASK` to `drag_begin_with_coordinates`.
- [`27a96eb`](https://github.com/crabnebula-dev/drag-rs/commit/27a96ebe53cc60e1717c0e5f1e4c8f73133f30c9) ([#110](https://github.com/crabnebula-dev/drag-rs/pull/110) by [@idominikosgr](https://github.com/crabnebula-dev/drag-rs/../../idominikosgr)) Update to gtk 0.19 and Tauri 2.13. Tauri 2.13 (tao 0.38, wry 0.58) is built on gtk-rs 0.19, and `gtk-sys` allows only one version per build, so the gtk 0.18 dependency prevented using these crates with Tauri 2.13. On Linux, `drag::start_drag` now takes a gtk 0.19 `gtk::ApplicationWindow`.
- [`a50e273`](https://github.com/crabnebula-dev/drag-rs/commit/a50e2730b19596d8fba8e1ef5cb539039a05827a) ([#115](https://github.com/crabnebula-dev/drag-rs/pull/115) by [@heyakyra](https://github.com/crabnebula-dev/drag-rs/../../heyakyra)) Fix drops on Linux that report `Dropped` but deliver nothing: the GTK backend disconnected the drag's signal handlers at `drop-performed`, before the target had asked for the data, so `drag-data-get` was never answered. Cleanup and the callback now wait for `drag-end`. File URIs are also percent-encoded, so a path with a non-ASCII character no longer leaves the drag carrying no files.
- [`9260002`](https://github.com/crabnebula-dev/drag-rs/commit/92600026be0ad511342492df7753f51e7e18d998) ([#116](https://github.com/crabnebula-dev/drag-rs/pull/116) by [@heyakyra](https://github.com/crabnebula-dev/drag-rs/../../heyakyra)) **Breaking Change**: Validate the file paths passed to a drag operation on Windows and return the new `Error::InvalidShellPath` variant instead of failing silently when a path cannot be resolved to a shell item.
- [`fce04ff`](https://github.com/crabnebula-dev/drag-rs/commit/fce04ff309d158182140888aeac47f5e2f57d19b) ([#101](https://github.com/crabnebula-dev/drag-rs/pull/101) by [@heyakyra](https://github.com/crabnebula-dev/drag-rs/../../heyakyra)) Drag files from network shares, from FUSE-backed volumes, from paths over `MAX_PATH` and with reserved names such as `CON` on Windows. Absolute paths are no longer canonicalized: `dunce` keeps the verbatim `\\?\` form for network paths, for paths over `MAX_PATH` and for reserved names, which the shell's namespace parser cannot read, and it fails outright on rclone, Cryptomator and WinFsp volumes. A verbatim path handed in by a caller is converted before it is parsed.

## \[2.1.1]

- [`1585483`](https://github.com/crabnebula-dev/drag-rs/commit/15854834ee1d77ae8c0b2078d66e807ad22675b5) ([#75](https://github.com/crabnebula-dev/drag-rs/pull/75) by [@Cristian-Vogel](https://github.com/crabnebula-dev/drag-rs/../../Cristian-Vogel)) Migrated from `objc` to `objc2`. **Breaking Change:** Removed macOS-specific `impl objc::Encode for DragMode` implementation.
- [`8c88ba0`](https://github.com/crabnebula-dev/drag-rs/commit/8c88ba0084615f2b1e7796d9ff7611b37f5ea31b) ([#65](https://github.com/crabnebula-dev/drag-rs/pull/65) by [@jaspwr](https://github.com/crabnebula-dev/drag-rs/../../jaspwr)) Changed the minimum version of the `raw-window-handle` rust crate from `0.6.2` to `0.6.0`.

## \[2.1.0]

- [`229aa3e`](https://github.com/crabnebula-dev/drag-rs/commit/229aa3e26c85c31074abd3b4a4538b2ec65eb094) Added `mode` option to `drag::Options` to either copy or move a file.
- [`1e7adfd`](https://github.com/crabnebula-dev/drag-rs/commit/1e7adfd9662bc1be6d369f438ee749e908dee02a) Fix crash on macOS systems running Intel or older macOS releases.

## \[2.0.0]

- [`244887f`](https://github.com/crabnebula-dev/drag-rs/commit/244887fa36b12ac615919b9d2d149edca3d1f1c7) Update to tauri v2.

## \[0.4.0]

- [`639e0fd`](https://github.com/crabnebula-dev/drag-rs/commit/639e0fd801109d88007d0aeafe04367cdc251eb7) Added the cursor position of the drop event as the `start_drag` callback closure second argument.
- [`639e0fd`](https://github.com/crabnebula-dev/drag-rs/commit/639e0fd801109d88007d0aeafe04367cdc251eb7) Added `Options` as the last argument of the `start_drag` function.

## \[0.3.0]

- [`f58ed78`](https://github.com/crabnebula-dev/drag-rs/commit/f58ed7838abe1fe5b23c4e3aa92df28e77564345) Added `DragItem::Drag` variant (supported on macOS) to drag a buffer (e.g. Final Cut Pro XMLs).
- [`1449076`](https://github.com/crabnebula-dev/drag-rs/commit/14490764de8ff50969a3f2299d204e44e091752e) The `start_drag` function now takes a closure for the operation result (either `DragResult::Dropped` or `DragResult::Cancelled`).

## \[0.2.0]

- [`644cfa2`](https://github.com/crabnebula-dev/drag-rs/commit/644cfa28b09bee9c3de396bdcc1dc801a26d65bc) Initial release.
