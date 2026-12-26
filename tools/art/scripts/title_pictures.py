"""The title screen's pictures as the game holds them: the Hall, and the name, small enough to build into the program.
`python title_pictures.py [folder of finished pictures]`; `finals.py` runs it too."""
import os, shutil, sys
from PIL import Image
OUT = sys.argv[1] if len(sys.argv) > 1 else '../out/finals'
TO = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../../crates/client/assets/title')
WIDTH = 1200      # `NAME_SHAPE` in the game's loading_screen/name.rs is this by its height
os.makedirs(TO, exist_ok=True)
shutil.copyfile(f'{OUT}/title-screen-2560x1920.jpg', f'{TO}/hall.jpg')
n = Image.open(f'{OUT}/name-line.png').convert('RGBA'); n = n.resize((WIDTH, round(n.height*WIDTH/n.width)), Image.LANCZOS)
a = n.getchannel('A'); six = n.convert('RGB').point(lambda v: (v & 0xFC) | (v >> 6)); six.putalpha(a)      # 6 bits a colour: a third smaller, looking the same
Image.composite(six, Image.new('RGBA', n.size), a.point(lambda v: 255 if v else 0)).save(f'{TO}/name.png', optimize=True)
for f in ('hall.jpg', 'name.png'):
    print(f, Image.open(f'{TO}/{f}').size, os.path.getsize(f'{TO}/{f}')//1000, 'KB')
