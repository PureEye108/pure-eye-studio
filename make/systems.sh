#!/bin/bash
# systems.sh TAG SYSTEM FFMPEG ONNXRUNTIME : puts both programs together for Linux or Mac. Everything that is the same on all systems comes from the Windows download.
set -euo pipefail
TAG=$1; SYS=$2; V=${TAG#v}; mkdir -p done shots part; [ "$RUNNER_OS" = macOS ] && MAC=1 || MAC=
R=https://github.com/$GITHUB_REPOSITORY/releases/download/$TAG
curl -sfL -o part/s.zip $R/Pure-Eye-Studio-$V-windows-x64.zip; curl -sfL -o part/v.zip $R/Pure-Eye-Viewer-$V-windows-x64.zip
for k in s v; do (cd part; unzip -q $k.zip -x '*.dll' '*.exe'; rm $k.zip); done
curl -sfL -o part/ffmpeg $FF/ffmpeg-$3; chmod +x part/ffmpeg; L=$([ $MAC ] && echo libonnxruntime.dylib || echo libonnxruntime.so)
if [ -n "$4" ]; then curl -sfL https://github.com/microsoft/onnxruntime/releases/download/v$ORT/onnxruntime-$4-$ORT.tgz | tar xz -C part; cp -L part/onnxruntime-*/lib/$L part/$L; else cp ortlib/$L part/$L; fi
for n in Studio Viewer; do
  N="Pure Eye $n"; l=$(echo $n | tr A-Z a-z); b=pure-eye-$l; F="part/$N"; mkdir -p "$F/film/tools" "$F/licences"; cp part/ffmpeg "$F/film/tools/"; cp part/$L "$F/"; cp licenses/* LICENSE THIRD-PARTY-NOTICES.md "$F/licences/"
  if [ $n = Studio ] && ls lib/libpure_eye_details.* >/dev/null 2>&1; then cp lib/libpure_eye_details.* "$F/"; cp licences/* "$F/licences/"; fi
  if [ $MAC ]; then
    A="part/out/$N/$N.app"; mkdir -p "$A/Contents/MacOS"; mv "$F" "$A/Contents/Resources"; cp out/$l "$A/Contents/MacOS/$b"; cp "$A/Contents/Resources/GUIDE.txt" "part/out/$N/"
    I=assets/icon-1024.png; [ $n = Viewer ] && I=assets/viewer.png; mkdir -p part/$l.iconset; for z in 16 32 128 256 512; do sips -z $z $z $I --out part/$l.iconset/icon_${z}x$z.png >/dev/null; sips -z $((z*2)) $((z*2)) $I --out part/$l.iconset/icon_${z}x$z@2x.png >/dev/null; done; iconutil -c icns part/$l.iconset -o "$A/Contents/Resources/icon.icns"
    cat > "$A/Contents/Info.plist" <<P
<?xml version="1.0" encoding="UTF-8"?><!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd"><plist version="1.0"><dict>
<key>CFBundleName</key><string>$N</string><key>CFBundleDisplayName</key><string>$N</string><key>CFBundleIdentifier</key><string>art.pureeye.$l</string><key>CFBundleExecutable</key><string>$b</string><key>CFBundleIconFile</key><string>icon</string><key>CFBundlePackageType</key><string>APPL</string><key>CFBundleShortVersionString</key><string>$V</string><key>CFBundleVersion</key><string>$V</string><key>LSMinimumSystemVersion</key><string>12.0</string><key>NSHighResolutionCapable</key><true/>
<key>CFBundleDocumentTypes</key><array><dict><key>CFBundleTypeName</key><string>Photo</string><key>CFBundleTypeRole</key><string>Viewer</string><key>LSHandlerRank</key><string>Alternate</string><key>LSItemContentTypes</key><array><string>public.image</string><string>public.camera-raw-image</string></array></dict></array>
</dict></plist>
P
    for f in "$A"/Contents/Resources/*.dylib "$A/Contents/Resources/film/tools/ffmpeg"; do codesign --force -s - "$f"; done; codesign --force -s - "$A"; codesign --verify --strict "$A"
    (cd part/out; ditto -c -k --keepParent "$N" "../../done/Pure-Eye-$n-$V-$SYS.zip")
    U="$A/Contents"
  else
    cp out/$l "$F/$b"; chmod +x "$F/$b"; cp assets/$([ $n = Viewer ] && echo viewer || echo icon).png "$F/$b.png"
    printf '#!/bin/sh\n# puts the program into the menu of your desktop; run it again after moving the folder\nD=$(cd "$(dirname "$0")" && pwd); M="${XDG_DATA_HOME:-$HOME/.local/share}/applications"; mkdir -p "$M"\nprintf "[Desktop Entry]\\nType=Application\\nName=%s\\nExec=\\"%%s/%s\\" %%%%f\\nIcon=%%s/%s.png\\nCategories=Graphics;Photography;\\nMimeType=image/jpeg;image/png;image/tiff;image/x-nikon-nef;\\n" "$D" "$D" > "$M/%s.desktop"; echo "%s is in the menu now."\n' "$N" $b $b $b "$N" > "$F/add-to-menu.sh"; chmod +x "$F/add-to-menu.sh"
    mkdir -p part/out; mv "$F" "part/out/$N"; tar czf "done/Pure-Eye-$n-$V-$SYS.tar.gz" -C part/out "$N"
    U="part/out/$N"
  fi
  # what the automatic update reads; packs that did not change since the release before keep their address
  P=$(gh release list -R "$GITHUB_REPOSITORY" --exclude-drafts --limit 5 --json tagName -q ".[].tagName" | grep -vx "$TAG" | head -1 || true); rm -f part/prev.json; [ -n "$P" ] && gh release download "$P" -R "$GITHUB_REPOSITORY" -p "update-$n-$SYS.json" -O part/prev.json || true
  python3 make/update.py "$U" "$n-$SYS" "$TAG" done part/prev.json
done
ls -la done
