"""The icon at every size: a gate whole on the left and burnt on the right, cut out with a thin dark line round it.

Drawn simply up to 96 pixels, cut from the renders above that. `python icons.py` writes them all into `icon/`.
"""
import json, math, os
from PIL import Image, ImageChops, ImageDraw, ImageEnhance, ImageFilter

HERE = os.path.dirname(os.path.abspath(__file__)); OUT, ICON = f'{HERE}/../out', f'{HERE}/../icon'
DRAWN = (16, 20, 24, 30, 32, 36, 40, 48, 60, 64, 72, 96)      # what Windows asks for at its usual scalings, and more
RENDERED = (128, 256, 512, 1024)
LINE, DARK = (16, 14, 26), (10, 8, 18)      # the line round the gate, and the ground of the full squares
Z = 1536; C = Z/2      # drawings are made this wide, then shrunk

# By size, for what must be stronger the smaller the icon: the runes' width in pixels, the lightning's size, the planet's brightness.
BOLD = {30: 1.35, 32: 1.35, 36: 1.35, 40: 1.3, 48: 1.2, 60: 1.2, 64: 1.2, 72: 1.2, 96: 1.2}
BOLT = {30: 2.1, 32: 2.1, 36: 2.1, 40: 2.05, 48: 2.0, 60: 1.75, 64: 1.7, 72: 1.65, 96: 1.65}
BRIGHT = {30: 1.02, 32: 1.02, 36: 1.04, 40: 1.08, 48: 1.15, 60: 1.2, 64: 1.2, 72: 1.2, 96: 1.2}

# The planet's land for the smallest sizes, in shares of the opening's half width: broad at the top, a dark tail running down.
LAND = [(-1.1, .34), (-.6, .24), (-.25, .40), (.1, .52), (.3, .70), (.1, .88), (-.15, .98), (-.3, 1.06), (-1.1, 1.0)]
TAIL = [(-.66, .96), (-.12, .90), (-.02, 1.04), (-.2, 1.3), (-.34, 1.9), (-.8, 1.9), (-.62, 1.4)]


def flat(colour): return Image.new('RGB', (Z, Z), colour)
def mask(draw):
    m = Image.new('L', (Z, Z), 0); draw(ImageDraw.Draw(m)); return m
def disc(x, y, r): return mask(lambda d: d.ellipse((x-r, y-r, x+r, y+r), fill=255))
def arch(r, cy, bottom=Z): return mask(lambda d: (d.pieslice((C-r, cy-r, C+r, cy+r), 180, 360, fill=255), d.rectangle((C-r, cy-1, C+r, bottom), fill=255)))
def boxes(*all_): return mask(lambda d: [d.rectangle(b, fill=255) for b in all_])
def smooth(v): v = min(1, max(0, v)); return v*v*(3-2*v)
def across(x0, x1, size=(Z, Z)):
    """A mask from 0 at `x0` to 255 at `x1`, in shares of the width."""
    w = size[0]; g = Image.new('L', (w, 1)); g.putdata([round(255*smooth((x/w-x0)/(x1-x0))) for x in range(w)]); return g.resize(size)
def blend(whole, burnt, x0, x1): return Image.composite(flat(burnt), flat(whole), across(x0, x1))
def mix(a, b, f): return tuple(round(u+(v-u)*f) for u, v in zip(a, b))
def render(tag, mode='RGB'): return Image.open(f'{OUT}/logo-gate-{tag}.png').convert(mode)


def rune_strokes():
    """The gate's real runes, each stroke as (angle, height in the band from -1 to 1), spread along the whole arch."""
    polar = [[(math.atan2(-(y-1.15), x), math.hypot(x, y-1.15)) for x, y in s] for s in json.load(open(f'{OUT}/strokes.json'))]
    every = [p for s in polar for p in s]; low, high = min(r for _, r in every), max(r for _, r in every)
    mid, half = (low+high)/2, (high-low)/2; turn = max(abs(t+math.pi/2) for t, _ in every)
    return [[(-math.pi/2+(t+math.pi/2)/turn*math.radians(66), (r-mid)/half) for t, r in s] for s in polar]


