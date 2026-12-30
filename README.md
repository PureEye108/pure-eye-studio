<p align="center"><img src="docs/img/icon.png" width="130" alt=""></p>
<h1 align="center">Pure Eye Studio</h1>
<p align="center">Look at your photos, choose the best ones, develop the RAW files and finish the details. One free program, with an AI on your own computer.<br><a href="https://github.com/PureEye108/pure-eye-studio/releases/latest"><b>Download for Windows</b></a> · <a href="https://pureeye.art/software/pure-eye-studio">Web page and videos</a> · <a href="README.vi.md">Tiếng Việt</a></p>

![A barn owl in the RAW editor of Pure Eye Studio](docs/img/en-raw.webp)

## Four steps

1. **Photos.** Quick viewer for whole folders. It names the birds in your photos and says *sure* or *perhaps*. Stars, colours, keywords, map, search.
2. **Choose.** Every bird close up, with one word: *sharp*, *a little soft* or *blurred*. Photos of one burst stand together, and one click marks the best of every series.
3. **Develop RAW.** Light, colour, curve, single colours, lens, crop, straighten, looks. Masks that find the subject, the background or the sky. AI noise removal for the whole photo, only the background or only the subject.
4. **Detail editing.** Layers, masks, selections, brushes, healing, clone, text, filters. Saves Photoshop files (`.psd`) with layers.

![Choosing the best photos](docs/img/en-choose.webp)

![The same place at ISO 10,000, before and after the AI noise removal](docs/img/en-noise.webp)

![Layers in the detail editor](docs/img/en-detail.webp)

## The AI helper

A panel at the right side in every step (F8 hides it). It shows what it can do here; click a suggestion and it is done. Or write a wish, such as *a bit brighter, with more colour*. Choose the model at the top. If there is no AI on your computer, one click gets [Ollama](https://ollama.com) and a model that fits (about 3 to 7 GB) into the folder of the program. The AI is free and runs on your computer. The same panel has news about birds in your language.

## Install

Windows 10 or 11, 64 bit, 8 GB of memory; a graphics card makes the AI parts much quicker.

1. Download the zip. **Unpack the whole folder**, and keep everything in it together.
2. Open *Pure Eye Studio*. Three RAW photos to try are inside (*Help → Sample photos to try*).

The program is not signed yet. *Windows SmartScreen* may show a blue window: *More info*, then *Run anyway*. On some new computers *Smart App Control* blocks every program without a signature, and there is no button to allow just one. We are working on a signed version. Please do not switch off the protection of your computer only for this program.

## Good to know

- RAW files are never changed. Your work is written into small files beside the photo.
- The first noise removal of a photo takes about ten seconds with a good graphics card, and some minutes without one. After that the result is kept.
- Masks of the sky can leave a pale edge around thin branches. Lower the strength or use another mask there.
- English and Vietnamese are written by hand. Other languages are translated by a computer, and newer parts are still in English.
- Windows only for now.

## Privacy

Photos stay on your computer. Only if you say yes, corrections of bird names (a small cut-out of the bird, the names, country and month) and error texts are sent to the maker. [What is sent, and what is not](https://birdnames.pureeye.art/privacy).

## Build it yourself

See [BUILD.md](BUILD.md). It is written in Rust. `pure-eye-studio --selftest report.txt PHOTOS` runs three rounds with your own photos.

## Licence

The source code is under the [MIT licence](LICENSE). The AI models are separate files with their own licences: BirdTrace is CC BY-NC 4.0, so **the download with its bird models may not be used to earn money**; OSEA and one noise model are GPL-3.0. See [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md). The controls of the RAW panel follow [PhotoCraft](https://github.com/storytold/photocraft); the code was written new.

The photos on this page and the three sample RAW photos are © Phùng Quang Hưng. The samples are for trying the program; please ask before you publish them.

Made by Phùng Quang Hưng, wildlife photographer in Đà Nẵng, Vietnam. [pureeye.art](https://pureeye.art)
