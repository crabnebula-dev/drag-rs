# Changelog

## [2.2.0]

- [`27a96eb`](https://github.com/crabnebula-dev/drag-rs/commit/27a96ebe53cc60e1717c0e5f1e4c8f73133f30c9) ([#110](https://github.com/crabnebula-dev/drag-rs/pull/110) by [@idominikosgr](https://github.com/crabnebula-dev/drag-rs/../../idominikosgr)) Update to gtk 0.19 and Tauri 2.13. Tauri 2.13 (tao 0.38, wry 0.58) is built on gtk-rs 0.19, and `gtk-sys` allows only one version per build, so the gtk 0.18 dependency prevented using these crates with Tauri 2.13. On Linux, `drag::start_drag` now takes a gtk 0.19 `gtk::ApplicationWindow`.

### Dependencies

- Upgraded to `drag@2.2.0`

## \[2.1.1]

- [`542e030`](https://github.com/crabnebula-dev/drag-rs/commit/542e030b7c0e0cc8e74e1501bf82edbefe02349a) ([#81](https://github.com/crabnebula-dev/drag-rs/pull/81) by [@lucasfernog-crabnebula](https://github.com/crabnebula-dev/drag-rs/../../lucasfernog-crabnebula)) Do not enable tauri default features.
- [`d84fa66`](https://github.com/crabnebula-dev/drag-rs/commit/d84fa66f97f6f6d5dbf01c280c9408a3649a2124) ([#83](https://github.com/crabnebula-dev/drag-rs/pull/83) by [@lucasfernog-crabnebula](https://github.com/crabnebula-dev/drag-rs/../../lucasfernog-crabnebula)) Support multi-webview setups.
- [`1585483`](https://github.com/crabnebula-dev/drag-rs/commit/15854834ee1d77ae8c0b2078d66e807ad22675b5) ([#75](https://github.com/crabnebula-dev/drag-rs/pull/75) by [@Cristian-Vogel](https://github.com/crabnebula-dev/drag-rs/../../Cristian-Vogel)) Migrated from `objc` to `objc2`. **Breaking Change:** Removed macOS-specific `impl objc::Encode for DragMode` implementation.

### Dependencies

- Upgraded to `drag@2.1.1`

## \[2.1.0]

- [`229aa3e`](https://github.com/crabnebula-dev/drag-rs/commit/229aa3e26c85c31074abd3b4a4538b2ec65eb094) Added `mode` drag option to either copy or move a file.

### Dependencies

- Upgraded to `drag@2.1.0`

## \[2.0.0]

- [`244887f`](https://github.com/crabnebula-dev/drag-rs/commit/244887fa36b12ac615919b9d2d149edca3d1f1c7) Update to tauri v2.

### Dependencies

- Upgraded to `drag@2.0.0`

## \[0.3.1]

- [`6698e65`](https://github.com/crabnebula-dev/drag-rs/commit/6698e655215e649d8a40d4c8d6d328ca595ce2d8) Target ES2019 for macOS 10.14 compatibility.

## \[0.3.0]

- [`dd3f087`](https://github.com/crabnebula-dev/drag-rs/commit/dd3f0873ae2406968d412d9dfdc1c79a5ed5533e)([#25](https://github.com/crabnebula-dev/drag-rs/pull/25)) Changed the onEvent callback payload from `DragResult` to `{ result: DragResult, cursorPos: CursorPosition }`.

### Dependencies

- Upgraded to `drag@0.4.0`

## \[0.2.0]

- [`1449076`](https://github.com/crabnebula-dev/drag-rs/commit/14490764de8ff50969a3f2299d204e44e091752e) The `startDrag` function now takes an argument for a callback function for the operation result (either `Dragged` or `Cancelled`).
- [`f58ed78`](https://github.com/crabnebula-dev/drag-rs/commit/f58ed7838abe1fe5b23c4e3aa92df28e77564345) The `startDrag` function can now be used to drag arbitrary data strings on macOS (e.g. Final Cut Pro XMLs).

### Dependencies

- Upgraded to `drag@0.3.0`

## \[0.1.0]

- [`644cfa2`](https://github.com/crabnebula-dev/drag-rs/commit/644cfa28b09bee9c3de396bdcc1dc801a26d65bc) Initial release.
