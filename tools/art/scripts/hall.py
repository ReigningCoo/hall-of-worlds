"""The Hall of Worlds for Blender: gates from the game's shapes and runes."""
import bpy, json, math, os, random
import numpy as np
from mathutils import Vector, Matrix

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
DATA = os.path.join(ROOT, 'out')
U, SPRING = 0.45, 1.15          # the game's half opening; jambs a little taller
BAND = 0.25                     # width of the frame round the opening
PI = math.pi

# ---------- shapes (hall_view/gate/profile.rs) ----------
def jamb(d):
    return {'HorseshoeArch': .8*U, 'Trefoil': .78*U, 'Keyhole': .4*U}.get(d, U)

def arc(c, r, a, b, n=28):
    return [(c[0]+r*math.cos(a+(b-a)*i/n), c[1]+r*math.sin(a+(b-a)*i/n)) for i in range(n+1)]

def pointed(u, k=1.6):
    r = k*u; o = (k-1)*u; apex = math.sqrt(r*r-o*o); to = math.atan2(apex, -o)
    return arc((o, 0), r, PI, to) + arc((-o, 0), r, PI-to, 0)[1:]

def top(d):
    u, j = U, jamb(d)
    if d == 'RoundArch': return arc((0, 0), u, PI, 0, 48)
    if d == 'SquareLintel': return [(-u, .3*u), (u, .3*u)]
    if d == 'PointedArch': return pointed(u)
    if d in ('HorseshoeArch', 'Keyhole'):
        r = u if d == 'HorseshoeArch' else .8*u
        rise = math.sqrt(r*r-j*j); s = math.atan2(-rise, -j)
        return arc((0, rise), r, s+2*PI, -s-PI, 48)
    if d == 'Ogee':
        L = [(-u*(.5+.5*math.cos(PI*i/28)), 1.4*u*i/28) for i in range(29)]
        return L + [(-x, y) for x, y in reversed(L[:-1])]
    if d == 'Trefoil':
        out = []
        for i in range(73):
            a = PI*(1-i/72); r = j+(u-j)*abs(math.sin(3*a))*1.6
            out.append((r*math.cos(a), r*math.sin(a)))
        return out
    a, b, c = .7*u, .4*u, .25*u    # SteppedCorbel
    return [(-u, c), (-a, c), (-a, 2*c), (-b, 2*c), (-b, 3*c), (b, 3*c), (b, 2*c), (a, 2*c), (a, c), (u, c)]

def opening(d):
    j = jamb(d)
    return [(-j, 0)] + [(x, y+SPRING) for x, y in top(d)] + [(j, 0)]

def outer_top(d, grow):
    """The frame's own outline: round, pointed or square by family, `grow` outside the opening."""
    u = U+grow
    h = max(y for _, y in top(d))
    if d in ('SquareLintel', 'SteppedCorbel'):
        y = h+grow; c = .07
        return [(-u, y-c), (-u+c, y), (u-c, y), (u, y-c)]
    if d in ('PointedArch', 'Ogee'):
        # Pointed, tall enough to clear the opening's own point.
        k = 1.6
        p = pointed(u, k); ph = max(y for _, y in p); s = max(1, (h+grow*1.12)/ph)
        return [(x, y*s) for x, y in p]
    base = max(0, h-U)
    return [(x, y+base) for x, y in arc((0, 0), u, PI, 0, 56)]

def outer(d, grow):
    u = U+grow
    return [(-u, 0)] + [(x, y+SPRING) for x, y in outer_top(d, grow)] + [(u, 0)]

# ---------- mesh helpers ----------
def link(ob, parent=None, mat=None):
    bpy.context.collection.objects.link(ob)
    if parent: ob.parent = parent
    if mat: ob.data.materials.append(mat)
    return ob

def plate(name, loops, half, bevel, mat, parent, z=0.0):
    """A flat shape (first loop) with holes (the rest), standing in x/z, `half` thick each way."""
    cu = bpy.data.curves.new(name, 'CURVE'); cu.dimensions = '2D'; cu.fill_mode = 'BOTH'
    cu.extrude = max(half-bevel, .0005); cu.bevel_depth = bevel; cu.bevel_resolution = 2; cu.offset = -bevel
    for loop in loops:
        sp = cu.splines.new('POLY'); sp.points.add(len(loop)-1)
        for p, (x, y) in zip(sp.points, loop): p.co = (x, y, 0, 1)
        sp.use_cyclic_u = True
    ob = link(bpy.data.objects.new(name, cu), parent, mat)
    ob.rotation_euler = (PI/2, 0, 0); ob.location = (0, z, 0)
    return ob

