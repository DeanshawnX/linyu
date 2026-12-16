"""Regenerate the Liquid Glass sky-blue backdrop and supersampled app mark."""
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw

out = Path(__file__).resolve().parents[1] / "assets"

# 1. Liquid Glass sky-blue & aurora mesh backdrop (600x360 RGBA)
W, H = 600, 360
y, x = np.mgrid[0:H, 0:W]
x = x / (W - 1)
y = y / (H - 1)

# Clean glacial white-blue base
im = np.zeros((*x.shape, 3), dtype=np.float64) + np.array([237.0, 244.0, 255.0])

# Soft flowing aurora mesh blobs (sky blue, glacier cyan, subtle periwinkle, cobalt mist)
blobs = [
    (0.08, 0.06, 0.28, 0.34, np.array([174.0, 216.0, 255.0]), 0.82),  # top-left sky blue
    (0.92, -0.05, 0.36, 0.32, np.array([162.0, 226.0, 255.0]), 0.78), # top-right glacial cyan
    (0.62, 0.42, 0.34, 0.30, np.array([216.0, 212.0, 255.0]), 0.58),  # mid-right soft lavender
    (0.16, 0.96, 0.38, 0.30, np.array([182.0, 232.0, 252.0]), 0.72),  # bottom-left aqua mist
    (0.94, 0.98, 0.36, 0.32, np.array([178.0, 206.0, 255.0]), 0.78),  # bottom-right cobalt glow
    (0.42, 0.14, 0.22, 0.20, np.array([255.0, 255.0, 255.0]), 0.52),  # upper airy highlight
]
for x0, y0, sx, sy, col, strength in blobs:
    k = (strength * np.exp(-((x - x0) ** 2 / sx + (y - y0) ** 2 / sy)))[:, :, None]
    im = im * (1.0 - k) + col * k

# Flowing curved glass refraction caustics (broad luminous ribbons)
d1 = np.sqrt(((x - 1.02) / 0.72) ** 2 + ((y + 0.28) / 0.86) ** 2) - 1.0
c1 = (0.38 * np.exp(-((d1 / 0.055) ** 2)))[:, :, None]
im = im * (1.0 - c1) + 255.0 * c1

d2 = np.sqrt(((x + 0.18) / 0.68) ** 2 + ((y - 1.24) / 0.82) ** 2) - 1.0
c2 = (0.30 * np.exp(-((d2 / 0.065) ** 2)))[:, :, None]
im = im * (1.0 - c2) + 255.0 * c2

im = np.clip(im, 0, 255)
rgba = np.dstack((im, np.full((H, W), 255.0))).astype("uint8")
out.joinpath("water.rgba").write_bytes(rgba.tobytes())

# 1b. Dark obsidian Liquid Glass aurora mesh backdrop (600x360 RGBA)
dim = np.zeros((*x.shape, 3), dtype=np.float64) + np.array([11.0, 17.0, 32.0])
dark_blobs = [
    (0.10, 0.08, 0.30, 0.34, np.array([22.0, 74.0, 158.0]), 0.72),   # deep cobalt top-left
    (0.90, 0.02, 0.34, 0.32, np.array([14.0, 116.0, 168.0]), 0.60),  # arctic cyan top-right
    (0.60, 0.48, 0.36, 0.32, np.array([76.0, 48.0, 156.0]), 0.48),   # cosmic violet mid
    (0.14, 0.94, 0.38, 0.32, np.array([18.0, 96.0, 148.0]), 0.56),   # deep teal bottom-left
    (0.92, 0.96, 0.36, 0.32, np.array([32.0, 68.0, 164.0]), 0.66),   # sapphire bottom-right
]
for x0, y0, sx, sy, col, strength in dark_blobs:
    k = (strength * np.exp(-((x - x0) ** 2 / sx + (y - y0) ** 2 / sy)))[:, :, None]
    dim = dim * (1.0 - k) + col * k

dc1 = (0.20 * np.exp(-((d1 / 0.055) ** 2)))[:, :, None]
dim = dim * (1.0 - dc1) + np.array([140.0, 200.0, 255.0]) * dc1
dc2 = (0.14 * np.exp(-((d2 / 0.065) ** 2)))[:, :, None]
dim = dim * (1.0 - dc2) + np.array([168.0, 180.0, 255.0]) * dc2
dim = np.clip(dim, 0, 255)
drgba = np.dstack((dim, np.full((H, W), 255.0))).astype("uint8")
out.joinpath("water_dark.rgba").write_bytes(drgba.tobytes())

# 2. Supersampled sky-blue Liquid Glass app mark (192x192 RGBA)
S = 8
image = Image.new("RGBA", (192 * S, 192 * S), (0, 0, 0, 0))

# Back glacial-blue translucent bubble
back_layer = Image.new("RGBA", image.size, (0, 0, 0, 0))
d = ImageDraw.Draw(back_layer)
bx, by, bw, bh = 74, 76, 88, 64
d.rounded_rectangle((bx * S, by * S, (bx + bw) * S, (by + bh) * S), radius=27 * S, fill=(125, 194, 255, 232))
a = bx + bw - 30
verts = [(a, by + bh - 7), (a + 19, by + bh - 7), (a + 19, by + bh + 10)]
d.polygon([(px * S, py * S) for px, py in verts], fill=(125, 194, 255, 232))
image = Image.alpha_composite(image, back_layer)

# Front cobalt/sky-blue bubble
front_layer = Image.new("RGBA", image.size, (0, 0, 0, 0))
d = ImageDraw.Draw(front_layer)
fx, fy, fw, fh = 21, 42, 108, 77
d.rounded_rectangle((fx * S, fy * S, (fx + fw) * S, (fy + fh) * S), radius=27 * S, fill=(10, 122, 255, 255))
a = fx + 18
verts = [(a, fy + fh - 7), (a + 19, fy + fh - 7), (a, fy + fh + 10)]
d.polygon([(px * S, py * S) for px, py in verts], fill=(10, 122, 255, 255))
# Specular glass sheen along top of front bubble
d.rounded_rectangle(((fx + 10) * S, (fy + 5) * S, (fx + fw - 10) * S, (fy + 22) * S), radius=10 * S, fill=(255, 255, 255, 48))
image = Image.alpha_composite(image, front_layer)

# Three crisp white dots
d = ImageDraw.Draw(image)
for cx in (52, 74, 96):
    d.ellipse(((cx - 4.5) * S, 76.5 * S, (cx + 4.5) * S, 85.5 * S), fill=(255, 255, 255, 245))

out.joinpath("mark.rgba").write_bytes(image.resize((192, 192), Image.Resampling.LANCZOS).tobytes())
image.save(
    out.joinpath("app.ico"),
    format="ICO",
    sizes=[(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
)
print("Regenerated water.rgba, water_dark.rgba, mark.rgba, and app.ico")
