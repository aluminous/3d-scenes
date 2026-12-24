#!/bin/sh
# Joins the readable source files into one self-contained page: index.html
cd "$(dirname "$0")" && python3 - <<'P'
import glob,base64,os
code="\n".join(open(f).read().rstrip() for f in sorted(glob.glob('src/*.js')))
pic='data:image/webp;base64,'+base64.b64encode(open('src/places.webp','rb').read()).decode() if os.path.exists('src/places.webp') else ''   # pictures of the places for the picker
open('index.html','w').write(open('src/page.html').read().replace('%THUMBS%',pic).replace('/*CODE*/',code))
P
