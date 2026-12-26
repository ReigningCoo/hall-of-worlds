import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from hall import *
import hall
A = dict(a.split('=', 1) for a in sys.argv[sys.argv.index('--')+1:])
comp = A.get('comp', 'far'); W, H = int(A.get('w', 1200)), int(A.get('h', 400)); samples = int(A.get('s', 48))
out = A.get('out', f'{hall.ROOT}/out/banner-{comp}.png')
clear(); random.seed(int(A.get('seed', 3))); st = Stones()
PL = json.load(open(f'{HERE}/planets.json')) if os.path.exists(f'{HERE}/planets.json') else []

# ---- the walkway's middle line, by length ----
AX, AZ, RISE = (float(A.get(k, v)) for k, v in (('ax', 2.0), ('az', .55), ('rise', .0022)))
CFG = {
  # Down the middle of the Hall, winding and rolling away until the dark takes it.
  'far': dict(line=lambda s: (AX*(1+.03*s)*math.sin(s*.125-.1), s, AZ*(1+.02*s)*math.sin(s*.19-.9)+RISE*s*s), cam=(-.2, -2.6, 1.3), look=(.7, 14, 1.75), lens=24, s0=-7, s1=105, gap=2.35, turn=0, fade=(24, 105), half=1.8, face=.5),
}
C = CFG[comp]; line = C['line']; cam = Vector(C['cam'])
for k in ('cam', 'look'):
    if k in A: C[k] = tuple(map(float, A[k].split(',')))
if 'lens' in A: C['lens'] = float(A['lens'])
cam = Vector(C['cam'])
fine = np.arange(C['s0']*1.5, C['s1']*1.5, .02); P = np.array([line(s) for s in fine])
L = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
def frame(s):
    """The walkway at a length: middle, along, right, up (leaning into its bends)."""
    at = lambda q: Vector([np.interp(q, L, P[:, i]) for i in range(3)])
    m = at(s); t = (at(s+.1)-at(s-.1)).normalized()
    a, b = at(s-1)-m, at(s+1)-m; bend = (a+b); r = t.cross(Vector((0, 0, 1))).normalized()
    lean = bend.dot(r)*.16; up = (Vector((0, 0, 1))+r*lean).normalized(); r = t.cross(up).normalized()
    return m, t, r, r.cross(t).normalized()
END = L[-1]; HALF, LEDGE = C.get('half', 1.45), 1.0; OUT = HALF+.53; FACE = float(A.get('face', C.get('face', 0)))
BROKEN = set(filter(None, A.get('broken', '').split(',')))      # by side and count from here: L3, R8
# Where each planet's middle lies in its gate, nearest first (left and right in turn), so no two neighbours match.
# Where each planet's light comes from: turned from its own middle (degrees), and from behind it (-) or from beside us (+).
LIT = [(-28, -.42), (24, .55), (40, .25), (-60, -.3), (0, 0), (75, .9), (-50, .8), (15, -.35), (95, .5), (-85, .6), (30, 1.3), (-20, .1), (120, .7), (-110, .4), (10, 1.), (60, -.2)]
ACROSS = [-.62, .50, .58, -.20, .0, -.70, -.35, .66, .72, .15, .10, -.48, -.66, .36, .40, -.05]
gap = C['gap']; places = [(i*gap+(gap/2 if side > 0 else 0), side) for i in range(int(END/gap)) for side in (-1, 1)]

# ---- its floor: worn edges, a ledge under each gate, broken rock below ----
rnd = np.random.default_rng(5); ns = rnd.random(4096)
def noise(x, k): 
    x = x*k; i = int(math.floor(x)); f = x-i; f = f*f*(3-2*f); return ns[(i*7+k*31).__int__() % 4096]*(1-f)+ns[((i+1)*7+k*31).__int__() % 4096]*f
def reach(s, side):
    if comp == 'far': return OUT+float(A.get('edge', .58))      # one clean line behind the gates
    w = HALF+.10*noise(s+side*50, 2)+.05*noise(s+side*90, 7)
    for g, sd in places:
        if sd == side and abs(s-g) < 1.2:
            k = 1-min(1, max(0, (abs(s-g)-.80-.05*noise(s+side*20, 5))/.13)); k = k*k*(3-2*k)
            w = max(w, HALF+k*(LEDGE+.08*noise(s+side*70, 3)))
    return w
