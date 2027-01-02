<p align="center"><img src="docs/img/icon.png" width="130" alt=""></p>
<h1 align="center">Pure Eye Studio</h1>
<p align="center">Look at your photos, choose the best ones, develop the RAW files and finish the details. One free program, with an AI on your own computer.<br><a href="https://github.com/PureEye108/pure-eye-studio/releases/latest"><b>Download for Windows, Mac and Linux</b></a> · <a href="#pure-eye-viewer">The small one: Pure Eye Viewer</a> · <a href="https://pureeye.art/software/pure-eye-studio">Web page and videos</a> · <a href="README.vi.md">Tiếng Việt</a></p>

![A long-tailed shrike in the RAW editor of Pure Eye Studio](docs/img/en-raw.webp)

![Before and after, made from RAW files with the app](docs/img/before-after.webp)

*Portraits: [Sơn FCA](https://www.facebook.com/Sonfca). Bird: Phùng Quang Hưng. Every picture was made from the RAW file with the app.*

## Download

**On Windows the easiest way is the [Microsoft Store](https://apps.microsoft.com/detail/9N4FN9X8M9SQ)**: signed by Microsoft, and it updates by itself. Or take the file:

| | Pure Eye Studio | Pure Eye Viewer |
|---|---|---|
| Windows 10, 11 | [Download](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.8.0/Pure-Eye-Studio-1.8.0-windows-x64.zip) | [Download](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.8.0/Pure-Eye-Viewer-1.8.0-windows-x64.zip) |
| Mac, Apple chip (M1 and later) | [Download](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.8.0/Pure-Eye-Studio-1.8.0-mac-apple.zip) | [Download](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.8.0/Pure-Eye-Viewer-1.8.0-mac-apple.zip) |
| Mac, Intel | in preparation | in preparation |
| Linux, PC (x64) | [Download](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.8.0/Pure-Eye-Studio-1.8.0-linux-x64.tar.gz) | [Download](https://github.com/PureEye108/pure-eye-studio/releases/download/v1.8.0/Pure-Eye-Viewer-1.8.0-linux-x64.tar.gz) |
| Linux, ARM (arm64) | in preparation | in preparation |

**Windows:** unpack the whole folder, open the program. **Mac:** open the zip, move the app to *Applications*; the first time click it with the right button and choose *Open* (if the Mac still refuses: *System Settings → Privacy & Security → Open Anyway*). **Linux:** unpack, start `pure-eye-studio`; `add-to-menu.sh` puts it into your menu.

## Five steps

1. **Photos.** Quick viewer for whole folders. It names the birds in your photos and says *sure* or *perhaps*. Stars, colours, keywords, search. Videos play too, also RAW videos.
2. **Choose.** Every bird close up, with one word: *sharp*, *a little soft* or *blurred*. Photos of one burst lie in one folder, and a star means *chosen*. Tools for people too: eyes, faces, similar poses.
3. **Develop RAW.** Light, colour, curve, single colours, lens, crop, straighten, looks, and 50 film styles. Masks that find the subject, the background or the sky. AI noise removal for the whole photo, only the background or only the subject. Portraits: skin, wrinkles, 22 make-up looks, shape, for one face or all. Remove things with AI, 17 kinds of light and weather, presets from Lightroom (.xmp, .lrtemplate) and colour tables (.cube). Export up to 4 times larger with AI.
4. **Detail editing.** A full editor is built in, with menus, tools, layers and masks as you know them from Photoshop. It is made from the open code of [PhotoCraft](https://github.com/storytold/photocraft). Your photo opens with 16 bit, the layers stay in a `.psd` file, and the result shows in every step. For small jobs there are *Quick repairs*.
5. **Map.** All photos that have a place, on a map that also works without the internet.

![Choosing the best photos](docs/img/en-choose.webp)

![The same place at ISO 10,000, before and after the AI noise removal](docs/img/en-noise.webp)

![The full editor inside step 4](docs/img/en-detail.webp)

## What is new and what comes next

<!-- next -->
**New in 1.8.0**

- Match my finished picture: the app finds the settings of your edit and keeps them as a look
- Another background: 17 kinds, with a better cut-out of people
- Take things away with AI: a clear blue sky stays even, without a light patch
- Photo for papers, old photo repair, put a picture in
- Falling petals, autumn leaves, bubbles, confetti, light from behind
- Undo step by step, up to 200 steps, and Back to original
- Updates by themselves, when you allow it
- Photos into your cloud, memory card scan, eBird and Red List for names
- Safer: a full disk, a power cut or a broken update cannot damage your edits

**Coming next**

- **in work**: Mac with Intel chip
- **in work**: Linux on ARM: the noise removal must pass every test first
- **planned**: Your own bird library: teach the app with your own photos, all on your computer
- **planned**: Sign in to a cloud inside the app (pCloud first)
- **planned**: Wedding styles for the films made from your photos
- **planned**: Other AI programs can work with the app, when you allow it (MCP)
- **planned**: Edit by words: write what you want to change. Free, tested first, needs a strong graphics card
<!-- /next -->

All versions: [CHANGELOG.md](CHANGELOG.md) · The plan: [ROADMAP.md](ROADMAP.md)

## All functions

![167 RAW photos, and the app marks the best of each series](docs/img/choose-people.webp)

<!-- functions -->
### 1. Photos: look and sort

- Opens whole folders at once: RAW of all common cameras, JPEG, HEIC, TIFF, PNG, WebP, and videos
- Full screen with 50% (H), 100% (A) and Info (I), compare photos side by side, slide show, several windows
- Stars, colours, keywords, favourites, search by bird, name or keyword
- Import from the camera, scan the whole memory card first, take the card out safely
- Group copy: one folder for each bird, animal or person; mark a folder as done
- Rename and convert many photos, print sheets, place on the map, photos into your cloud folder (pCloud, Google Drive, OneDrive, Dropbox, iCloud, MEGA, Box, Proton, Nextcloud)

### Names of birds

- Names on your computer, without the internet, as *sure*, *perhaps* or *Not sure: A or B?*
- Your corrections are learned; name one photo and the similar ones follow
- Copy the name, open the bird in eBird, status on the Red List (IUCN)

### 2. Choose: the app picks with you

- Every bird or face close up, with a word: *sharp*, *a little soft*, *blurred*, and the reason when it is clear (moved, missed focus)
- People: eyes open, eyes closed, smiling, sharp face
- Groups: series, same scene, similar pose, same person, kind of picture (close, half, two people, group)
- One button chooses the best photo of every series; a star means chosen
- Example: 167 RAW photos of a portrait shoot became 30 in one go (series with a pause of 15 seconds)

### 3. Develop RAW

- **Auto**, light, colour, curve, single colours, tint of the tones, black and white, detail, lens, calibration
- Crop, straighten, find the horizon, perspective, houses and rooms in one step
- Same settings for many photos, automatic for many photos, several versions of one photo
- Undo step by step, up to 200 steps, also after closing; *Back to original*; before and after with a line
- Your RAW file is never changed

### Looks

- Looks for birds, people, landscapes and every day; the group is chosen by what is in the photo
- **50 film styles**: colour film, slide film, cinema, instant and old, black and white
- Lightroom presets (.xmp, .lrtemplate), colour tables (.cube), whole folders and .zip packs
- The look of another picture, also from a screenshot; **Match my finished picture** finds the settings of your own edit and keeps them as a look

### Masks that find things by themselves

- People: skin, face, eyes, under the eyes, teeth, lips, hair, clothes
- Everything: subject, background, sky, a thing in a box, brightness, colour
- By hand: brush, box, circle, gradient; add, take away, cut; every mask has its own light, colour and detail

### Portraits

- Spots and red patches, wrinkles, shadows under the eyes, smooth skin, marks on the body, creases in clothes; the pores stay
- **22 make-up looks**, and lips, cheeks, eye shadow, liner, lashes, brows one by one
- Shape of face and body, push brush; for one face or all
- Skin colour from another photo

### AI on your computer

- **AI noise removal** for the whole photo, only the background or only the subject
- **Remove with AI**: paint over a thing, press Enter
- **Larger with AI**: 2 or 4 times
- Repair of small blur, real detail, blur the background

### A new scene

- **17 kinds of light and weather**: sun through leaves, a window or blinds, against the sun, rays, dust, golden light, lights out of focus, mist, rainbow, snow, rain, petals, autumn leaves, bubbles, confetti, light from behind
- **17 backgrounds**: colour, own picture, studios, sky, city lights, garden, autumn, blossoms, tables, stars
- Put a picture in, with light, colour and shadow of the photo
- **Photo for papers**: nine sizes, level eyes, white or blue, print sheet
- **Old photos**: scratches and creases away, colours for black and white

### 4. Detail editing

- A full editor with menus, tools, layers, masks, brushes, clone stamp, healing and text, 16 bit, .psd files
- *Quick repairs* for small jobs
- *To Photoshop* as a file with two layers

### Export

- JPEG, TIFF 16 bit, PNG, WebP; quality, largest file size, long side, sRGB, Display P3, Adobe RGB
- Your name or logo in the corner; *Try again* for photos that did not work

### 5. Map, films and the helper

- All photos with a place on a map that works without the internet
- Films with music from your photos
- An AI helper in every step: click a suggestion or write your own words; *My prompts* keeps your sentences
- News about birds in your language

### Safe

- Nothing is sent without your yes
- A full disk, a power cut or a broken file cannot damage your edits: they are written to a second file first
- Updates are signed: the app refuses a changed or unsigned one
<!-- /functions -->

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

The downloaded file is not signed yet; the version in the Microsoft Store is. *Windows SmartScreen* may show a blue window: *More info*, then *Run anyway*. On some new computers *Smart App Control* blocks every program without a signature, and there is no button to allow just one. Take the Microsoft Store version there. Please do not switch off the protection of your computer only for this program.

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