def ring(inner, out):      # one loop for an arch open at the ground
    return [list(out)+list(reversed(inner))]

def tube(name, pts, r, mat, parent, y):
    cu = bpy.data.curves.new(name, 'CURVE'); cu.dimensions = '3D'
    cu.bevel_depth = r; cu.bevel_resolution = 4; cu.use_fill_caps = True
    sp = cu.splines.new('POLY'); sp.points.add(len(pts)-1)
    for p, (x, z) in zip(sp.points, pts): p.co = (x, y, z, 1)
    return link(bpy.data.objects.new(name, cu), parent, mat)

def box(name, size, at, bevel, mat, parent):
    x, y, z = (s/2 for s in size)
    v = [(a*x, b*y, c*z) for a in (-1, 1) for b in (-1, 1) for c in (-1, 1)]
    f = [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)]
    me = bpy.data.meshes.new(name); me.from_pydata(v, [], f)
    ob = link(bpy.data.objects.new(name, me), parent, mat); ob.location = at
    m = ob.modifiers.new('b', 'BEVEL'); m.width = bevel; m.segments = 3
    return ob

# ---------- runes ----------
G = json.load(open(os.path.join(ROOT, 'data', 'gates.json'), encoding='utf-8'))

def along(pts):
    """A path by length: a function from distance to a point and its direction."""
    P = np.array(pts, float); seg = np.linalg.norm(np.diff(P, axis=0), axis=1)
    L = np.concatenate([[0], np.cumsum(seg)])
    def at(s):
        i = int(np.clip(np.searchsorted(L, s)-1, 0, len(seg)-1))
        t = (s-L[i])/max(seg[i], 1e-9); return P[i]+(P[i+1]-P[i])*t
    def f(s, w):
        a, b = at(s-w), at(s+w); d = (b-a)/np.linalg.norm(b-a); return at(s), d
    return f, L[-1]

def rune_strokes(d, code, step, gap=2.0):
    """Every stroke of the code as a pair of points on the face, following the band."""
    W, H = G['glyph']; sepw = 1.6
    items = []; x = 0; sepx = 0
    for i, r in enumerate(code):
        if i == 3:
            items.append((x+sepw/2, sepw, [[c[0]-2+sepw/2, c[1], c[2]-2+sepw/2, c[3]] for c in G['separator']])); sepx = x+sepw/2; x += sepw+gap
        items.append((x+W/2, W, G['strokes'][r])); x += W+gap
    total = x-gap
    path = outer_top(d, BAND*.52); path = [(a, b+SPRING) for a, b in path]
    if d in ('SquareLintel', 'SteppedCorbel'): path = [(-3, path[1][1]), (3, path[1][1])]
    f, L = along(path)
    centre = sepx if d in ('PointedArch', 'Ogee') else total/2
    out = []
    for mid, w, strokes in items:
        p, dr = f(L/2+(mid-centre)*step, w*step*.5)
        up = np.array([-dr[1], dr[0]])
        for x0, y0, x1, y1 in strokes:
            q = lambda X, Y: p+dr*((X-w/2)*step)+up*((H/2-Y)*step)
            out.append((q(x0, y0), q(x1, y1)))
    return out

def runes(name, d, code, mat, parent, face, step=.0205, r=.0082):
    cu = bpy.data.curves.new(name, 'CURVE'); cu.dimensions = '3D'
    cu.bevel_depth = r; cu.bevel_resolution = 1; cu.use_fill_caps = True
    for a, b in rune_strokes(d, code, step, 2.0 if d in ('SquareLintel', 'SteppedCorbel') else 2.7):
        if np.linalg.norm(b-a) < 1e-6: a = a-np.array([0, .4*step]); b = b+np.array([0, .4*step])
        v = (b-a)/np.linalg.norm(b-a)*r*.6; a, b = a-v, b+v
        for s in (1, -1):         # both faces, each reading the right way
            sp = cu.splines.new('POLY'); sp.points.add(1)
            sp.points[0].co = (a[0]*s, -face*s, a[1], 1); sp.points[1].co = (b[0]*s, -face*s, b[1], 1)
    return link(bpy.data.objects.new(name, cu), parent, mat)

