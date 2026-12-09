"""Draws the SubPicker logo: a screen with two subtitle lines and a pen writing the second one (editing),
on a sky -> teal -> emerald gradient tile.
Writes subpicker.ico (16-256), subpicker.png (256, window icon) and logo.png (96, sidebar mark). Run: python make_logo.py"""
from PIL import Image, ImageDraw
import math, os

HERE = os.path.dirname(os.path.abspath(__file__))
SS = 8  # supersampling

C1, C2, C3 = (0x38, 0xbd, 0xf8), (0x2d, 0xd4, 0xbf), (0x10, 0xb9, 0x81)


def gradient(S):
    """top-left amber -> coral -> bottom-right pink"""
    small = 64
    g = Image.new('RGBA', (small, small))
    px = g.load()
    for y in range(small):
        for x in range(small):
            t = (x * 0.45 + y) / (1.45 * (small - 1))
            a, b, k = (C1, C2, t / 0.5) if t < 0.5 else (C2, C3, (t - 0.5) / 0.5)
            px[x, y] = tuple(int(a[i] + (b[i] - a[i]) * k) for i in range(3)) + (255,)
    return g.resize((S, S), Image.BILINEAR)


DARK = (0x0b, 0x14, 0x20, 255)
WHITE = (255, 255, 255, 255)
CREAM = (0xff, 0xe2, 0x8a, 255)


def pen(d, u, tip, ang_deg, length, width, outline):
    """pencil whose point is at tip, body going up-right at ang_deg; drawn with a dark outline"""
    a = math.radians(ang_deg)
    ax, ay = math.cos(a), -math.sin(a)          # along the pen, from tip to the end
    nx, ny = -ay, ax                            # across
    def P(t, s):
        return (tip[0] + (ax * t + nx * s) * u, tip[1] + (ay * t + ny * s) * u)
    h = width / 2
    cone, ferrule = width * 1.25, width * 0.55
    parts = [
        ([P(0, 0), P(cone, -h), P(cone, h)], (0xf3, 0xd2, 0xa6, 255)),                         # wood cone
        ([P(cone, -h), P(length - ferrule - width * 0.6, -h), P(length - ferrule - width * 0.6, h), P(cone, h)], WHITE),  # body
        ([P(length - ferrule - width * 0.6, -h), P(length - width * 0.6, -h), P(length - width * 0.6, h), P(length - ferrule - width * 0.6, h)], (0x9b, 0x9a, 0xa6, 255)),  # ferrule
        ([P(length - width * 0.6, -h), P(length, -h), P(length, h), P(length - width * 0.6, h)], (0xff, 0x7d, 0x9c, 255)),  # eraser
        ([P(0, 0), P(cone * 0.38, -h * 0.38), P(cone * 0.38, h * 0.38)], DARK),                 # graphite point
    ]
    if outline:
        o = 2.6
        d.polygon([P(-o * 0.9, 0), P(cone, -h - o), P(length + o, -h - o), P(length + o, h + o), P(cone, h + o)], fill=DARK)
    for poly, col in parts:
        d.polygon(poly, fill=col)
    # body stripe for a bit of depth
    d.line([P(cone + 1, h * 0.35), P(length - ferrule - width * 0.6 - 1, h * 0.35)], fill=(0xe4, 0xe0, 0xea, 255), width=max(1, int(width * 0.18 * u)))


def draw(n):
    small = n < 32
    S = n * SS
    u = S / 100.0
    img = Image.new('RGBA', (S, S), (0, 0, 0, 0))
    m = 6 * u if n >= 32 else 1 * u   # transparent padding like other Windows icons
    mask = Image.new('L', (S, S), 0)
    ImageDraw.Draw(mask).rounded_rectangle([m, m, S - 1 - m, S - 1 - m], radius=20 * u, fill=255)
    img.paste(gradient(S), (0, 0), mask)
    d = ImageDraw.Draw(img)
    # screen with two centred subtitle lines
    if small:
        d.rounded_rectangle([7 * u, 7 * u, 93 * u, 93 * u], radius=15 * u, fill=DARK)  # thin gradient frame
        d.rounded_rectangle([20 * u, 44 * u, 80 * u, 54 * u], radius=5 * u, fill=WHITE)
        d.rounded_rectangle([20 * u, 60 * u, 52 * u, 69 * u], radius=4.5 * u, fill=CREAM)
        pen(d, u, (56 * u, 66 * u), 45, 50, 13, outline=True)
    else:
        d.rounded_rectangle([12 * u, 12 * u, 88 * u, 88 * u], radius=14 * u, fill=DARK)  # thin gradient frame
        cx, cy = 50 * u, 33 * u  # small play mark
        d.polygon([(cx - 5 * u, cy - 7 * u), (cx - 5 * u, cy + 7 * u), (cx + 7 * u, cy)], fill=C2 + (255,))
        d.rounded_rectangle([22 * u, 49 * u, 78 * u, 56 * u], radius=3.5 * u, fill=WHITE)
        d.rounded_rectangle([22 * u, 62 * u, 50 * u, 69 * u], radius=3.5 * u, fill=CREAM)
        # pen writing the end of the second line
        pen(d, u, (54 * u, 67 * u), 45, 37, 11, outline=True)
    return img.resize((n, n), Image.LANCZOS)


def main():
    global C1, C2, C3, DARK
    sizes = [16, 20, 24, 32, 40, 48, 64, 128, 256]
    imgs = [draw(s) for s in sizes]          # exe / window icon: the default (Midnight teal) colours
    imgs[-1].save(os.path.join(HERE, 'subpicker.ico'), sizes=[(s, s) for s in sizes], append_images=imgs[:-1])
    imgs[-1].save(os.path.join(HERE, 'subpicker.png'))
    draw(96).save(os.path.join(HERE, 'logo.png'))
    sheet = Image.new('RGBA', (sum(sizes) + 20 * len(sizes) + 20, 300), (0x0c, 0x0c, 0x0f, 255))
    x = 20
    for im in imgs:
        sheet.paste(im, (x, 280 - im.size[1]), im)
        x += im.size[0] + 20
    sheet.save(os.path.join(HERE, 'logo_preview.png'))
    # in-app logo for every theme (top bar), in that theme's colours
    from themes import THEMES
    keep = (C1, C2, C3, DARK)
    for key, _name, _cols, g, dark in THEMES:
        C1, C2, C3 = [((c >> 16) & 255, (c >> 8) & 255, c & 255) for c in g]
        DARK = ((dark >> 16) & 255, (dark >> 8) & 255, dark & 255, 255)
        draw(96).save(os.path.join(HERE, f'logo_{key}.png'))
    C1, C2, C3, DARK = keep


if __name__ == '__main__':
    main()
