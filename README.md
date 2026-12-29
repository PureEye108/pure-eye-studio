# Pure Raw

Shows many photos quickly and develops RAW photos, with an AI on your own computer. Written in Rust.

It is [Pure View with Ai](https://github.com/PureEye108/pure-view-with-ai) 1.2.0 plus a RAW editor (`src/develop`, joined in `src/ui/raw.rs`). The RAW panel follows the one of [PhotoCraft](https://github.com/storytold/photocraft).

Build: see BUILD.md. Test with real photos: `pure-raw --selftest report.txt PHOTOS` runs three rounds.

## 1.1.0

Four steps: Photos, Choose (`src/ui/choose.rs`), Develop RAW (`src/develop`), Detail editing (`src/retouch`, `src/ui/retouch.rs`). Layers are kept in `name.NEF.layers`; `retouch/psd.rs` writes Photoshop files.

## 1.2.0

The AI panel stands at the right in all steps (`src/ui/chat.rs`, `src/ui/helper.rs`): model, suggestions that are done with one click, talk, news in the language of the program. AI noise removal (`src/develop/clean.rs`): `models/noise-strong.onnx` and `models/noise-fine.onnx`, for the whole photo, the background or the subject. `pure-raw --clean PHOTOS` measures both.