# ---------- materials ----------
class N:
    """A little shorthand for building shader nodes."""
    def __init__(s, mat):
        s.t = mat.node_tree; s.t.nodes.clear(); s.out = s.t.nodes.new('ShaderNodeOutputMaterial')
    def put(s, sock, v):
        if hasattr(v, 'is_output'): s.t.links.new(v, sock)
        elif v is not None: sock.default_value = v
    def n(s, kind, props=None, **ins):
        x = s.t.nodes.new('ShaderNode'+kind)
        for k, v in (props or {}).items(): setattr(x, k, v)
        for k, v in ins.items():
            s.put(x.inputs[int(k[1:])] if k[0] == 'i' and k[1:].isdigit() else x.inputs[k.replace('_', ' ')], v)
        return x
    def m(s, op, a, b=None, c=None, clamp=False):
        return s.n('Math', {'operation': op, 'use_clamp': clamp}, i0=a, i1=b, i2=c).outputs[0]
    def v(s, op, a, b=None, scale=None):
        x = s.n('VectorMath', {'operation': op}, i0=a, i1=b)
        if scale is not None: s.put(x.inputs['Scale'], scale)
        return x.outputs['Value'] if op in ('DOT_PRODUCT', 'LENGTH', 'DISTANCE') else x.outputs['Vector']
    def ramp(s, f, a, b, to0=0., to1=1.):
        return s.n('MapRange', {'interpolation_type': 'SMOOTHSTEP'}, i0=f, i1=a, i2=b, i3=to0, i4=to1).outputs[0]
    def mix(s, f, a, b, mode='MIX'):
        x = s.t.nodes.new('ShaderNodeMix'); x.data_type = 'RGBA'; x.blend_type = mode
        s.put(x.inputs[0], f); s.put(x.inputs[6], a); s.put(x.inputs[7], b); return x.outputs[2]

def material(name):
    m = bpy.data.materials.new(name); m.use_nodes = True; return m, N(m)

def rgb(h, a=1):
    h = h.lstrip('#'); c = [int(h[i:i+2], 16)/255 for i in (0, 2, 4)]
    return tuple(x/12.92 if x <= .04045 else ((x+.055)/1.055)**2.4 for x in c)+(a,)

