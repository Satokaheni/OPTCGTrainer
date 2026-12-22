The splash page's picture: the island of scholars at dusk with its library tree, drawn for this app.

- `make_splash.py` writes `splash.svg` and `lights.json` (the window lights and the drifting pages, as fractions of the 16:10 picture).
- `splash.png` (3200x2000) is `splash.svg` drawn by macOS Quick Look on a square and cropped:
  `qlmanage -t -s 3200 -o . splash.svg && sips --cropToHeightWidth 2000 3200 splash.svg.png --out splash.png`
- The windows are dark in the picture; the app draws each light over its window.
