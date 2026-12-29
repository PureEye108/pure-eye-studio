# Pure Raw

Shows many photos quickly and develops RAW photos, with an AI on your own computer. Written in Rust.

It is [Pure View with Ai](https://github.com/PureEye108/pure-view-with-ai) 1.2.0 plus a RAW editor (`src/develop`, joined in `src/ui/raw.rs`). The RAW panel follows the one of [PhotoCraft](https://github.com/storytold/photocraft).

Build: see BUILD.md. Test with real photos: `pure-raw --selftest report.txt PHOTOS` runs three rounds.

## 1.1.0

Four steps: Photos, Choose (`src/ui/choose.rs`), Develop RAW (`src/develop`), Detail editing (`src/retouch`, `src/ui/retouch.rs`). Layers are kept in `name.NEF.layers`; `retouch/psd.rs` writes Photoshop files.
