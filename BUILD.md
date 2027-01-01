# Build

Rust, CMake, NASM and a C++ compiler. The program is built on Linux for Windows; that is the only build that was tested on real Windows.

    sudo apt install g++-mingw-w64-x86-64-posix nasm cmake
    rustup target add x86_64-pc-windows-gnu
    cargo build --release --target x86_64-pc-windows-gnu

**Use plain `cargo build`, never `cargo zigbuild`**: Zig compiles the JPEG library with native thread memory and the program then crashes on real Windows at the first JPEG.

The program needs these beside it; the easiest way is to take them from the zip of the [last release](https://github.com/PureEye108/pure-eye-studio/releases/latest):

- `models/` with birdtrace.onnx, osea.onnx, finder.onnx, birds.dat, bioclip-*.onnx, bioclip-names.bin, noise-strong.onnx, noise-fine.onnx
- `onnxruntime.dll` 1.24.4 (DirectML) and `DirectML.dll` 1.15.4
- `languages/`
- `film/` with `tools/ffmpeg.exe`, `music/` and `packs/provinces.jmg` (also in the download of [Memory Film Studio](https://github.com/PureEye108/memory-film-studio))

`onnxruntime.dll` needs four files of Microsoft: MSVCP140.dll, MSVCP140_1.dll, VCRUNTIME140.dll and VCRUNTIME140_1.dll. Most PCs have them, a new one perhaps not, and Wine brings its own, so Wine never shows that they are missing. People get them with the [Visual C++ Redistributable x64](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist); the program says so when the engine does not load, and writes the reason into `log.txt`.

Without `models/` the program is the simple edition.

Tests: `PVAI_MODELS=<folder models> cargo test`. Names on the command line: `--birds VN --level 1 FILES`. Places: `--places FILES`. A film: `--film FOLDER --out film.mp4`. Own data folder: `PVAI_DATA`.

| Place | What |
|---|---|
| `src/brain.rs`, `src/know.rs` | models, names, countries and months |
| `src/ui/names.rs`, `src/ui/groups.rs` | checking names, bird list, folders by bird |
| `src/place.rs`, `src/ui/places.rs`, `src/ui/map.rs` | places, city folders, photo map |
| `src/develop/`, `src/ui/raw.rs`, `src/raw_cli.rs` | RAW editor; its connection to the program; tests |
| `src/film/`, `assets/film/` | films, from Memory Film Studio |
| `src/ai.rs`, `src/ui/chat.rs`, `assets/help.txt` | AI helper |
| `src/report.rs`, `server/` | corrections and errors that users agreed to send; the server (Cloudflare Worker and D1) |

Windows: `src/quick.rs` replaces powf, expf, sinf ... of the mingw C library, which are 5 to 15 times slower. Keep it.

## Updates are signed

The program only takes an update whose list was signed with a secret key of the maker. The public keys are in `assets/update-keys.txt` (a main key and a spare one). While that file holds no key, the build has no automatic update.

1. Once, on the maker's own computer: `python make/sign.py key`. Put the two public keys into `assets/update-keys.txt` and build. Keep a copy of the secret keys on a USB stick. If both are lost, the users have to get the next version by hand.
2. For every release, when all `update-*.json` are in it: `python make/sign.py release v1.8.0`. It signs the lists and adds the `.sig` files. Until then the programs say nothing about the new version.

The secret keys never go to GitHub, also not as a "secret" of the workflow: whoever gets into the account could use them there.
