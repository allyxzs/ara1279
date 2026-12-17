#!/usr/bin/env python3
"""Generate print.png and demo.gif for ARA 1279 (PIL only, offline).

Old-gold dark glass dashboard with scenario sliders as the hero
component, mirroring the real web UI.
"""
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
GOLD = (227, 185, 62)
DEEP = (138, 109, 31)
CREAM = (247, 234, 208)
MUTED = (203, 185, 138)


def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    path = f"/usr/share/fonts/truetype/dejavu/{name}"
    if os.path.exists(path):
        return ImageFont.truetype(path, size)
    return ImageFont.load_default()


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (20, 15, 4))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(20 + int(14 * y / H), 15 + int(10 * y / H), 4 + int(4 * y / H)))
    d.ellipse([-200, -240, 440, 300], fill=DEEP + (70,))
    d.ellipse([840, 430, 1380, 920], fill=GOLD + (42,))

    # Header pills
    d.rounded_rectangle([48, 34, 520, 90], 28, fill=(255, 240, 200, 18), outline=GOLD + (110,))
    d.text((74, 49), "ARA 1279 · Internal Training", font=font(25, True), fill=CREAM)
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 34, x + 60, 90], 28, fill=GOLD if i == 0 else (255, 240, 200, 22))
        d.text((x + 15, 50), lab, font=font(20, True), fill=(36, 26, 2) if i == 0 else CREAM)

    d.text((52, 112), "Scenario sliders", font=font(32, True), fill=CREAM)

    # Hero: slider panel (left)
    d.rounded_rectangle([48, 168, 700, 700], 32, fill=(255, 240, 200, 15), outline=GOLD + (90,), width=2)
    sliders = [
        ("Participants", "24", 0.12),
        ("Training hours", "16", 0.20),
        ("Facilitator / hour", "$180", 0.30),
        ("Participant cost / hour", "$38", 0.19),
        ("Productivity gain", f"{2.0 + 1.0 * t:.1f}%", 0.13 + 0.07 * t),
        ("Effect (months)", "9", 0.25),
    ]
    for i, (label, value, frac) in enumerate(sliders):
        y = 202 + i * 82
        d.text((84, y), label, font=font(21, True), fill=(243, 229, 189))
        d.rounded_rectangle([520, y - 6, 664, y + 30], 18, fill=(201, 162, 39, 40), outline=GOLD + (120,))
        tw = d.textlength(value, font=font(20, True))
        d.text((592 - tw / 2, y), value, font=font(20, True), fill=GOLD)
        x0, x1, ty = 84, 664, y + 48
        d.rounded_rectangle([x0, ty, x1, ty + 12], 6, fill=(255, 240, 200, 40))
        kx = x0 + (x1 - x0) * frac
        d.rounded_rectangle([x0, ty, kx, ty + 12], 6, fill=GOLD)
        d.ellipse([kx - 15, ty - 9, kx + 15, ty + 21], fill=(255, 233, 163), outline=CREAM, width=3)

    # Right: ROI hero card + numbers, animated with the gain slider
    roi = 33.0 + 66.5 * t
    d.rounded_rectangle([732, 168, 1152, 352], 30, fill=(138, 109, 31, 120), outline=GOLD + (200,), width=2)
    d.text((766, 192), "ROI · BASE SCENARIO", font=font(19, True), fill=(255, 233, 163))
    d.text((766, 226), f"{roi:.1f}%", font=font(76, True), fill=(255, 246, 221))
    d.rounded_rectangle([766, 312, 958, 342], 15, outline=(120, 210, 140, 220), width=2)
    d.text((786, 318), "positive return", font=font(17, True), fill=(167, 232, 176))

    cards = [("TOTAL COST", "$19,752"), ("COST / PERSON", "$823"),
             ("BENEFIT", "$39,398"), ("PAYBACK", "4.51 mo")]
    for i, (label, value) in enumerate(cards):
        x = 732 + (i % 2) * 216
        y = 376 + (i // 2) * 140
        d.rounded_rectangle([x, y, x + 204, y + 124], 26, fill=(255, 240, 200, 16), outline=GOLD + (80,))
        d.text((x + 22, y + 18), label, font=font(16, True), fill=MUTED)
        d.text((x + 22, y + 50), value, font=font(34, True), fill=CREAM)

    # Scenario strip
    for i, (label, value) in enumerate([("CONSERVATIVE", "-13.6%"), ("BASE", "99.5%"), ("OPTIMISTIC", "258.4%")]):
        x = 732 + i * 144
        sel = i == 1
        d.rounded_rectangle([x, 648, x + 132, 700], 20,
                            fill=(201, 162, 39, 70) if sel else (255, 240, 200, 14),
                            outline=GOLD + (220 if sel else 70,), width=2 if sel else 1)
        d.text((x + 14, 656), label, font=font(13, True), fill=MUTED)
        d.text((x + 14, 674), value, font=font(19, True), fill=CREAM)
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(1.0).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