verts, faces, uvs = [], [], []; N = 14; step = .06; n = int(END/step)
for i in range(n):
    s = i*step; m, t, r, u = frame(s); wl, wr = reach(s, -1), reach(s, 1)
    row = [(-wl, 0)]+[(-wl+(wl+wr)*j/N, 0) for j in range(1, N)]+[(wr, 0)]
    dl, dr = .17+.12*noise(s, 4), .17+.12*noise(s+33, 4)
    row += [(wr-.05-.07*noise(s+3, 9), -dr), (wr*.45, -.42-.15*noise(s+9, 3)), (-wl*.45, -.42-.15*noise(s+19, 3)), (-wl+.05+.07*noise(s+13, 9), -dl)]
    for a, h in row: verts.append(m+r*a+u*h); uvs.append((s, a))
R = N+5
for i in range(n-1):
    for j in range(R): faces.append((i*R+j, i*R+(j+1) % R, (i+1)*R+(j+1) % R, (i+1)*R+j))
me = bpy.data.meshes.new('floor'); me.from_pydata(verts, [], faces)
uv = me.uv_layers.new(name='uv'); li = np.zeros(len(me.loops), int); me.loops.foreach_get('vertex_index', li)
uv.data.foreach_set('uv', np.array(uvs, 'f4')[li].ravel())
def paving():
    mt, q = material('paving'); uvn = q.n('UVMap').outputs[0]; ob = q.n('TexCoord').outputs['Object']
    br = q.n('TexBrick', {'offset': .5}, Vector=q.v('ADD', uvn, q.v('SCALE', q.n('TexNoise', None, Vector=ob, Scale=3.).outputs['Color'], scale=.012)),
             Color1=rgb('#b8a282'), Color2=rgb('#9c8767'), Mortar=rgb('#4d4335'), Scale=1., Mortar_Size=.011, Mortar_Smooth=.4, Bias=-.1, Brick_Width=.62, Row_Height=.31)
    big = q.n('TexNoise', None, Vector=ob, Scale=5., Detail=8.).outputs[0]
    base = q.mix(q.ramp(big, .3, .7, 0., .45), br.outputs[0], rgb('#7d6a4f'))
    b = q.n('BsdfPrincipled', None, Base_Color=base, Roughness=q.ramp(big, .3, .7, .20, .42))
    bump = q.n('Bump', None, Strength=.35, Distance=.02, Height=q.m('ADD', q.m('MULTIPLY', br.outputs[1], -1.), q.m('MULTIPLY', big, .35)))
    q.put(b.inputs['Normal'], bump.outputs[0]); q.put(q.out.inputs[0], b.outputs[0]); return mt
def rock():
    mt, q = material('rock'); ob = q.n('TexCoord').outputs['Object']
    f = q.n('TexNoise', None, Vector=ob, Scale=6., Detail=10., Roughness=.65).outputs[0]
    b = q.n('BsdfPrincipled', None, Base_Color=q.mix(f, rgb('#2a221b'), rgb('#7a6650')), Roughness=.85)
    q.put(b.inputs['Normal'], q.n('Bump', None, Strength=1., Distance=.09, Height=f).outputs[0]); q.put(q.out.inputs[0], b.outputs[0]); return mt
fl = link(bpy.data.objects.new('floor', me)); me.materials.append(paving()); me.materials.append(rock())
me.polygons.foreach_set('material_index', [0 if j < N else 1 for i in range(n-1) for j in range(R)]); me.update()

# ---- gates ----
cd = bpy.data.cameras.new('cam'); cd.lens = C['lens']; cd.sensor_fit = 'HORIZONTAL'; TOP = int(A.get('top', H)); cd.shift_y = -(H-TOP)/2/W;      # `top`: the banner's height; the rest is added below it
co = bpy.data.objects.new('cam', cd); bpy.context.collection.objects.link(co)
co.location = cam; co.rotation_euler = (Vector(C['look'])-cam).to_track_quat('-Z', 'Y').to_euler(); bpy.context.view_layer.update()
right, upc, fwd = [co.matrix_world.to_3x3() @ Vector(v) for v in ((1, 0, 0), (0, 1, 0), (0, 0, -1))]
order = []; gates = hall.G['gates']; used = 0; shown = []
for s, side in places:
    m, t, r, u = frame(s); base = m+r*side*OUT; mid = base+u*.8
    rel = mid-cam; depth = rel.dot(fwd)
    if 'tries' not in A and (depth < .8 or abs(rel.dot(right))/depth > 36/2/C['lens']*1.25): continue
    order.append(((mid-cam).length, s, side, base, t, r, u, mid))