FLIP = False      # burnt stone's cracks the other way round, left to right
def marble(name='marble', light='#efece6', cool='#c9ccd0', burnt=False):
    """gate_stone.wesl's look: many whites, main veins with a dark edge, hairlines, polished mithril."""
    mt, n = material(name)
    p = n.n('TexCoord').outputs['Object']
    if burnt and FLIP: p = n.v('MULTIPLY', p, (-1., 1., 1.))
    oi = n.n('ObjectInfo').outputs['Random']
    p = n.v('ADD', p, n.v('SCALE', (17., 9., 13.), scale=oi))
    warp = n.n('TexNoise', None, Vector=p, Scale=2.6, Detail=4.).outputs['Color']
    q = n.v('ADD', p, n.v('SCALE', warp, scale=.55))
    f = n.n('TexNoise', None, Vector=q, Scale=2.1, Detail=4., Roughness=.5).outputs[0]
    away = n.m('ABSOLUTE', n.m('SUBTRACT', f, .5))
    vein = n.ramp(away, .0022, .0055, 1., 0.); edge = n.ramp(away, .004, .02, 1., 0.)
    h = n.n('TexNoise', None, Vector=n.v('ADD', q, (11., 4., 2.)), Scale=4.6, Detail=3.).outputs[0]
    hair = n.ramp(n.m('ABSOLUTE', n.m('SUBTRACT', h, .5)), .0012, .0035, .55, 0.)
    metal = n.m('MAXIMUM', vein, hair)
    bands = n.m('ADD', n.m('MULTIPLY', n.m('SINE', n.m('MULTIPLY', f, 70.)), .5), .5)
    clouds = n.n('TexNoise', None, Vector=p, Scale=1.4, Detail=3.).outputs[0]
    tone = n.m('MULTIPLY', n.m('ADD', n.m('MULTIPLY', bands, .35), clouds), .75, clamp=True)
    base = n.mix(tone, rgb(cool), rgb(light))
    base = n.mix(n.m('MULTIPLY', edge, .22), base, rgb('#8b8f98'))
    base = n.mix(metal, base, rgb('#dfe7f5'))
    rough, ember = n.ramp(metal, 0., 1., .34, .3), None
    if burnt:
        # Scorched outwards from the metal ribbons: soot thickest at a vein, breaking up as it spreads.
        torn = n.n('TexNoise', None, Vector=p, Scale=9., Detail=7., Roughness=.65).outputs[0]
        wide = n.m('MULTIPLY', n.ramp(n.n('TexNoise', None, Vector=p, Scale=1.7, Detail=2.).outputs[0], .3, .7, .010, .05), n.ramp(torn, .25, .75, .45, 1.6))
        soot = n.m('EXPONENT', n.m('MULTIPLY', n.m('POWER', n.m('DIVIDE', away, wide), 1.5), -1.))
        by_hair = n.m('MULTIPLY', n.ramp(n.m('ABSOLUTE', n.m('SUBTRACT', h, .5)), .0, .03, 1., 0.), n.ramp(torn, .4, .7, 0., .6))
        soot = n.m('MAXIMUM', soot, by_hair)
        # No face is left clean: charred right through between the veins, with ash lying in patches.
        ash = n.m('MULTIPLY', n.ramp(n.n('TexNoise', None, Vector=p, Scale=2.3, Detail=6., Roughness=.6).outputs[0], .42, .64), n.ramp(torn, .3, .7, .35, 1.))
        char = n.mix(ash, rgb('#3b3636'), rgb('#8d8782')); base = n.mix(.93, base, char)
        base = n.mix(n.ramp(soot, .04, .45), base, rgb('#2a1e17')); base = n.mix(n.ramp(soot, .28, .8), base, rgb('#080708'))
        rough = n.ramp(soot, .1, .7, .68, .9); metal = n.m('MULTIPLY', metal, .5)
        hot = n.ramp(n.n('TexNoise', None, Vector=p, Scale=3.1, Detail=2.).outputs[0], .5, .66)
        ember = n.m('MULTIPLY', n.ramp(away, .001, .006, 1., 0.), hot)
    b = n.n('BsdfPrincipled', None, Base_Color=base, Metallic=metal, Roughness=rough)
    if ember: n.put(b.inputs['Emission Color'], rgb('#ff5a18')); n.put(b.inputs['Emission Strength'], n.m('MULTIPLY', ember, 2.2))
    bump = n.n('Bump', None, Strength=.12, Distance=.01, Height=n.n('TexNoise', None, Vector=p, Scale=30., Detail=4.).outputs[0])
    n.put(b.inputs['Normal'], bump.outputs[0]); n.put(n.out.inputs[0], b.outputs[0]); return mt

def plain(name, colour, metallic, rough, emit=0.):
    mt, n = material(name)
    b = n.n('BsdfPrincipled', None, Base_Color=rgb(colour), Metallic=metallic, Roughness=rough)
    if emit: n.put(b.inputs['Emission Color'], rgb(colour)); n.put(b.inputs['Emission Strength'], emit)
    n.put(n.out.inputs[0], b.outputs[0]); return mt

def image(path, data=False):
    im = bpy.data.images.load(path, check_existing=True)
    if data: im.colorspace_settings.name = 'Non-Color'
    return im

