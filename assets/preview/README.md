# README preview animation

`preview.gif` is a 4-second desktop recording of IconXray 1.0.0 on Windows:
icons fade out at rest and reveal near the cursor. It is a downscaled copy
(960 px wide, 20 fps, 256 colors) of the original capture `IconXrayDemo2.mov`.
The full-size original is not stored in this repository.

## Regenerate from the original capture

Requires ffmpeg. Run from the folder that holds `IconXrayDemo2.mov`:

```sh
ffmpeg -y -i IconXrayDemo2.mov -vf "fps=20,scale=960:-1:flags=lanczos,palettegen=max_colors=256:stats_mode=diff" palette.png
ffmpeg -y -i IconXrayDemo2.mov -i palette.png -lavfi "fps=20,scale=960:-1:flags=lanczos[x];[x][1:v]paletteuse=dither=sierra2_4a:diff_mode=rectangle" preview.gif
```

This overwrites `preview.gif`. Keep the result under about 8 MB for fast loading on GitHub.