order.sort(key=lambda o: o[0]); burnt = Burnt() if BROKEN else None
seen = {-1: 0, 1: 0}; names = []
for o in order: seen[o[2]] += 1; names.append(f"{'L' if o[2] < 0 else 'R'}{seen[o[2]]}")
BROKEN = {names.index(x) for x in BROKEN if x in names}; FRONT = {names.index(x) for x in A.get('front', '').split(',') if x in names}
for i, (dist, s, side, base, t, r, u, mid) in enumerate(order[:int(A.get('gates', 60))]):
    # Tall arches where a gate has to show over its neighbour.
    w = ([8, 1, 0, 3, 9, 5, 6, 7, 2, 4, 10, 11, 12, 13, 14, 15] if comp == 'far' else range(16))[i % 16] if i < 16 or comp != 'far' else 16+(i-16) % (len(gates)-16)
    g = gates[w]; pl = PL[w] if PL else None
    y = (r*side); y = (y+t*C['turn']*(1 if (mid-cam).dot(t) > 0 else -1)).normalized()
    if FACE:      # gates turn towards whoever looks down the Hall, so none shows its back
        k = max(float(A.get('least', .08)), FACE*math.exp(-max(0, dist-4)/float(A.get('ease', 9))))      # near ones a little; far ones face straight across
        y = (r*side)*(1-k)+(mid-cam).normalized()*k; y = (y-u*y.dot(u)).normalized()
    x = y.cross(u).normalized(); y = u.cross(x)
    e = gate(f'g{i}', g['design'], g['code'], burnt if i in BROKEN else st)
    e.matrix_world = Matrix(((x.x, y.x, u.x, base.x), (x.y, y.y, u.y, base.y), (x.z, y.z, u.z, base.z), (0, 0, 0, 1)))
    glow = '#ff8a2a' if i in map(int, filter(None, A.get('orange', '4,9,15').split(','))) else '#3f9bff'
    if 'list' in A:
        q = mid-cam; z = q.dot(fwd); k = C['lens']/36*W/z; print('GATES', names[i], g['design'], 'at', round(W/2+q.dot(right)*k), round(H/2-q.dot(upc)*k), 'front', round((-y).dot(-q.normalized()), 2), 'wide', round(.9*k*abs((-y).dot(-q.normalized()))))
        continue
    if i in BROKEN:
        lightning(f'b{i}', g['design'], e, i+int(A.get('bolts', 1)))
        lt = bpy.data.lights.new('l', 'POINT'); lt.energy = 1.3; lt.color = rgb('#a9a0ff')[:3]; lt.shadow_soft_size = .1
        lo = bpy.data.objects.new('l', lt); bpy.context.collection.objects.link(lo); lo.parent = e; lo.location = (0, -.2, .8); lo.visible_camera = False; lo.visible_glossy = False
        if i in FRONT:      # a dark gate has no glow of its own: a faint light on its front alone, so it stands out from the sky
            lt = bpy.data.lights.new('front', 'AREA'); lt.shape = 'RECTANGLE'; lt.size = 1.2; lt.size_y = 1.6; lt.energy = float(A.get('fill', 3)); lt.color = rgb('#dcdcec')[:3]
            lo = bpy.data.objects.new('front', lt); bpy.context.collection.objects.link(lo); lo.parent = e; lo.location = (0, -1.6, 1.25); lo.rotation_euler = (PI/2, 0, 0); lo.visible_camera = lo.visible_glossy = False
            only = bpy.data.collections.new('front'); lo.light_linking.receiver_collection = only
            for o in e.children_recursive:
                if o is not lo: only.objects.link(o)
        shown.append((i, 'broken', round(dist, 1))); continue
    args = dict(planet=False)
    if pl:
        v = (mid-cam).normalized(); D = 7; f = (dist+D)/dist; r0 = pl.get('r', 1.15)
        a = math.radians(pl.get('at', 235)); off = r0*pl.get('off', .86)
        cen = mid+v*D+(right*math.cos(a)+upc*math.sin(a))*off*f
        if FACE:
            dx = ACROSS[i % 16]*r0/1.15; dy = -math.sqrt(max(.3, (r0*.86)**2-dx*dx))
            cen = mid+v*D+(right*dx+upc*dy)*f; pl = dict(pl, sun=math.degrees(math.atan2(-dy, -dx))+LIT[i % 16][0], front=LIT[i % 16][1])
        b = math.radians(pl.get('sun', pl.get('at', 235)+150)); sun = right*math.cos(b)*.8+upc*math.sin(b)*.8-v*pl.get('front', -.42)
        args = dict(planet=True, sun_colour=pl.get('light', (1, 1, 1)), air=pl.get('air', '#7fb4ff'), turn=tuple(pl.get('turn', (0, 0, i*1.3))), bright=pl.get('bright', 2.3)*(1-.3*max(0, min(1, pl.get('front', -.42)))) , clouds=pl.get('clouds', .55), front=-y)
        mt = portal(f'p{i}', pl['number'], cen, r0*f, sun, glow, **args)
    else: mt = portal(f'p{i}', 0, (0, 0, 0), 1, (1, 0, 0), glow, planet=False)
    sheet(f's{i}', g['design'], mt, e)
    lt = bpy.data.lights.new('l', 'AREA'); lt.shape = 'RECTANGLE'; lt.size = .8; lt.size_y = 1.2; lt.energy = 4.5; lt.color = rgb(glow)[:3]
    lo = bpy.data.objects.new('l', lt); bpy.context.collection.objects.link(lo); lo.parent = e; lo.location = (0, -.16, .75); lo.rotation_euler = (PI/2, 0, 0); lo.visible_camera = False; lo.visible_glossy = False
    shown.append((i, g['design'], round(dist, 1)))
