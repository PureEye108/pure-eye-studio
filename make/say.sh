#!/bin/bash
# runs something; when it fails, the last lines are shown on the page of the run
bash "$@" 2>&1 | tee /tmp/say.txt; r=${PIPESTATUS[0]}; if [ $r != 0 ]; then T=$(tail -45 /tmp/say.txt | tr -d '\r' | cut -c1-300 | sed "s/%/%25/g" | awk "{printf \"%s%%0A\", \$0}"); echo "::error::$T"; fi; exit $r
