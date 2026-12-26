"""The icon at every size: drawn simply up to 64 pixels, the render above."""
import math
from PIL import Image, ImageDraw, ImageFilter, ImageChops
Z = 1536; C = Z/2
BG, STONE, GOLD = (10, 8, 18), (240, 237, 230), (244, 190, 80)
def canvas(): return Image.new('RGB', (Z, Z), BG)
def mask(f):
    m = Image.new('L', (Z, Z), 0); f(ImageDraw.Draw(m)); return m
def disc(x, y, r): return lambda d: d.ellipse((x-r, y-r, x+r, y+r), fill=255)
def arch(r, cy, bottom=Z): return lambda d: (d.pieslice((C-r, cy-r, C+r, cy+r), 180, 360, fill=255), d.rectangle((C-r, cy-1, C+r, bottom), fill=255))
def gate(tier):
    im = canvas(); R, r = {0: (690, 452), 1: (640, 446)}[tier]; cy = {0: 742, 1: 700}[tier]
    im.paste(STONE, (0, 0), mask(arch(R, cy)))
    if tier == 1:
        im.paste((62, 66, 82), (0, 0), ImageChops.subtract(mask(arch(R-44, cy, cy)), mask(arch(r+52, cy, cy))))
        band = Image.new('L', (Z, Z), 0); d = ImageDraw.Draw(band); mid = (R-44+r+52)/2
        for a in range(-3, 4):      # gold marks where the runes are
            t = math.radians(-90+a*23); w = 50; dx, dy = math.cos(t), math.sin(t)
            d.line((C+dx*(mid-w), cy+dy*(mid-w), C+dx*(mid+w), cy+dy*(mid+w)), fill=255, width=34)
        im.paste(GOLD, (0, 0), band)
    hole = mask(arch(r, cy)); im.paste((58, 160, 255), (0, 0), hole)
    inner = mask(arch(r-(46 if tier == 0 else 30), cy)); im.paste((4, 6, 16), (0, 0), inner)
    # The world: a bright edge, sea, land, then night at the bottom left.
    x, y, q = {0: (C-230, 1440, 700), 1: (C-230, 1400, 690)}[tier]; edge = {0: 92, 1: 46}[tier]
    ball = ImageChops.multiply(inner, mask(disc(x, y, q))); im.paste((236, 250, 255), (0, 0), ball)
    sea = ImageChops.multiply(ball, mask(disc(x-edge*.35, y+edge, q))); im.paste((40, 160, 214), (0, 0), sea)
    land = [(-330, -470, 210, 130, -20), (-90, -330, 190, 150, 25), (250, -300, 170, 210, 30), (330, -20, 120, 150, 0)] if tier else [(-60, -330, 330, 170, 18)]
    L = Image.new('L', (Z, Z), 0)
    for lx, ly, w, h, turn in land:
        one = Image.new('L', (Z, Z), 0); ImageDraw.Draw(one).ellipse((x+lx-w, y+ly-h, x+lx+w, y+ly+h), fill=255); L = ImageChops.lighter(L, one.rotate(turn, center=(x+lx, y+ly)))
    im.paste((104, 172, 84), (0, 0), ImageChops.multiply(sea, L))
    if tier:
        night = ImageChops.subtract(sea, mask(disc(x+330, y-420, 800))).filter(ImageFilter.GaussianBlur(50)); im.paste((8, 22, 52), (0, 0), ImageChops.multiply(night, sea))
    return im
def at(size, render):
    """The icon at a size: two drawings for the small ones, the render above."""
    im = gate(0) if size <= 24 else gate(1) if size <= 64 else render
    im = im.resize((size, size), Image.LANCZOS); return im.filter(ImageFilter.UnsharpMask(.6, 60, 0)) if size > 24 else im