print('GATES', len(shown), shown[:12])

# ---- light and stars ----
def sun(rot, power, col, angle=.05):
    l = bpy.data.lights.new('sun', 'SUN'); l.energy = power; l.color = col; l.angle = angle
    o = bpy.data.objects.new('sun', l); bpy.context.collection.objects.link(o); o.rotation_euler = [math.radians(a) for a in rot]
sun((52, 0, -38), 1.5, (1., .94, .86)); sun((60, 0, 120), .25, (.6, .75, 1.))
wd = bpy.context.scene.world; wd.use_nodes = True; q = hall.N.__new__(hall.N); q.t = wd.node_tree; q.t.nodes.clear(); q.out = q.t.nodes.new('ShaderNodeOutputWorld')
dr = q.n('TexCoord').outputs['Generated']; tot = None
for sc, size, pw in ((85., .055, 1.4), (190., .07, .5)):
    vo = q.n('TexVoronoi', None, Vector=dr, Scale=sc); pick = q.n('SeparateColor', None, i0=vo.outputs['Color'])
    b = q.m('MULTIPLY', q.ramp(vo.outputs['Distance'], size*.3, size, 1., 0.), q.m('MULTIPLY', q.m('POWER', pick.outputs[0], 5.), pw)); tot = q.m('ADD', tot, b) if tot else b
q.put(q.out.inputs[0], q.n('Background', None, Color=(.86, .92, 1, 1), Strength=q.m('MULTIPLY', tot, q.n('LightPath').outputs['Is Camera Ray'])).outputs[0])
distance_fade(*C['fade'])
if 'list' in A: sys.exit()
s = setup(W, H, samples, out, exposure=float(A.get('ev', 0))); s.camera = co
if 'box' in A:      # only part of it, as shares across and down
    x0, y0, x1, y1 = map(float, A['box'].split(',')); r = s.render; r.use_border = r.use_crop_to_border = True
    r.border_min_x, r.border_max_x, r.border_min_y, r.border_max_y = x0, x1, 1-y1, 1-y0
if 'blend' in A: bpy.ops.wm.save_as_mainfile(filepath=A['blend'])
if 'tries' in A:
    for k, tr in enumerate(A['tries'].split(';')):
        c, l, le = tr.split('|'); co.location = Vector(tuple(map(float, c.split(',')))); cd.lens = float(le)
        co.rotation_euler = (Vector(tuple(map(float, l.split(','))))-co.location).to_track_quat('-Z', 'Y').to_euler()
        s.render.filepath = f'{hall.ROOT}/out/try-{comp}-{k}.png'; bpy.ops.render.render(write_still=True)
else: bpy.ops.render.render(write_still=True)
