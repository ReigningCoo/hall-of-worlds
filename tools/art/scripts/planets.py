"""Which real gate stands where, nearest the camera first, and how its planet is shown."""
import json, os
# sheet row, sea (deep, shallow), air, sun's colour, where the planet's middle lies, where its sun is, more
ROWS = [
 (12, '#0c2340', '#3f7f96', '#a9d4ff', (1, .97, .92), 250, 60, {}),
 (15, '#062a3a', '#1f8a8f', '#7fd0ff', (1, .98, .94), 215, 35, {}),
 (63, '#5a2a10', '#a0602c', '#ffb070', (1, .86, .7), 300, 110, {'clouds': .12}),
 (4,  '#10243c', '#4d8aa8', '#c4e2ff', (.93, .97, 1), 235, 60, {}),
 (3,  '#0a2c4c', '#2aa0a4', '#8cc4ff', (1, .95, .86), 320, 135, {}),
 (36, '#1c1f4a', '#5a62b8', '#c3a6ff', (1, .84, .8), 245, 75, {}),
 (20, '#06303a', '#29a08c', '#8fe6d8', (1, .97, .9), 290, 120, {}),
 (54, '#0a2030', '#27707a', '#a0e0b8', (1, .96, .85), 225, 50, {}),
 (45, '#0b2a50', '#3c8cc0', '#86baff', (1, 1, 1), 250, 60, {}),
 (52, '#2a1a3a', '#8a5a86', '#ffb0a0', (1, .8, .66), 305, 120, {}),
 (30, '#14283c', '#6aa0b8', '#dcecff', (.95, .98, 1), 230, 45, {}),
 (10, '#0c2846', '#2f92b0', '#ffd49a', (1, .9, .76), 260, 80, {'clouds': .35}),
 (46, '#0a2a44', '#2f9ab0', '#90c8ff', (1, .97, .92), 215, 40, {}),
 (44, '#0a3040', '#2ea0a0', '#8fd8ff', (1, .97, .9), 310, 120, {}),
 (56, '#1a2c44', '#7fb0c8', '#e0ecff', (1, 1, 1), 240, 70, {}),
 (39, '#0c2440', '#3a8cb0', '#ffc890', (1, .9, .78), 235, 55, {}),
]
OUT = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'out')
# Made by `art sheet out 64`; planets.json beside this is what it chose.
sheet = json.load(open(f'{OUT}/sheet.json', encoding='utf-8'))
pl = [dict(number=sheet[r]['number'], design=sheet[r]['design'], sea=[a, b], air=c, light=l, at=at, sun=sun, **m) for r, a, b, c, l, at, sun, m in ROWS]
# More real gates for the distance, wearing the same families of colours.
extra = [i for i in range(len(sheet)) if i not in {r[0] for r in ROWS} and sheet[i]['number'] != 4020695792][:32]
for k, i in enumerate(extra):
    _, a, b, c, l, at, sun, m = ROWS[(k*5+1) % 16]; pl.append(dict(number=sheet[i]['number'], design=sheet[i]['design'], sea=[a, b], air=c, light=l, at=at, sun=sun, **m))
if __name__ == '__main__':
    json.dump(pl, open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'planets.json'), 'w'), indent=1)
    print(' '.join(str(p['number']) for p in pl))