def portal(name, number, centre, radius, sun, glow, sun_colour=(1, 1, 1), air='#7fb4ff', turn=(0, 0, 0), bright=1.0,
           rim=1.0, clouds=.55, fade=.036, planet=True, front=None, dim=None):
    """The opening: a glowing rim fading to darkness, and a planet's lit edge far behind it,
    found by meeting each line of sight with a sphere (so it is right from anywhere)."""
    mt, n = material(name)
    geo = n.n('NewGeometry'); P = geo.outputs['Position']; d = n.v('SCALE', geo.outputs['Incoming'], scale=-1.)
    dist = n.n('Attribute', {'attribute_name': 'edge'}).outputs['Fac']
    total = None
    if planet:
        oc = n.v('SUBTRACT', P, tuple(centre)); b = n.v('DOT_PRODUCT', oc, d)
        oo = n.v('DOT_PRODUCT', oc, oc); disc = n.m('ADD', n.m('SUBTRACT', n.m('MULTIPLY', b, b), oo), radius*radius)
        hit = n.m('GREATER_THAN', disc, 0.)
        t = n.m('SUBTRACT', n.m('MULTIPLY', b, -1.), n.m('SQRT', n.m('MAXIMUM', disc, 0.)))
        nr = n.v('NORMALIZE', n.v('ADD', oc, n.v('SCALE', d, scale=t)))
        s = tuple(Vector(sun).normalized())
        facing = n.v('DOT_PRODUCT', nr, s)
        lit = n.m('POWER', n.ramp(facing, -.06, .95), 1.25)
        rot = n.n('VectorRotate', {'rotation_type': 'EULER_XYZ'}, Vector=nr, Rotation=turn).outputs[0]
        ground = n.n('TexEnvironment', {'image': image(f'{DATA}/{number}-graded.png'), 'interpolation': 'Cubic'}, Vector=rot).outputs[0]
        # Clouds, drawn out along their latitudes.
        cv = n.v('MULTIPLY', rot, (1., 1., 2.3))
        w = n.n('TexNoise', None, Vector=cv, Scale=2.2, Detail=3.).outputs['Color']
        c = n.n('TexNoise', None, Vector=n.v('ADD', cv, n.v('SCALE', w, scale=.7)), Scale=3.4, Detail=9., Roughness=.62).outputs[0]
        cover = n.m('MULTIPLY', n.ramp(c, .5, .68), clouds)
        ground = n.mix(cover, ground, (.92, .94, .97, 1))
        across = n.m('SUBTRACT', 1., n.m('ABSOLUTE', n.v('DOT_PRODUCT', nr, d)))
        haze = n.m('POWER', across, 3.2)
        ground = n.mix(n.m('MULTIPLY', haze, .8, clamp=True), ground, rgb(air))
        body = n.v('SCALE', n.v('MULTIPLY', ground, tuple(sun_colour)), scale=n.m('MULTIPLY', lit, n.m('MULTIPLY', hit, bright)))
        # The air's glow just outside the edge.
        near = n.m('SQRT', n.m('MAXIMUM', n.m('SUBTRACT', oo, n.m('MULTIPLY', b, b)), 0.))
        off = n.m('DIVIDE', n.m('SUBTRACT', near, radius), radius)
        halo = n.m('EXPONENT', n.m('MULTIPLY', n.m('MAXIMUM', off, 0.), -26.))
        side = n.v('DOT_PRODUCT', n.v('NORMALIZE', n.v('SUBTRACT', oc, n.v('SCALE', d, scale=b))), s)
        halo = n.m('MULTIPLY', n.m('MULTIPLY', halo, n.m('SUBTRACT', 1., hit)), n.ramp(side, -.2, .9))
        total = n.v('ADD', body, n.v('SCALE', rgb(air)[:3], scale=n.m('MULTIPLY', halo, .55*bright)))
        # Darkness gathers towards the frame, so the planet sits deep inside.
        total = n.v('SCALE', total, scale=n.ramp(dist, .0, .11))
        if dim:      # into the dark towards the right
            f = n.ramp(n.n('SeparateXYZ', None, Vector=P).outputs[0], *dim, 1., 0.)
            total = n.v('SCALE', total, scale=n.m('MULTIPLY', n.m('MULTIPLY', f, f), n.m('SUBTRACT', 3., n.m('MULTIPLY', f, 2.))))
        # From behind you look away from the planet: only the dark and the rim's glow.
        if front is not None: total = n.v('SCALE', total, scale=n.m('GREATER_THAN', n.v('DOT_PRODUCT', geo.outputs['Incoming'], tuple(front)), 0.))
    # The rim: a bright line at the stone, streaks running in, gone within a hand's breadth.
    uv = n.n('Attribute', {'attribute_name': 'flow'}).outputs['Vector']
    st = n.n('TexNoise', None, Vector=n.v('MULTIPLY', uv, (9., 1.5, 1.)), Scale=1., Detail=1.5).outputs[0]
    reach = n.m('MULTIPLY', n.ramp(st, .25, .8, .7, 1.45), fade)
    g = n.m('EXPONENT', n.m('DIVIDE', n.m('MULTIPLY', dist, -1.), reach))
    line = n.m('EXPONENT', n.m('DIVIDE', n.m('MULTIPLY', dist, -1.), .010))
    gl = n.v('SCALE', rgb(glow)[:3], scale=n.m('MULTIPLY', n.m('ADD', n.m('MULTIPLY', g, .8), n.m('MULTIPLY', line, 2.2)), rim))
    total = n.v('ADD', total, gl) if total else gl
    lp = n.n('LightPath'); seen = n.m('MAXIMUM', lp.outputs['Is Camera Ray'], lp.outputs['Is Glossy Ray'])
    seen_e = n.n('Emission', None, Color=total, Strength=1.)
    soft = n.n('Emission', None, Color=rgb(glow), Strength=.35*rim)
    n.put(n.out.inputs[0], n.n('MixShader', None, i0=seen, i1=soft.outputs[0], i2=seen_e.outputs[0]).outputs[0])
    return mt

