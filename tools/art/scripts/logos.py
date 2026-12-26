"""The logo: one marble gate with a planet inside."""
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from hall import *
import hall
A = dict(a.split('=', 1) for a in sys.argv[sys.argv.index('--')+1:])
G = hall.G['gates']; PL = json.load(open(f'{HERE}/planets.json')); BY = {p['number']: p for p in PL}
def light(at, to, size, power, col):
    l = bpy.data.lights.new('a', 'AREA'); l.size = size; l.energy = power; l.color = col
    o = bpy.data.objects.new('a', l); bpy.context.collection.objects.link(o); o.location = at
    o.rotation_euler = (Vector(to)-Vector(at)).to_track_quat('-Z', 'Y').to_euler()
def camera(at, to, lens):
    c = bpy.data.cameras.new('c'); c.lens = lens; o = bpy.data.objects.new('c', c); bpy.context.collection.objects.link(o); o.location = at
    o.rotation_euler = (Vector(to)-Vector(at)).to_track_quat('-Z', 'Y').to_euler(); return o
def sky():
    w = bpy.context.scene.world; w.use_nodes = True; b = w.node_tree.nodes.get('Background') or w.node_tree.nodes.new('ShaderNodeBackground')
    b.inputs[0].default_value = rgb('#0a0812'); b.inputs[1].default_value = 1.
    if not any(l.to_socket.node.type == 'OUTPUT_WORLD' for l in w.node_tree.links):
        o = next((n for n in w.node_tree.nodes if n.type == 'OUTPUT_WORLD'), None) or w.node_tree.nodes.new('ShaderNodeOutputWorld'); w.node_tree.links.new(b.outputs[0], o.inputs[0])
def do():
    clear(); sky(); burnt = 'burnt' in A; hall.FLIP = 'flip' in A; st = Burnt() if burnt else Stones(); n = int(A.get('n', 1161830848)); p = BY[n]
    d = A.get('design', 'RoundArch'); code = next(g for g in G if g['design'] == d)['code']
    e = gate('g', d, code, st); cam = Vector((0, -12, .97)); mid = Vector((0, 0, .75)); D = 6; f = (12+D)/12
    cen = mid+Vector((float(A.get('across', -.16))*f, D, float(A.get('low', -.60))*f)); r = .78*f
    sheet('s', d, portal('p', n, cen, r, (.62, -.22, .8), '#ff6a1e' if burnt else '#4aa3ff', air='#8fd4ff', turn=(0, .3, 1.35), bright=2.9, clouds=float(A.get('clouds', .5)), sun_colour=(1, .98, .94), rim=float(A.get('rim', 1)), dim=tuple(float(v)*.9-.45 for v in A['dim'].split(',')) if 'dim' in A else None), e)
    if burnt and 'still' not in A: lightning('b', d, e, int(A.get('bolts', 1)))
    json.dump([[list(map(float, a)), list(map(float, b))] for a, b in hall.rune_strokes(d, code, .0205, 2.7)], open(f'{hall.ROOT}/out/strokes.json', 'w'))
    light((-4, -7, 6), (0, 0, 1), 2.5, 520, (1, .95, .88)); light((5, -4, 1.5), (0, 0, 1), 3, 110, (.6, .78, 1)); light((0, 3, 4), (0, 0, 1.6), 1.5, 260, (.6, .8, 1))
    if A.get('close'): return camera(Vector((0, -12, 1.02)), (0, 0, 1.02), 12*18/.93)
    return camera(cam, (0, 0, .955), 170)
c = do(); z = int(A.get('w', 768)); s = setup(z, z, int(A.get('s', 64)), f'{hall.ROOT}/out/logo-gate{A.get("tag", "")}.png'); s.camera = c; s.render.film_transparent = True; s.render.image_settings.color_mode = 'RGBA'
bpy.ops.render.render(write_still=True)
