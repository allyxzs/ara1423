#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif (PIL only, offline, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#a3e635"; ACCENT2 = "#22d3ee"; TITLE = "ARA 1423 · Orbit Transfer Calculator"; BIG = "3.85 km/s"; BIGLABEL = "Hohmann Δv · LEO→GEO"; HERO = "board"
def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2], 16) for i in (1, 3, 5))
def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (7, 11, 18)); d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(7+int(8*y/H), 11+int(10*y/H), 18+int(16*y/H)))
    d.ellipse([-200, -260, 380, 300], fill=hx(ACCENT)+(46,))
    d.ellipse([860, 430, 1400, 920], fill=hx(ACCENT2)+(38,))
    d.rounded_rectangle([48, 36, 620, 92], 28, fill=(255,255,255,18), outline=(255,255,255,45))
    d.text((72, 50), TITLE, font=font(26, True), fill=(240, 246, 251))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i*72
        d.rounded_rectangle([x, 36, x+60, 92], 28, fill=hx(ACCENT) if i == 0 else (255,255,255,20))
        d.text((x+15, 52), lab, font=font(20, True), fill=(16,19,26) if i == 0 else (220,232,242))
    d.rounded_rectangle([48, 130, 1152, 690], 32, fill=(255,255,255,14), outline=(255,255,255,50), width=2)
    if HERO == "tower":
        x0, y0, x1, y1 = 170, 200, 270, 640
        d.rounded_rectangle([x0, y0, x1, y1], 40, outline=hx(ACCENT), width=4)
        lvl = 0.45 + 0.4*t
        d.rounded_rectangle([x0+10, y1-(y1-y0)*lvl, x1-10, y1-10], 30, fill=hx(ACCENT)+(225,))
        for i in range(6):
            yy = y1 - i*(y1-y0)/5
            d.line([(x0-26, yy), (x0, yy)], fill=(255,255,255,160), width=3)
        d.polygon([(300, y1-(y1-y0)*lvl), (352, y1-(y1-y0)*lvl-18), (352, y1-(y1-y0)*lvl+18)], fill=hx(ACCENT2))
    elif HERO == "board":
        cx, cy = 380, 410
        d.ellipse([cx-34, cy-34, cx+34, cy+34], fill=hx(ACCENT))
        for r in (90, 170):
            d.ellipse([cx-r, cy-r, cx+r, cy+r], outline=(255,255,255,90), width=2)
        pts = [(cx+170*math.cos(th), cy+128*math.sin(th)) for th in [i/60*2*math.pi for i in range(61)]]
        d.line(pts, fill=hx(ACCENT), width=5)
        th = -0.6 + 2.4*t
        d.ellipse([cx+170*math.cos(th)-11, cy+128*math.sin(th)-11, cx+170*math.cos(th)+11, cy+128*math.sin(th)+11], fill=hx(ACCENT2))
    elif HERO == "stage":
        d.ellipse([430, 330, 590, 490], fill=hx(ACCENT))
        d.ellipse([400, 300, 620, 520], outline=(255,255,255,90), width=2)
        pts = []
        for i in range(81):
            u = i/80
            x = 90 + 560*u
            y = 210 + 330*u*u - 60*math.sin(u*math.pi) + 90*u**3
            pts.append((x, y))
        d.line(pts, fill=hx(ACCENT2), width=6)
        i = int(80*t); x, y = pts[i]
        d.ellipse([x-12, y-12, x+12, y+12], fill=(255,255,255))
    else:  # arc
        d.arc([150, 190, 650, 690], 180, 360, fill=(255,255,255,70), width=34)
        d.arc([150, 190, 650, 690], 180, 180+180*t, fill=hx(ACCENT), width=16)
        d.polygon([(340, 300), (460, 300), (438, 356), (362, 356)], fill=(255,255,255,40), outline=hx(ACCENT2), width=3)
        for dx in (-70, 0, 70):
            d.line([(400+dx, 280), (400+dx*1.7, 205)], fill=hx(ACCENT), width=5)
    d.text((700, 250), BIG, font=font(74, True), fill=(255,255,255))
    d.text((704, 345), BIGLABEL, font=font(27, True), fill=hx(ACCENT))
    for i, w in enumerate([330, 270, 380, 230]):
        y = 430 + i*56
        d.rounded_rectangle([700, y, 700+w, y+26], 13, fill=(255,255,255,26))
        d.rounded_rectangle([700, y, 700+w*(0.35+0.55*t), y+26], 13, fill=hx(ACCENT)+(210,))
    return img
def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.72).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i/11).resize((800, 500)) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")
if __name__ == "__main__":
    main()