def sheet(name, d, mat, parent, y=0.):
    """The opening's surface: a fine grid carrying how far each point is from the stone."""
    O = np.array(opening(d)); step = .012
    xs = np.arange(-U-.05, U+.051, step); zs = np.arange(0, O[:, 1].max()+.06, step)
    X, Z = np.meshgrid(xs, zs); Q = np.stack([X.ravel(), Z.ravel()], 1)
    best = np.full(len(Q), 9.); flow = np.zeros(len(Q)); L = 0; inside = np.zeros(len(Q), bool)
    for i, (a, b) in enumerate(zip(O, np.roll(O, -1, 0))):
        ab = b-a; l2 = ab@ab
        if l2 < 1e-12: continue
        cross = ((a[1] > Q[:, 1]) != (b[1] > Q[:, 1]))
        with np.errstate(divide='ignore', invalid='ignore'):
            inside ^= cross & (Q[:, 0] < (b[0]-a[0])*(Q[:, 1]-a[1])/(b[1]-a[1])+a[0])
        t = np.clip((Q-a)@ab/l2, 0, 1); e = np.linalg.norm(Q-a-t[:, None]*ab, axis=1)
        w = e < best; best[w] = e[w]; flow[w] = L+t[w]*math.sqrt(l2); L += math.sqrt(l2)
    keep = inside | (best < .03); best[~inside] = 0
    idx = keep.reshape(X.shape); num = -np.ones(X.shape, int); num[idx] = np.arange(idx.sum())
    a, b, c, e = num[:-1, :-1], num[:-1, 1:], num[1:, 1:], num[1:, :-1]
    ok = (a >= 0) & (b >= 0) & (c >= 0) & (e >= 0)
    F = np.stack([a[ok], b[ok], c[ok], e[ok]], 1); V = Q[keep]
    me = bpy.data.meshes.new(name); me.from_pydata([(x, y, z) for x, z in V], [], F.tolist())
    me.attributes.new('edge', 'FLOAT', 'POINT').data.foreach_set('value', best[keep].astype('f4'))
    fl = np.stack([flow[keep], best[keep], np.zeros(keep.sum())], 1).astype('f4')
    me.attributes.new('flow', 'FLOAT_VECTOR', 'POINT').data.foreach_set('vector', fl.ravel())
    return link(bpy.data.objects.new(name, me), parent, mat)

# ---------- a whole gate ----------
class Stones:
    def __init__(s):
        s.white = marble(); s.band = marble('band', '#4a4d57', '#2c2f38'); s.gold = plain('gold', '#f0bd52', 1., .24, .25)

class Burnt:
    """A broken gate's stones: scorched along the ribbons, its gold gone dull."""
    def __init__(s):
        s.white = marble('burnt', burnt=True); s.band = marble('burnt-band', '#26262b', '#121216', burnt=True); s.gold = plain('dead-gold', '#5a4a34', .8, .6)

