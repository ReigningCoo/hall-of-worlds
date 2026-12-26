import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from hall import *
import hall
clear(); st = Stones()
D = ['RoundArch', 'SquareLintel', 'PointedArch', 'HorseshoeArch', 'Ogee', 'Trefoil', 'SteppedCorbel', 'Keyhole']
for i, d in enumerate(D):
    g = next(x for x in hall.G['gates'] if x['design'] == d)
    e = gate(d, d, g['code'], st)
    m = portal('p'+d, 0, (0, 0, 0), 1, (1, 0, 0), '#4aa3ff', planet=False)
    sheet('s'+d, d, m, e); e.location = ((i % 4)*1.75-2.62, (i//4)*0, (1-i//4)*2.05)
fl = plain('f', '#26262c', 0, .5)
for z in (0, 2.05): box('floor', (8, 1.4, .1), (0, .2, z-.05), .01, fl, None)
def area(at, to, size, power, col):
    l = bpy.data.lights.new('a', 'AREA'); l.size = size; l.energy = power; l.color = col
    o = bpy.data.objects.new('a', l); bpy.context.collection.objects.link(o); o.location = at
    o.rotation_euler = (Vector(to)-Vector(at)).to_track_quat('-Z', 'Y').to_euler()
area((-5, -6, 6), (0, 0, 1.8), 2.5, 700, (1, .96, .9)); area((6, -5, 2), (0, 0, 1.8), 4, 160, (.7, .8, 1))
c = bpy.data.cameras.new('c'); c.lens = 62; o = bpy.data.objects.new('c', c); bpy.context.collection.objects.link(o)
o.location = (-1.6, -13, 2.9); o.rotation_euler = (Vector((0, 0, 2.02))-o.location).to_track_quat('-Z', 'Y').to_euler()
s = setup(1600, 1000, 96, f'{hall.ROOT}/out/gates.png'); s.camera = o
bpy.ops.render.render(write_still=True)
