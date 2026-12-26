# The logo and banner

The art for the game's icon, title screen, banner and link previews: real gates, runes and planets from the game, rendered in [Blender](https://www.blender.org/) 5.3. **Building the game needs none of this:** it uses only the finished pictures in `icon/`, when `cargo xtask app-icon` is run, and in `crates/client/assets/title/`.

| Folder | What it holds |
| --- | --- |
| `icon/` | The finished icon at each size, cut out with nothing round it: drawn simply up to 96 pixels, cut from the renders from 128. Never shrink one for a small size: add the size to `icons.py`. `square-1024.png` (iPhones) and `round-1024.png` (Android and Discord, which cut a circle) have it on a full dark square |
| `names/` | The name's letters, white on black, drawn from Almendra Bold (credited in `crates/client/assets/ATTRIBUTION.md`; the font isn't here) |
| `scripts/` | The Blender and Python scripts. `hall.py` has the gates' shapes and measurements, in the game's units (1 is a cell) |
| `data/` | `gates.json`: the gates' designs, codes and rune strokes, from the helper |
| `helper/` | A Rust program, outside the game's workspace, that writes out what the game says about gates and planets |
| `out/` | Everything made along the way (not in git) |

## Making it all again

It needs Blender 5.3 (its program in `BLENDER`, unless `blender` starts it), an NVIDIA graphics card as `hall.py` is set, Python with Pillow, and Rust. The renders take minutes, and need `LIMIT` (seconds) raised on slower cards.

1. **Planets**, in `helper/`. The numbers are the `number`s in `scripts/planets.json`: the first 16 at 4096 pixels wide, the rest at 2048.

   ```bash
   mkdir -p ../out
   cargo run --release -- maps ../out 4096 <numbers>
   cargo run --release -- maps ../out 2048 <numbers>
   ```

   `gates ../data <numbers>` writes `gates.json` again. `sheet ../out 64` shows 64 planets to choose from, which `planets.py` turns into `planets.json`.

2. **Renders**, in `scripts/`:

   ```bash
   bash run.sh grade.py
   gate="close=1 low=-.38 across=-.33 w=1024 s=96"
   bash run.sh logos.py $gate tag=-whole dim=.5,.8
   bash run.sh logos.py $gate tag=-burnt burnt=1 flip=1 dim=.5,.8
   bash run.sh logos.py $gate tag=-planet rim=0 clouds=.22
   bash run.sh logos.py $gate tag=-bolts burnt=1 flip=1 rim=0 dim=-2,-1.9
   bash run.sh logos.py $gate tag=-still burnt=1 flip=1 rim=0 dim=-2,-1.9 still=1
   LIMIT=900 bash run.sh banner.py comp=far w=3000 h=2250 top=1000 s=72 gates=100 orange=1,8 broken=L3,R8,L20,R34 front=L3 fill=7 ev=.25 out=../out/hall-final.png
   for n in stacked line; do bash run.sh chisel.py mask=../names/$n-mask.png fine=3 power=.36 light=#fff3c4 gold=#f0c552 out=../out/names/name-$n.png; done
   ```

   The first five are the icon's: the gate whole, and burnt; the planet alone, for the small sizes; and the burnt gate with its lightning and without, so that `icons.py` can take one from the other and keep only the bolts. `dim` is where the planet fades out to the right, in shares of the opening's width, and `flip` turns the burnt stone's cracks the other way round. They also write `out/strokes.json`, the runes as lines.

   For `banner.py`, `front` puts a faint light, as strong as `fill`, on the fronts of the broken gates it names: they have no glow of their own, and the nearest was lost against the sky. `box=<left>,<top>,<right>,<bottom>`, in shares of the picture from 0 to 1, renders only that part, to try something quickly.

   `gates.py` renders all eight designs side by side.

3. **Every size**, in `scripts/`: `python icons.py` writes `icon/` alone. `python finals.py` writes that too, the banner and link previews the wiki, README and web page use, the game's title screen (`title_pictures.py`, into `crates/client/assets/title/`), and the larger pictures in `out/finals/` (for Discord).

4. **The game's and wiki's icons:** `cargo xtask app-icon`.
