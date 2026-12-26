"""Every finished picture, cut from the one tall render: its top 3:1 is the banner, wider shapes lose floor."""
import os, random
from PIL import Image, ImageDraw, ImageFont, ImageFilter, ImageChops
import icons
SRC, OUT = '../out/hall-final.png', '../out/finals'; os.makedirs(OUT, exist_ok=True)
M = Image.open(SRC).convert('RGB'); W, H = M.size; TOP = W//3
def falls(at):      # the floor sinks into the dark below the banner
    a, b = TOP*1.12, H; t = max(0, (at-a)/(b-a)); return 1-.78*t**.75
shade = Image.new('L', (1, H)); shade.putdata([round(255*falls(y)) for y in range(H)])
hall = ImageChops.multiply(M, Image.merge('RGB', [shade.resize((W, H))]*3))
def cut(ratio): return hall.crop((0, 0, W, round(W/ratio)))
def save(im, name, size=None):
    im = im.resize(size, Image.LANCZOS) if size else im; im.save(f'{OUT}/{name}.png', optimize=True); return im
def letters(k):      # the render, its edges smoothed by the much finer mask it was made from
    n = Image.open(f'../out/names/name-{k}.png').convert('RGBA'); m = Image.open(f'../names/{k}-mask.png'); m = m.crop((0, m.height%3, n.width*3, m.height)).resize(n.size, Image.BOX)
    n.putalpha(ImageChops.darker(n.getchannel('A'), m)); return n.crop(n.getbbox())
NAME, LINE = letters('stacked'), letters('line')
def lay(im, n, width, cx, cy):      # the name in 3D gold, on a soft dark patch
    n = n.resize((round(width), round(n.height*width/n.width)), Image.LANCZOS); at = (round(cx-n.width/2), round(cy-n.height/2)); r = width/45; p = round(r*3)
    q = Image.new('L', (n.width+2*p, n.height+2*p)); q.paste(n.getchannel('A'), (p, p)); q = q.filter(ImageFilter.GaussianBlur(r)).point(lambda v: min(225, int(v*1.2)))
    im.paste((0, 0, 0), (at[0]-p, at[1]-p), q); im.paste(n, at, n); return im
def named(name):
    im = Image.open(f'{OUT}/{name}.png').convert('RGB'); k = im.width/3000; lay(im, NAME, 580*k, 2033*k, 160*k).save(f'{OUT}/{name}-name.png', optimize=True)
NAME.save(f'{OUT}/name-stacked.png', optimize=True); LINE.resize((1600, round(LINE.height*1600/LINE.width)), Image.LANCZOS).save(f'{OUT}/name-line.png', optimize=True)
save(M.crop((0, 0, W, TOP)), 'banner-3000x1000'); named('banner-3000x1000')
save(cut(16/9), 'discord-1920x1080', (1920, 1080)); named('discord-1920x1080')
save(cut(2), 'link-preview-1280x640', (1280, 640)); named('link-preview-1280x640')
title = save(cut(4/3), 'title-screen-2560x1920', (2560, 1920))
for q in range(88, 50, -4):
    title.save(f'{OUT}/title-screen-2560x1920.jpg', quality=q, optimize=True, progressive=False)
    if os.path.getsize(f'{OUT}/title-screen-2560x1920.jpg') < 400_000: break
print('title screen quality', q, os.path.getsize(f'{OUT}/title-screen-2560x1920.jpg')//1000, 'KB')
logo = Image.open('../out/logo-gate-final.png').convert('RGB'); logo.save('../icon/icon-1024.png', optimize=True)
for z in (16, 24, 32, 48, 64, 128, 256, 512):
    icons.at(z, logo).save(f'../icon/icon-{z}.png')

# The copies the repository serves: the banner on the wiki and README, and the web page's link preview.
def small(name, to, size, most):
    im = Image.open(f'{OUT}/{name}.png').convert('RGB').resize(size, Image.LANCZOS)
    for q in range(90, 50, -2):
        im.save(to, quality=q, optimize=True, progressive=True)
        if os.path.getsize(to) < most: break
    print(to, 'quality', q, os.path.getsize(to)//1000, 'KB')
os.makedirs('../../../docs/assets/art', exist_ok=True)
small('banner-3000x1000-name', '../../../docs/assets/art/banner.jpg', (1800, 600), 250_000)
small('link-preview-1280x640-name', '../../../web/link-preview.jpg', (1280, 640), 250_000)
small('link-preview-1280x640-name', '../../../docs/assets/art/link-preview.jpg', (1280, 640), 250_000)
import title_pictures      # the game's own title screen pictures

# How the title screen fits real windows: pinned to the top, filling the width, never wider than 3:1.
def screen(w, h):
    s = Image.new('RGB', (w, h)); d = ImageDraw.Draw(s); rnd = random.Random(4)
    for _ in range(w*h//9000):
        b = int(40+rnd.random()**5*170); d.point((rnd.randrange(w), rnd.randrange(h)), fill=(b, b, b))
    pw = max(min(w, 3*h), round(h*4/3)); im = title.resize((pw, round(pw*3/4)), Image.LANCZOS); m = Image.new('L', im.size, 255)
    if pw < w:      # the ends melt into the stars
        e = round(pw*.07); g = Image.new('L', (pw, 1)); g.putdata([round(255*min(1, x/e, (pw-1-x)/e)) for x in range(pw)]); m = g.resize(im.size)
    s.paste(im, ((w-pw)//2, 0), m)
    lay(s, LINE, min(w*.58, h*.95), w/2, h*.115)
    u = h/1080; bw, bh = 330*u, 56*u; F = ImageFont.truetype('../../../crates/client/assets/fonts/Lexend-Variable.ttf', round(26*u)); d = ImageDraw.Draw(s, 'RGBA'); y0 = h*.36
    d.rounded_rectangle((w/2-bw/2-26*u, y0-26*u, w/2+bw/2+26*u, y0+6*68*u+14*u), 14*u, fill=(12, 12, 18, 215), outline=(90, 90, 104, 255))
    for i, l in enumerate(('Play', 'Characters', 'Online', 'Settings', 'Credits', 'Quit')):
        y = y0+i*68*u; d.rounded_rectangle((w/2-bw/2, y, w/2+bw/2, y+bh), 8*u, fill=(46, 47, 58, 255)); d.text((w/2, y+bh/2), l, font=F, fill=(236, 236, 240), anchor='mm')
    return s
F = ImageFont.truetype('../../../crates/client/assets/fonts/Lexend-Variable.ttf', 22)
S = Image.new('RGB', (1800, 1580), (44, 46, 54)); d = ImageDraw.Draw(S)
for w, h, x, y, k, what in ((1920, 1080, 30, 50, 860, 'Desktop, 16:9'), (1024, 768, 920, 50, 645, 'Tablet, 4:3'), (2340, 1080, 30, 600, 860, 'Phone, 19.5:9'), (2560, 1080, 920, 600, 850, 'Ultrawide, 21:9'), (3840, 1080, 30, 1060, 1740, 'Super ultrawide, 32:9: the picture stops at 3:1 and melts into stars')):
    im = screen(w, h).resize((k, round(k*h/w)), Image.LANCZOS); S.paste(im, (x, y)); d.text((x, y-34), what, font=F, fill=(230, 230, 236))
S.crop((0, 0, 1800, 1580)).save(f'{OUT}/screens.png')
