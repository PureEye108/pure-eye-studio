#!/bin/bash
# systems-test.sh SYSTEM : opens both programs from their finished packages three times and lets the Studio work three rounds with the sample photos
set -euo pipefail
P=/tmp/try; rm -rf $P; mkdir -p $P shots; [ "$RUNNER_OS" = macOS ] && MAC=1 || MAC=
for f in done/Pure-Eye-*; do case $f in *.zip) ditto -x -k "$f" $P;; *) tar xzf "$f" -C $P;; esac; done
if [ $MAC ]; then S="$P/Pure Eye Studio/Pure Eye Studio.app/Contents/MacOS/pure-eye-studio"; W="$P/Pure Eye Viewer/Pure Eye Viewer.app/Contents/MacOS/pure-eye-viewer"; H="$P/Pure Eye Studio/Pure Eye Studio.app/Contents/Resources"
else S="$P/Pure Eye Studio/pure-eye-studio"; W="$P/Pure Eye Viewer/pure-eye-viewer"; H="$P/Pure Eye Studio"; Xvfb :9 -screen 0 1600x900x24 +extension GLX >/dev/null 2>&1 & sleep 2; export DISPLAY=:9 LIBGL_ALWAYS_SOFTWARE=1; fi
"$S" --version; "$W" --version; cp -r "$H/Sample photos" $P/samples; sum() { (cd $P/samples; cat *.NEF | shasum -a 256); }; A=$(sum)
for e in "$S" "$W"; do n=$(basename "$e"); for i in 1 2 3; do
  D=$P/d-$n-$i; PVAI_TEST=1 PVAI_DATA=$D PVAI_SHOT=$PWD/shots/$n-$i.png "$e" $P/samples > $P/o.txt 2>&1 & p=$!; sleep 45; if ! kill -0 $p 2>/dev/null; then cat $P/o.txt; tail -20 $D/log.txt || true; echo "$n closed by itself"; exit 1; fi
  grep -q 'window ready' $D/log.txt || { cat $D/log.txt $P/o.txt; echo "$n: no window"; exit 1; }; [ $MAC ] || import -window root shots/$n-$i-screen.png || true; kill $p; wait $p 2>/dev/null || true; echo "$n $i ok"; done; done
PVAI_DATA=$P/ds "$S" --selftest shots/report.txt $P/samples > shots/selftest.log 2>&1 || true; cat shots/report.txt; echo '--- what is not in order:'; tail -5 shots/selftest.log | cut -c1-200; grep -oE '^round . +(FAIL .*|ok +[^:]+)|DIFFERENT.*|.*PROBLEMS.*|detail editor.*' shots/report.txt | tail -40 || true; grep -q 'ALL THREE ROUNDS PASSED' shots/report.txt; [ "$A" = "$(sum)" ] || { echo 'a photo was changed'; exit 1; }
if [ -f lib/libpure_eye_details.so ] || [ -f lib/libpure_eye_details.dylib ]; then grep -q 'ok    detail editor: open' shots/report.txt; fi
