#!/bin/bash
# Draws tools/social-card.html as site/img/social/github.png, the 1280x640
# picture GitHub shows for links to the repository.  GitHub has no command
# for it: upload the file under Settings > General > Social preview.
# Needs Chrome or Chromium (CHROME names another program).
set -eu
cd "$(dirname "$0")/.."
profile=$(mktemp -d)
trap 'rm -rf "$profile"' EXIT
timeout 40 "${CHROME:-google-chrome}" --headless --user-data-dir="$profile" --no-first-run --hide-scrollbars \
	--allow-file-access-from-files --virtual-time-budget=3000 --window-size=1280,640 \
	--screenshot="$PWD/site/img/social/github.png" "file://$PWD/tools/social-card.html" 2>/dev/null
magick site/img/social/github.png -strip -define png:compression-level=9 site/img/social/github.png
