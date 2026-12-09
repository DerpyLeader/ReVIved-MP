#!/bin/sh
# Renders the banner (1920x600) and the GitHub social preview (1920x960) from their HTML with headless Chrome.
# Needs the DM Sans font installed. Run from docs/branding/.
set -e
for n in banner:1280,400 social:1280,640; do
  name=${n%%:*}; size=${n#*:}
  google-chrome --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor=1.5 \
    --default-background-color=00000000 --window-size="$size" \
    --screenshot="$PWD/$name.png" "file://$PWD/$name-source.html" 2>/dev/null
done
