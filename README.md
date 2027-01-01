<p align="center"><img src="docs/img/icon.png" width="130" alt=""></p>
<h1 align="center">Pure Eye Studio</h1>
<p align="center">Look at your photos, choose the best ones, develop the RAW files and finish the details. One free program, with an AI on your own computer.<br><a href="https://github.com/PureEye108/pure-eye-studio/releases/latest"><b>Download for Windows, Mac and Linux</b></a> · <a href="#pure-eye-viewer">The small one: Pure Eye Viewer</a> · <a href="https://pureeye.art/software/pure-eye-studio">Web page and videos</a> · <a href="README.vi.md">Tiếng Việt</a></p>

![A long-tailed shrike in the RAW editor of Pure Eye Studio](docs/img/en-raw.webp)

## Download

| | Pure Eye Studio | Pure Eye Viewer |
|---|---|---|
| Windows 10, 11 | [Download](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.7.0/Pure-Eye-Studio-1.7.0-windows-x64.zip) | [Download](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.7.0/Pure-Eye-Viewer-1.7.0-windows-x64.zip) |
| Mac, Apple chip (M1 and later) | [Download](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.7.0/Pure-Eye-Studio-1.7.0-mac-apple.zip) | [Download](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.7.0/Pure-Eye-Viewer-1.7.0-mac-apple.zip) |
| Mac, Intel | [Download](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.7.0/Pure-Eye-Studio-1.7.0-mac-intel.zip) | [Download](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.7.0/Pure-Eye-Viewer-1.7.0-mac-intel.zip) |
| Linux, PC (x64) | [Download](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.7.0/Pure-Eye-Studio-1.7.0-linux-x64.tar.gz) | [Download](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.7.0/Pure-Eye-Viewer-1.7.0-linux-x64.tar.gz) |
| Linux, ARM (arm64) | [Download](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.7.0/Pure-Eye-Studio-1.7.0-linux-arm64.tar.gz) | [Download](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.7.0/Pure-Eye-Viewer-1.7.0-linux-arm64.tar.gz) |

**Windows:** unpack the whole folder, open the program. **Mac:** open the zip, move the app to *Applications*; the first time click it with the right button and choose *Open* (if the Mac still refuses: *System Settings → Privacy & Security → Open Anyway*). **Linux:** unpack, start `pure-eye-studio`; `add-to-menu.sh` puts it into your menu.

## Five steps

1. **Photos.** Quick viewer for whole folders. It names the birds in your photos and says *sure* or *perhaps*. Stars, colours, keywords, search. Videos play too, also RAW videos.
2. **Choose.** Every bird close up, with one word: *sharp*, *a little soft* or *blurred*. Photos of one burst lie in one folder, and a star means *chosen*. Tools for people too: eyes, faces, similar poses.
3. **Develop RAW.** Light, colour, curve, single colours, lens, crop, straighten, looks, and 50 film styles. Masks that find the subject, the background or the sky. AI noise removal for the whole photo, only the background or only the subject. Portraits: skin, wrinkles, 22 make-up looks, shape, for one face or all. Remove things with AI, twelve kinds of light and weather, presets from Lightroom (.xmp, .lrtemplate) and colour tables (.cube). Export up to 4 times larger with AI.
4. **Detail editing.** A full editor is built in, with menus, tools, layers and masks as you know them from Photoshop. It is made from the open code of [PhotoCraft](https://github.com/storytold/photocraft). Your photo opens with 16 bit, the layers stay in a `.psd` file, and the result shows in every step. For small jobs there are *Quick repairs*.
5. **Map.** All photos that have a place, on a map that also works without the internet.

![Choosing the best photos](docs/img/en-choose.webp)

![The same place at ISO 10,000, before and after the AI noise removal](docs/img/en-noise.webp)

![The full editor inside step 4](docs/img/en-detail.webp)

## The AI helper

A panel at the right side in every step (F8 hides it). It shows what it can do here; click a suggestion and it is done. Or write a wish, such as *a bit brighter, with more colour*. Choose the model at the top. If there is no AI on your computer, one click gets [Ollama](https://ollama.com) and a model that fits (about 3 to 7 GB) into the folder of the program. The AI is free and runs on your computer. The same panel has news about birds in your language.

## Pure Eye Viewer

![Pure Eye Viewer](docs/img/en-viewer.webp)

The small sister, for people who only want to look at photos. It opens folders at once, RAW files too, names the birds without the internet, compares photos, gives stars, plays videos. No chat, no editor. Names of other animals are an extra download inside the program. [Download](https://github.com/PureEye108/pure-eye-studio/releases/latest): the file that starts with *Pure-Eye-Viewer*.

| | Pure Eye Viewer | Pure Eye Studio |
|---|---|---|
| Look, compare, stars, search, videos | yes | yes |
| Names of birds, offline | yes | yes |
| Choose the sharpest of a series | | yes |
| Develop RAW, 50 film styles, AI noise removal | | yes |
| Full editor with layers | | yes |
| Photo map | yes | yes |
| AI helper | | yes |

## Install

Windows 10 or 11, 64 bit, 8 GB of memory; a graphics card makes the AI parts much quicker.

1. Download the zip: *Pure-Eye-Studio* is the complete program, *Pure-Eye-Viewer* the small one. **Unpack the whole folder**, and keep everything in it together.
2. Open *Pure Eye Studio*. Three RAW photos to try are inside (*Help → Sample photos to try*).

The program is not signed yet. *Windows SmartScreen* may show a blue window: *More info*, then *Run anyway*. On some new computers *Smart App Control* blocks every program without a signature, and there is no button to allow just one. We are working on a signed version. Please do not switch off the protection of your computer only for this program.

## Good to know

- RAW files are never changed. Your work is written into small files beside the photo.
- The first noise removal of a photo takes about ten seconds with a good graphics card, and some minutes without one. After that the result is kept.
- Masks of the sky can leave a pale edge around thin branches. Lower the strength or use another mask there.
- English and Vietnamese are written by hand. Other languages are translated by a computer, and newer parts are still in English.
- The menus of the full editor in step 4 speak English and other languages, but not Vietnamese yet.
- Tested on real Windows computers. The Mac and Linux versions passed the same automatic tests on GitHub, but nobody has worked with them for long yet. No version for phones.

## Privacy

Photos stay on your computer. Only if you say yes, corrections of bird names (a small cut-out of the bird, the names, country and month) and error texts are sent to the maker. [What is sent, and what is not](https://birdnames.pureeye.art/privacy).

## Build it yourself

See [BUILD.md](BUILD.md). It is written in Rust. `pure-eye-studio --selftest report.txt PHOTOS` runs three rounds with your own photos.

## Licence

The source code is under the [MIT licence](LICENSE). The AI models are separate files with their own licences: BirdTrace is CC BY-NC 4.0, so **the download with its bird models may not be used to earn money**; OSEA and one noise model are GPL-3.0. See [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md). The full editor in step 4 is built from the source code of [PhotoCraft](https://github.com/storytold/photocraft) (MIT or Apache-2.0) with changes that are in the folder [details](details). Pure Eye Studio is not made or supported by the makers of PhotoCraft.

The photos on this page and the three sample RAW photos are © Phùng Quang Hưng. The samples are for trying the program; please ask before you publish them.

Made by Phùng Quang Hưng, wildlife photographer in Đà Nẵng, Vietnam. [pureeye.art](https://pureeye.art)
