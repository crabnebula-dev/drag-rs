---
"drag": patch
---

Fix drops on Linux that report `Dropped` but deliver nothing: the GTK backend disconnected the drag's signal handlers at `drop-performed`, before the target had asked for the data, so `drag-data-get` was never answered. Cleanup and the callback now wait for `drag-end`. File URIs are also percent-encoded, so a path with a non-ASCII character no longer leaves the drag carrying no files.