def gate(name, d, code, st, frame_only=False):
    """One gate, standing on its origin, its front towards -y."""
    e = bpy.data.objects.new(name, None); bpy.context.collection.objects.link(e)
    I, A, B, C = opening(d), outer(d, BAND*.13), outer(d, BAND*.86), outer(d, BAND)
    plate(name+'-body', ring(I, C), .105, .012, st.white, e)
    plate(name+'-out', ring(B, C), .135, .010, st.white, e)       # the outermost, proudest order
    band_i = outer(d, BAND*.16)
    # The runes' dark band, only over the top.
    arch_in = [(x, y+SPRING) for x, y in outer_top(d, BAND*.2)]; arch_out = [(x, y+SPRING) for x, y in outer_top(d, BAND*.84)]
    plate(name+'-band', ring(arch_in, arch_out), .112, .004, st.band, e)
    for y in (-.112, .112):
        tube(name+'-roll', [(x, z) for x, z in opening(d)], .016, st.white, e, y*.96)
        tube(name+'-bead', arch_in, .0085, st.gold, e, y); tube(name+'-bead2', arch_out, .0085, st.gold, e, y*1.04)
    j = jamb(d); w = U+BAND-j
    for s in (-1, 1):
        x = s*(j+w/2)
        box(name+'-plinth', (w+.09, .37, .13), (x, 0, .065), .014, st.white, e)
        box(name+'-plinth2', (w+.045, .32, .07), (x, 0, .165), .018, st.white, e)
        box(name+'-cap', (w+.05, .32, .05), (x, 0, SPRING-.01), .012, st.white, e)
        box(name+'-cap2', (w+.02, .29, .03), (x, 0, SPRING-.05), .010, st.white, e)
    runes(name+'-runes', d, code, st.gold, e, .118)
    return e

# ---------- a broken gate's inside ----------
def bolt(a, b, rnd, rough=.085, depth=6):
    pts = [np.array(a, float), np.array(b, float)]; size = np.linalg.norm(pts[1]-pts[0])*rough
    for _ in range(depth):
        new = [pts[0]]
        for u, v in zip(pts, pts[1:]): new += [(u+v)/2+rnd.normal(0, size, 3)*(1, .5, 1), v]
        pts = new; size *= .6
    return pts

def tubes(name, lines, wide, mt, parent, sides=7):
    """Tapering tubes along paths of (point, radius, glow), each point carrying its glow."""
    V, F, W = [], [], []
    for pts, rad, glow in lines:
        P = np.array(pts); T = np.gradient(P, axis=0); T /= np.linalg.norm(T, axis=1)[:, None]+1e-9; o = len(V)
        for q, d, r, g in zip(P, T, rad, glow):
            a = np.cross(d, (.3, .9, .2)); a /= np.linalg.norm(a)+1e-9; b = np.cross(d, a)
            for k in range(sides): V.append(q+(a*math.cos(2*PI*k/sides)+b*math.sin(2*PI*k/sides))*r*wide); W.append(g)
        for i in range(len(P)-1):
            for k in range(sides): m = (k+1) % sides; F.append((o+i*sides+k, o+i*sides+m, o+(i+1)*sides+m, o+(i+1)*sides+k))
    me = bpy.data.meshes.new(name); me.from_pydata(V, [], F); me.attributes.new('glow', 'FLOAT', 'POINT').data.foreach_set('value', np.array(W, 'f4')); me.shade_smooth()
    ob = link(bpy.data.objects.new(name, me), parent, mt); ob.visible_shadow = False; return ob

