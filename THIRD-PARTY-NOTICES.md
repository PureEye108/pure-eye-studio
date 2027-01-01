# Other people's work in Pure Eye Studio

The source code of Pure Eye Studio is under the MIT licence. It was written new in Rust. No code was taken from FastStone Image Viewer (closed source), nor from Diffractor, nomacs, digiKam, ImageGlass or PicView; they were looked at for ideas on what a good viewer should do.

| Part | What for | Licence |
|---|---|---|
| [LibRaw](https://www.libraw.org) (in `vendor/LibRaw`, commit in `COMMIT.txt`, unchanged) | camera RAW files, also Nikon High Efficiency | LGPL 2.1 or CDDL 1.0 |
| [libjpeg-turbo](https://libjpeg-turbo.org) | JPEG | BSD and IJG |
| [heifer](https://crates.io/crates/heifer) | HEIC and AVIF | MIT or Apache-2.0 |
| [jxl-oxide](https://github.com/tirr-c/jxl-oxide) | JPEG XL | MIT or Apache-2.0 |
| [image](https://github.com/image-rs/image), [psd](https://crates.io/crates/psd), [resvg](https://github.com/linebender/resvg), [libwebp](https://chromium.googlesource.com/webm/libwebp) | other formats | MIT, Apache-2.0, BSD |
| [moxcms](https://crates.io/crates/moxcms) | colour profiles | BSD-3-Clause or Apache-2.0 |
| [egui](https://github.com/emilk/egui) | the window | MIT or Apache-2.0 |
| [ed25519-dalek](https://github.com/dalek-cryptography/curve25519-dalek) | checking the signature of an update | BSD-3-Clause |
| [SQLite](https://sqlite.org) | saved thumbnails | public domain |
| [rodio](https://github.com/RustAudio/rodio), [Symphonia](https://github.com/pdeljanov/Symphonia) and others | music in the slide show | MIT, Apache-2.0, MPL-2.0 |
| [YOLOX-s](https://github.com/Megvii-BaseDetection/YOLOX) by Megvii (`assets/subjects.onnx`, stored with 16 bits), trained on the COCO pictures | finding birds, animals and people | Apache-2.0 |
| [YuNet](https://huggingface.co/opencv/face_detection_yunet) (`assets/faces.onnx`, stored with 16 bits) | finding faces | MIT |
| [SFace](https://huggingface.co/opencv/face_recognition_sface) (`assets/people.onnx`, stored with 16 bits) | telling people apart | Apache-2.0 |
| [MediaPipe Face Landmarker](https://ai.google.dev/edge/mediapipe/solutions/vision/face_landmarker) by Google (`assets/mesh.onnx`, ONNX version from [yakhyo/mediapipe-face-mesh-onnx](https://github.com/yakhyo/mediapipe-face-mesh-onnx), stored with 16 bits) | eyes, lips, teeth, open eyes, smile | Apache-2.0 |
| [MediaPipe Selfie Multiclass](https://ai.google.dev/edge/mediapipe/solutions/vision/image_segmenter) by Google (`assets/person.onnx`, ONNX version from [FreeHugsForRobots/ps-skin-seg](https://huggingface.co/FreeHugsForRobots/ps-skin-seg), changed: one setting of its resize steps) | skin, hair, clothes | Apache-2.0 |
| [ISNet](https://github.com/xuebinqin/DIS) by X. Qin and others (`models/subject-large.onnx`, ONNX version from [rembg](https://github.com/danielgatis/rembg), stored with 16 bits) | cutting out the subject | Apache-2.0 |
| [Depth Anything V2 Small](https://github.com/DepthAnything/Depth-Anything-V2) (`models/depth.onnx`, ONNX version from [onnx-community](https://huggingface.co/onnx-community/depth-anything-v2-small)) | distances, for the blurred background | Apache-2.0 (Small only) |
| [DINOv2 Small](https://huggingface.co/facebook/dinov2-small) by Meta (`models/likeness.onnx`, ONNX version from [onnx-community](https://huggingface.co/onnx-community/dinov2-small)) | photos that look alike | Apache-2.0 |
| [DeepSharpen](https://github.com/rymuelle/RawForge) by R. Mueller (`models/sharp-bird.onnx`, ONNX version from [rawlab-models](https://huggingface.co/AyedaOk/rawlab-models), changed: 32-bit input and output) | repairing a little blur | MIT |
| [BiRefNet Lite](https://github.com/ZhengPeng7/BiRefNet) (not included; downloaded when wanted, from [onnx-community](https://huggingface.co/onnx-community/BiRefNet_lite-ONNX)) | cutting out, finest | MIT |
| [MediaPipe Pose](https://ai.google.dev/edge/mediapipe/solutions/vision/pose_landmarker) by Google (`assets/pose.onnx`, ONNX version from the [OpenCV Zoo](https://github.com/opencv/opencv_zoo), unchanged) | shoulders, hips and legs of people | Apache-2.0 |
| [LaMa](https://github.com/advimman/lama) by R. Suvorov and others (`models/remove.onnx`, ONNX version from the [OpenCV Zoo](https://github.com/opencv/opencv_zoo), unchanged) | taking things out of a photo | Apache-2.0 |
| [Bringing Old Photos Back to Life](https://github.com/microsoft/Bringing-Old-Photos-Back-to-Life) by Z. Wan and others, Microsoft (not included; downloaded when wanted, ONNX version of its scratch finder from [visionnostic](https://huggingface.co/visionnostic/old-photo-scratch-detection)) | finding scratches in old photos | MIT |
| [DDColor tiny](https://github.com/piddnad/DDColor) by X. Kang and others (not included; downloaded when wanted, ONNX version from [Tbs4y](https://huggingface.co/Tbs4y/DDColor)) | colours for black and white photos | Apache-2.0 |
| [Real-ESRGAN general x4 v3](https://github.com/xinntao/Real-ESRGAN) by X. Wang and others (`models/enlarge.onnx`, both published versions mixed half and half and turned into ONNX) | larger pictures | BSD-3-Clause (`licenses/Real-ESRGAN-BSD.txt`) |
| [U²-Net, small version](https://github.com/xuebinqin/U-2-Net) (`assets/shape.onnx`, from the rembg project, stored with 16 bits) | the exact shape of the subject | Apache-2.0 |
| [IS-Net](https://github.com/xuebinqin/DIS) (not inside; downloaded only when the user asks) | the same, finer | Apache-2.0 |
| [PhotoCraft](https://github.com/storytold/photocraft) and [craft-libs](https://github.com/storytold/craft-libs), Copyright (c) 2026 ArtCraft Team and the PhotoCraft contributors (`pure_eye_details.dll`; changed: it works without a window of its own, has no updates or links, and does not carry the name PhotoCraft; the changes are in `details/`). Its licence texts and the list of the parts inside it are in `licences/detail-editor.txt` | the full detail editor of step 4 | MIT or Apache-2.0 |
| [PhotoCraft](https://github.com/storytold/photocraft) and [craft-libs](https://github.com/storytold/craft-libs), Copyright (c) 2026 ArtCraft Team and the PhotoCraft contributors | the order and the set of controls of the RAW panel were learned from theirs; the code here was written new | MIT or Apache-2.0 |
| [tract](https://github.com/sonos/tract) | runs that network | MIT or Apache-2.0 |
| [Phosphor Icons](https://phosphoricons.com) | icons | MIT |
| [Be Vietnam Pro](https://github.com/bettergui/BeVietnamPro) | font | SIL OFL 1.1 |

The colour space OKLab is by Björn Ottosson (public domain).

## Map and films (in both downloads)

| Part | What for | Licence |
|---|---|---|
| [Memory Film Studio](https://github.com/PureEye108/memory-film-studio) 2.1.0 (in `src/film`, `assets/film`) | films, map, list of places | MIT, same maker |
| [FFmpeg](https://ffmpeg.org) (`film/tools`, a separate program, unchanged "gpl" build of [BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds)) | reading and writing video | GPL v3, `licenses/FFmpeg-GPLv3.txt`; source: [FFmpeg](https://github.com/FFmpeg/FFmpeg). You may put another build in its place |
| Music (`film/music`) | films | CC0 |
| [Natural Earth](https://www.naturalearthdata.com), [world-atlas](https://github.com/topojson/world-atlas) | countries, lakes, rivers, provinces | public domain; ISC, Michael Bostock |
| [GeoNames](https://www.geonames.org) | names and positions of places (shortened, some Vietnamese names corrected and added) | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) |
| [Dancing Script](https://github.com/googlefonts/DancingScript), [Playfair Display](https://github.com/clauseggers/Playfair) | fonts in films | SIL OFL 1.1 |

## Bird models and data (only in the download with AI; separate files in `models/`, each with its own licence)

| File | What | Licence |
|---|---|---|
| `birdtrace.onnx` | [BirdTrace](https://huggingface.co/warden123/BirdTrace-FastViT-MA36-10K), turned into 8 bit | CC BY-NC 4.0: not for earning money |
| `osea.onnx` | [OSEA](https://github.com/sun-jiao/osea) by Sun Jiao, turned into 8 bit | GPL-3.0 (`licenses/GPL-3.0.txt`), changes and scripts: `research/README.md` |
| `bioclip.bin`, `bioclip-*.onnx`, `bioclip-names.bin` | [BioCLIP 2.5](https://huggingface.co/imageomics) by the Imageomics Institute, turned into 8 bit | MIT |
| `finder.onnx` | [YOLOX-s](https://github.com/Megvii-BaseDetection/YOLOX) by Megvii | Apache-2.0 |
| `noise-strong.onnx` | Okeinla 1.2 Linear, a [NAFNet](https://github.com/megvii-research/NAFNet) (MIT), unchanged from [rawlab-models](https://huggingface.co/AyedaOk/rawlab-models) | GPL-3.0 (`licenses/GPL-3.0.txt`) |
| `noise-fine.onnx` | TreeNet Denoise Heavy from RawForge, from [rawlab-models](https://huggingface.co/AyedaOk/rawlab-models), changed to parts of 512 pixels and ordinary numbers in and out | MIT |
| `birds.dat` | names: [AviList 2026](https://www.avilist.org) (CC BY 4.0), Wikidata (CC0), Vietnamese names (with a star: translated automatically); places and months: counts from [GBIF](https://www.gbif.org); example photos from [iNaturalist](https://www.inaturalist.org), CC0, CC BY and CC BY-SA, cut out and made smaller, with the photographer and licence under every photo in the program | as named; photos under CC BY-SA stay under CC BY-SA |
| `languages/*.txt` | translated with [MADLAD-400](https://huggingface.co/google/madlad400-3b-mt) | Apache-2.0 |
| `assets/status.gz` | how endangered birds and animals are (category of the IUCN Red List), as Wikidata had it on 1 January 2027 | CC0 |
| `languages/*.names` | Wikidata (CC0) and iNaturalist | as named |

[ONNX Runtime](https://github.com/microsoft/onnxruntime) (MIT) and [DirectML](https://www.nuget.org/packages/Microsoft.AI.DirectML) (Microsoft licence, may be shipped with programs) run the models. The program can download [Ollama](https://ollama.com) (MIT) from its page on GitHub and a model (Qwen 3.5 by Alibaba or Gemma 4 by Google, both Apache-2.0) from ollama.com when the user asks for it. They are put into the folder `ai` next to the program.

RAW files: [LibRaw](https://www.libraw.org) (LGPL-2.1 or CDDL-1.0), [rawler](https://github.com/dnglab/dnglab) (LGPL-2.1) and the VC-5 decoder of [GoPro GPR](https://github.com/gopro/gpr) (Apache-2.0 or MIT, in `vendor/gpr`).

The news come from [Chim Về](https://chim-ve.pureeye.workers.dev/) and from the feeds of Google News, which may only be read for personal, non-commercial use. The program shows titles and links, nothing is stored on a server.

The complete list with exact versions is in `Cargo.lock`. You can rebuild the app with another version of LibRaw: replace `vendor/LibRaw` and run `cargo build --release`.

The photos on GitHub and the three sample RAW photos in the download are © Phùng Quang Hưng. The samples are for trying the program; ask before you publish them.

**The separate file `animal-names.ppv`** is not a part of the program either. The network and the numbers of the species are [BioCLIP 2](https://huggingface.co/imageomics/bioclip-2) by the Imageomics Institute (MIT), the picture part as an 8-bit ONNX file by Tom Harteveld; the numbers of most species come from [TreeOfLife-200M](https://huggingface.co/datasets/imageomics/TreeOfLife-200M). How often a species is seen in a country and the English names come from [iNaturalist](https://www.inaturalist.org), Vietnamese names from [Wikidata](https://www.wikidata.org) (CC0). The folder `make/animals` of [Pure Photo Viewer](https://github.com/PureEye108/pure-photo-viewer) shows how the file is made.
