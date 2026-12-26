"""The name carved to a ridge in gold, on clear film: mask=<png, white on black> out=<png> [slope=.75]"""
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from hall import *
A = dict(a.split('=', 1) for a in sys.argv[sys.argv.index('--')+1:]); clear()
im = bpy.data.images.load(A['mask']); im.colorspace_settings.name = 'Non-Color'; w, h = im.size
a = np.empty(w*h*4, 'f4'); im.pixels.foreach_get(a); m = a.reshape(h, w, 4)[..., 0] > .5
# How far each point is from the letter's edge: along its row, then over the rows near it.
F = int(A.get('fine', 1)); R = 90*F; big = 1e6; row = np.where(m, big, 0.).astype('f4')
for x in range(1, w): row[:, x] = np.minimum(row[:, x], row[:, x-1]+1)
for x in range(w-2, -1, -1): row[:, x] = np.minimum(row[:, x], row[:, x+1]+1)
sq = np.minimum(row, 4e3)**2; d = sq.copy()
for k in range(1, R):
    d[k:] = np.minimum(d[k:], sq[:-k]+k*k); d[:-k] = np.minimum(d[:-k], sq[k:]+k*k)
d = np.sqrt(d); d = np.where(m, d, 0)
if F > 1:
    h, w = h//F, w//F; cut = lambda q: q[:h*F, :w*F].reshape(h, F, w, F).mean((1, 3)); d = cut(d)/F; m = cut(m.astype('f4')) > .5; d = np.where(m, d, 0)
for _ in range(26):      # soften the pixel steps, leaving the ridge
    p = np.pad(d, 1, mode='edge'); d = np.where(m, (p[1:-1, 1:-1]*4+p[:-2, 1:-1]+p[2:, 1:-1]+p[1:-1, :-2]+p[1:-1, 2:])/8, 0)
u = 4./w; z = d*u*float(A.get('slope', .62))+.03*m
ids = -np.ones((h, w), 'i4'); keep = m.copy(); keep[1:] |= m[:-1]; keep[:-1] |= m[1:]; keep[:, 1:] |= m[:, :-1]; keep[:, :-1] |= m[:, 1:]
ids[keep] = np.arange(keep.sum()); ys, xs = np.nonzero(keep)
v = np.stack([(xs-w/2)*u, -z[keep], (ys-h/2)*u], 1).astype('f4')
q = np.stack([ids[:-1, :-1], ids[:-1, 1:], ids[1:, 1:], ids[1:, :-1]], -1).reshape(-1, 4); q = q[(q >= 0).all(1)]
me = bpy.data.meshes.new('n'); me.vertices.add(len(v)); me.vertices.foreach_set('co', v.ravel()); me.loops.add(len(q)*4); me.loops.foreach_set('vertex_index', q.ravel())
me.polygons.add(len(q)); me.polygons.foreach_set('loop_start', np.arange(0, len(q)*4, 4)); me.update(calc_edges=True); me.polygons.foreach_set('use_smooth', np.ones(len(q), bool))
o = bpy.data.objects.new('n', me); bpy.context.collection.objects.link(o)
g = bpy.data.materials.new('gold'); g.use_nodes = True; p = g.node_tree.nodes['Principled BSDF']; p.inputs['Base Color'].default_value = rgb(A.get('gold', '#f0bd52')); p.inputs['Metallic'].default_value = 1; p.inputs['Roughness'].default_value = .27; me.materials.append(g)
def area(at, size, power, col):
    l = bpy.data.lights.new('a', 'AREA'); l.shape = 'RECTANGLE'; l.size, l.size_y = size; l.energy = power; l.color = rgb(col)[:3]
    q = bpy.data.objects.new('a', l); bpy.context.collection.objects.link(q); q.location = at; q.rotation_euler = (-Vector(at)).to_track_quat('-Z', 'Y').to_euler()
LP = float(A.get('power', .5)); LC = A.get('light', '#fff4d8')      # one warm white, as the gates' own gold has
area((-6, -4, 1.5), (5, 5), 330*LP, LC)      # the Hall's warm light: from the left
area((0, -4, 6), (6, 4), 400*LP, LC)         # and from above
area((6, -4, -.5), (4, 4), 70*LP, LC)       # a little of the orange gate on the right
wd = bpy.context.scene.world; wd.use_nodes = True; b = wd.node_tree.nodes.get('Background') or wd.node_tree.nodes.new('ShaderNodeBackground'); b.inputs[0].default_value = (.26, .20, .13, 1); b.inputs[1].default_value = 1
if not any(n.type == 'OUTPUT_WORLD' for n in wd.node_tree.nodes): n = wd.node_tree.nodes.new('ShaderNodeOutputWorld'); wd.node_tree.links.new(b.outputs[0], n.inputs[0])
cd = bpy.data.cameras.new('c'); cd.type = 'ORTHO'; cd.ortho_scale = 4.; co = bpy.data.objects.new('c', cd); bpy.context.collection.objects.link(co); co.location = (0, -9, 0); co.rotation_euler = (math.radians(90), 0, 0)
s = setup(w, h, 48, A['out']); s.camera = co; s.render.film_transparent = True; s.render.image_settings.color_mode = 'RGBA'
bpy.ops.render.render(write_still=True)