def lightning(name, d, parent, seed, colour='#a9a0ff', count=15):
    """Bolts leaping from the rim towards the dark, gone by a quarter of the way across."""
    rnd = np.random.default_rng(seed); O = np.array(opening(d)); f, L = along(O); reach = 2*jamb(d)*.25; mid = np.array([0, .85])
    A, B = O[:-1], O[1:]
    def rim(q):         # how far a point is from the stone, seen from the front
        ab = B-A; s = np.clip(((q-A)*ab).sum(1)/np.maximum((ab*ab).sum(1), 1e-12), 0, 1); return np.linalg.norm(q-A-s[:, None]*ab, axis=1).min()
    # A shallow black well behind the opening, so nothing beyond shows.
    k = len(O); v = [(x*1.01, .03, z*1.004) for x, z in O]+[(x*1.01, .10, z*1.004) for x, z in O]
    fs = [(i, (i+1) % k, (i+1) % k+k, i+k) for i in range(k)]+[tuple(range(k, 2*k))]
    me = bpy.data.meshes.new(name); me.from_pydata(v, [], fs)
    mt, n = material(name+'-dark'); n.put(n.out.inputs[0], n.n('Emission', None, Color=(0, 0, 0, 1), Strength=0.).outputs[0])
    link(bpy.data.objects.new(name+'-well', me), parent, mt)
    def shine(what, col, power, soft):
        mt, n = material(name+what); g = n.n('Attribute', {'attribute_name': 'glow'}).outputs['Fac']; e = n.m('MULTIPLY', n.m('POWER', g, 1.7), power)
        if soft:
            geo = n.n('NewGeometry'); e = n.m('MULTIPLY', e, n.m('POWER', n.m('ABSOLUTE', n.v('DOT_PRODUCT', geo.outputs['Normal'], geo.outputs['Incoming'])), 4.))
        # Added to the dark, never covering it, so a faded bolt leaves no edge.
        n.put(n.out.inputs[0], n.n('AddShader', None, i0=n.n('BsdfTransparent').outputs[0], i1=n.n('Emission', None, Color=rgb(col), Strength=e).outputs[0]).outputs[0]); return mt
    lines = []
    def add(pts, r):
        g = [max(0., 1-rim(np.array([q[0], q[2]]))/reach) for q in pts]; g = [x*x*(3-2*x) for x in g]
        lines.append((pts, [r*(.35+.65*x) for x in g], g))
    for i in range(count):
        p, _ = f(L*(i+.5+rnd.uniform(-.4, .4))/count, .01); to = mid-p; to = to/np.linalg.norm(to)
        turn = rnd.uniform(-.7, .7); to = np.array([to[0]*math.cos(turn)-to[1]*math.sin(turn), to[0]*math.sin(turn)+to[1]*math.cos(turn)])
        end = p+to*reach*rnd.uniform(1.2, 1.7); main = bolt((p[0], 0, p[1]), (end[0], .07, end[1]), rnd, .10); add(main, .0052)
        for _ in range(3):
            j = int(rnd.integers(4, int(len(main)*.55))); w = rnd.normal(0, .5, 2); on = to+w; on = on/np.linalg.norm(on)*reach*rnd.uniform(.4, .8)
            add(bolt(main[j], main[j]+np.array([on[0], .01, on[1]]), rnd, .11, 5), .0026)
    tubes(name+'core', lines, 1., shine('-core', '#cdc6ff', 4., False), parent)
    tubes(name+'halo', lines, 7., shine('-halo', colour, .22, True), parent).visible_diffuse = False

# ---------- rendering ----------
def distance_fade(a, b):
    """Everything sinks into the dark between these distances from the camera."""
    for mt in bpy.data.materials:
        nt = mt.node_tree; o = next(x for x in nt.nodes if x.type == 'OUTPUT_MATERIAL' ); old = o.inputs[0].links[0].from_socket
        q = N.__new__(N); q.t = nt; q.out = o
        f = q.ramp(q.n('CameraData').outputs['View Distance'], a, b); f = q.m('MULTIPLY', f, q.n('LightPath').outputs['Is Camera Ray'])
        q.put(o.inputs[0], q.n('MixShader', None, i0=f, i1=old, i2=q.n('Emission', None, Color=(0, 0, 0, 1), Strength=0.).outputs[0]).outputs[0])

def setup(w, h, samples, out, look='AgX - Medium High Contrast', exposure=0.):
    s = bpy.context.scene; s.render.engine = 'CYCLES'
    p = bpy.context.preferences.addons['cycles'].preferences; p.compute_device_type = 'OPTIX'; p.get_devices()
    for dv in p.devices: dv.use = dv.type == 'OPTIX'
    s.cycles.device = 'GPU'; s.cycles.samples = samples; s.cycles.use_adaptive_sampling = True
    s.cycles.adaptive_threshold = .02
    s.cycles.use_denoising = True; s.cycles.denoiser = 'OPENIMAGEDENOISE'
    try: s.cycles.denoising_use_gpu = True
    except Exception: pass
    s.cycles.max_bounces = 6; s.cycles.sample_clamp_indirect = 4
    s.render.resolution_x, s.render.resolution_y, s.render.resolution_percentage = w, h, 100
    s.view_settings.view_transform = 'AgX'; s.view_settings.look = look; s.view_settings.exposure = exposure
    s.render.filepath = out; s.render.image_settings.file_format = 'PNG'
    return s

def clear():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    import addon_utils; addon_utils.enable('cycles')
    bpy.context.scene.world = bpy.data.worlds.new('void')
