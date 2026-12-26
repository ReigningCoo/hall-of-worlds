import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bpy, json, numpy as np
from hall import DATA, HERE
hexa = lambda h: np.array([int(h[i:i+2], 16)/255 for i in (1, 3, 5)], 'f4')
def load(p):
    im = bpy.data.images.load(p); im.colorspace_settings.name = 'Non-Color'; w, h = im.size
    a = np.empty(w*h*4, 'f4'); im.pixels.foreach_get(a); bpy.data.images.remove(im); return a.reshape(h, w, 4)
want = sys.argv[sys.argv.index('--')+1].split(',') if '--' in sys.argv else None      # e.g. 0,4: every fourth from the first
todo = json.load(open(f'{HERE}/planets.json'))
for p in todo[int(want[0])::int(want[1])] if want else todo:
    c = load(f"{DATA}/{p['number']}-colour.png")[..., :3]; m = load(f"{DATA}/{p['number']}-height.png")[..., 0]*65535; big = m.shape[1]/2048
    if p['number'] == 4020695792:      # all desert: its dunes are finer than a pixel, so soften them into broad seas of sand
        def soft(a, n):
            n = round(n*big)
            for ax, k in ((0, n), (1, n*2)):
                a = sum(np.roll(a, i, ax) for i in range(-k, k+1))/(2*k+1)
            return a
        broad = soft(c, 16); mean = broad.mean((0, 1)); c = np.clip(mean+(broad-mean)*3.2+(soft(c, 2)-broad)*.35, 0, 1); m = soft(m, 5)
    sea = (m < .5) & (c[..., 2] > c[..., 0]+.12)
    k = np.clip((c[..., 2]-.28)/.34, 0, 1)[..., None]
    water = hexa(p['sea'][0])*(1-k)+hexa(p['sea'][1])*k
    # The land a little calmer than the map's, then lit from the west.
    g = c.mean(-1, keepdims=True); land = g+(c-g)*.82
    dx = (np.roll(m, -1, 1)-np.roll(m, 1, 1)); dy = np.zeros_like(m); dy[1:-1] = m[2:]-m[:-2]
    shade = np.clip(1+(dx-dy*.6)*big/2600, .55, 1.5)[..., None]
    out = np.where(sea[..., None], water, np.clip(land*shade, 0, 1))
    h, w = m.shape; im = bpy.data.images.new('g', w, h); im.colorspace_settings.name = 'Non-Color'
    im.pixels.foreach_set(np.concatenate([out, np.ones((h, w, 1))], -1).astype('f4').ravel())
    im.filepath_raw = f"{DATA}/{p['number']}-graded.png"; im.file_format = 'PNG'; im.save(); bpy.data.images.remove(im)
print('Saved grades')