class Drawing:
    """The icon drawn large for one small size, with every line a whole number of finished pixels wide."""

    def __init__(self, size):
        px = self.px = Z/size; self.size = size; self.small = size <= 24      # up to 24: no runes, solid gold
        self.R = R = Z/2-px if self.small else Z/2-2*px      # outer and inner radius of the arch, and its middle's height
        self.inside = px if size >= 48 else 0; band = px*(6 if size >= 64 else 4 if size >= 48 else 3)
        self.r = r = R-3*px if self.small else R-(px+band+self.inside); self.cy = cy = R+px
        self.half = across(.42, .66); self.hole = arch(r, cy); self.inner = arch(r-max(34, .9*px), cy)
        self.stone(); self.gold(); self.embers(); self.planet(); self.light()
        if not self.small: self.lightning()

    def paint(self, colour, where): self.im.paste(colour, (0, 0), where)

    def stone(self):
        R, r, cy = self.R, self.r, self.cy; self.im = flat(DARK); legs = arch(R, cy); self.paint(Image.composite(flat((74, 60, 64)), flat((186, 184, 190)), self.half), legs)
        shade = mask(lambda d: (d.rectangle((C-r-(R-r)*.42, cy, C-r, Z), fill=95), d.rectangle((C+r+(R-r)*.58, cy, C+R, Z), fill=95)))      # legs rounded by a darker side
        self.paint((40, 40, 56), ImageChops.multiply(shade, legs))

    def gold(self):
        """The arch's band: solid gold when small, else the runes on it, drawn enormously bold."""
        R, r, cy, px = self.R, self.r, self.cy, self.px; a, b = (R, r) if self.small else (R-px, r+self.inside)
        ring = ImageChops.subtract(arch(a, cy, cy), arch(b, cy, cy)); self.paint(blend((255, 190, 44), (176, 62, 16), .5, .8), ring)
        lit = ImageChops.subtract(arch(a, cy, cy), arch(a-(a-b)*.4, cy, cy)); self.paint((255, 226, 120), ImageChops.multiply(lit, ImageChops.invert(self.half)))
        if self.small: return
        wide = max(26, px*BOLD[self.size]); mid, tall = (a+b)/2, (a-b)*.40
        def runes(d):
            for s in rune_strokes():
                line = [(C+math.cos(t)*(mid+f*tall), cy+math.sin(t)*(mid+f*tall)) for t, f in s]; d.line(line, fill=255, width=round(wide))
                for x, y in line: d.ellipse((x-wide/2, y-wide/2, x+wide/2, y+wide/2), fill=255)
        deep = min(1, max(0, (self.size-24)/40))**1.25      # from gold behind the runes to the band's real dark stone
        ground = blend(mix((214, 134, 20), (44, 36, 46), deep), mix((120, 44, 18), (46, 34, 36), deep), .5, .8)
        self.paint(Image.composite(blend((255, 206, 70), (240, 104, 28), .5, .8), ground, mask(runes)), ring)
        self.paint(blend((232, 230, 234), (110, 84, 80), .42, .66), boxes((C-R-px, cy, C-r, cy+px-1), (C+r, cy, C+R+px, cy+px-1)))      # the legs' caps

    def embers(self):
        """Glowing cracks in the burnt half."""
        r, cy = self.r, self.cy; w = round(max(30, .95*self.px)); k = self.R-r; x = C+r
        def cracks(d):
            for line in ([(.95, 830), (.35, 960), (.7, 1090), (.15, 1210)], [(.7, 1300), (.3, 1420), (.6, 1536)]): d.line([(x+k*f, y) for f, y in line], fill=255, width=w, joint='curve')
            for t0, t1 in ((-52, -40), (-24, -8)):
                d.line([(C+math.cos(math.radians(t))*(r+k*f), cy+math.sin(math.radians(t))*(r+k*f)) for t, f in ((t0, .95), ((t0+t1)/2, .45), (t1, .8))], fill=255, width=w, joint='curve')
        self.paint((255, 104, 20), ImageChops.multiply(mask(cracks), self.half))

    def planet(self):
        """The planet in the opening: drawn when small, else the render of it."""
        r, cy, inner = self.r, self.cy, self.inner; self.paint(blend((30, 140, 255), (255, 110, 24), .5, .82), self.hole); self.paint((3, 5, 14), inner); air = max(30, .9*self.px)
        if self.small:
            x, y, q = C-190, 1400, 740; ball = ImageChops.multiply(inner, disc(x, y, q)); self.paint((130, 224, 255), ball)
            sea = ImageChops.multiply(ball, disc(x-air*.35, y+air, q)); self.paint((0, 112, 226), sea)
            for shape, colour in ((LAND, (72, 190, 44)), (TAIL, (16, 104, 34))):
                self.paint(colour, ImageChops.multiply(sea, mask(lambda d: d.polygon([(C+u*r, cy+v*r) for u, v in shape], fill=255))))
            night = ImageChops.subtract(sea, disc(x+60, y-300, 640)).filter(ImageFilter.GaussianBlur(50)); self.paint((2, 26, 92), ImageChops.multiply(night, sea).point(lambda v: v*9//10))
        else:      # its colours strengthened to live through the shrinking
            k = (r-air)/241; world = render('planet').resize((round(1024*k), round(1024*k)), Image.LANCZOS); up = BRIGHT[self.size]
            world = Image.merge('RGB', [c.point(lambda v, f=f: min(255, round(255*(v/255*f)**.92))) for c, f in zip(world.split(), (.78*up, .9*up, 1.12*up))])
            full = flat(0); full.paste(ImageEnhance.Color(world).enhance(1.6), (round(C-512*k), round(cy-440*k))); self.paint(full, inner)
        self.paint((8, 5, 12), ImageChops.multiply(inner, across(C/Z, (C+r*.5)/Z)))      # it fades out to the right

    def light(self):
        """The burnt side's glow, coming in from the opening's edge."""
        r = self.r; side = across((C-r*.1)/Z, (C+r*.8)/Z); edge = ImageChops.invert(self.inner)
        room = Image.new('L', (Z*2, Z*2), 255); room.paste(edge, (Z//2, 0)); room.paste(edge.crop((0, Z-2, Z, Z)).resize((Z, Z)), (Z//2, Z))      # carried on below, so the foot doesn't glow
        near = room.resize((Z//2, Z//2)).filter(ImageFilter.GaussianBlur(r*.34/4)).resize((Z*2, Z*2)).crop((Z//2, 0, Z//2+Z, Z)).point(lambda v: min(255, round(v*1.5)))
        self.im = ImageChops.screen(self.im, Image.composite(flat((255, 96, 16)), flat(0), ImageChops.multiply(ImageChops.multiply(near, side), self.hole)))

    def lightning(self):
        """Some of the render's own bolts, larger the smaller the icon: what `-bolts` has that `-still` hasn't."""
        r = self.r; k = BOLT[self.size]*r/241; sky = flat(0); bolts = ImageChops.subtract(render('bolts'), render('still')).crop((270, 150, 754, 1024)); many = self.size >= 48
        top, burst, thin = (316, 62, 362, 192), (385, 188, 484, 288), (0, 572, 106, 612)
        for box, u, v in ((top, .54, -.95), (burst, 1., .06), (thin, 1., .92)) if many else ((top, .54, -.95), (thin, 1., .12)):      # each by its right side and top
            s = bolts.crop(box)
            if box == thin: s = s.transpose(Image.FLIP_LEFT_RIGHT).rotate(-12 if many else -32, expand=True, resample=Image.BICUBIC)      # level, it looks like a stray line
            s = s.resize((round(s.width*k), round(s.height*k)), Image.LANCZOS); one = flat(0); one.paste(s, (round(C+u*r-s.width), round(self.cy+v*r))); sky = ImageChops.lighter(sky, one)
        self.im = Image.composite(ImageChops.screen(self.im, sky), self.im, self.inner)

    def finished(self):
        R, cy, px, size = self.R, self.cy, self.px, self.size; shape, around = arch(R, cy, Z-px), arch(R+px, cy)
        if not self.small:      # the caps stick out
            shape = ImageChops.lighter(shape, boxes((C-R-px, cy, C+R+px, cy+px-1))); around = ImageChops.lighter(around, boxes((C-R-2*px, cy-px, C+R+2*px, cy+2*px-1)))
        im = Image.composite(self.im, flat(LINE), shape).resize((size, size), Image.LANCZOS)
        if not self.small: im = im.filter(ImageFilter.UnsharpMask(.6, 50, 0))
        im.putalpha(around.resize((size, size), Image.LANCZOS)); return im


def cut(size, line=1.4):
    """The render: the whole gate turning into the burnt one, with a dark line round it `line` finished pixels wide."""
    whole, burnt = render('whole', 'RGBA'), render('burnt', 'RGBA'); im = Image.composite(burnt, whole, across(.36, .64, whole.size))
    z = im.width; w = max(6, round(line*z/size)); im = im.resize((z-2*w, z-2*w), Image.LANCZOS)
    full = Image.new('RGBA', (z, z)); full.paste(im, (w, 2*w)); full.paste((0, 0, 0, 0), (0, z-w, z, z)); alpha = full.getchannel('A'); around = alpha      # room for the line all round
    for _ in range(w//4+1): around = around.filter(ImageFilter.MaxFilter(9))
    around = around.filter(ImageFilter.GaussianBlur(1.5)); im = Image.composite(full.convert('RGB'), Image.new('RGB', (z, z), LINE), alpha).resize((size, size), Image.LANCZOS)
    im.putalpha(around.resize((size, size), Image.LANCZOS)); return im


def at(size): return Drawing(size).finished() if size in DRAWN else cut(size)


def square(share, middle, size=1024):
    """The gate on a full dark square, for what shapes its own icons: `share` of its height, its own middle at `middle`."""
    gate = cut(size); gate = gate.crop(gate.getchannel('A').getbbox()); k = size*share/gate.height; gate = gate.resize((round(gate.width*k), round(gate.height*k)), Image.LANCZOS)
    im = Image.new('RGB', (size, size), DARK); im.paste(gate, (round((size-gate.width)/2), round(size*middle-gate.height/2)), gate); return im


def write():
    for size in DRAWN+RENDERED: at(size).save(f'{ICON}/icon-{size}.png', optimize=True)
    square(.80, .5).save(f'{ICON}/square-1024.png', optimize=True)      # corners rounded a little: iPhones and iPads
    square(.72, .47).save(f'{ICON}/round-1024.png', optimize=True)      # cut to a circle: Android and Discord


if __name__ == '__main__': write()
