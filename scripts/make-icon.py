# Draws assets/app.png and assets/app.ico: the ring badge of the tray icons
# (src/icon.rs), with one arc per colour, around a "U" for usage.
# Run from the repository root: uv run --with pillow scripts/make-icon.py
from PIL import Image, ImageDraw

EDGE = (16, 34, 79)
ARCS = [(91, 134, 232), (255, 205, 70), (18, 168, 184)]
WHITE = (255, 255, 255)
GAP = 7  # degrees on each side of an arc
SIZES = [16, 20, 24, 32, 40, 48, 64, 128, 256]


def draw(size):
    """The badge on a 32-unit grid, like src/icon.rs, drawn large and reduced."""
    unit = max(size * 8, 512) / 32
    image = Image.new("RGBA", (int(32 * unit),) * 2)
    canvas = ImageDraw.Draw(image)

    def box(x0, y0, x1, y1):
        return [x0 * unit, y0 * unit, x1 * unit, y1 * unit]

    canvas.ellipse(box(0, 0, 32, 32), fill=EDGE)
    for index, color in enumerate(ARCS):
        start = -90 + index * 120
        canvas.pieslice(box(1.5, 1.5, 30.5, 30.5), start + GAP, start + 120 - GAP, fill=color)
    canvas.ellipse(box(6, 6, 26, 26), fill=EDGE)

    # The U: two stems that end in half a ring.
    canvas.pieslice(box(11, 11.5, 21, 21.5), 0, 180, fill=WHITE)
    canvas.rectangle(box(11, 10, 21, 16.5), fill=WHITE)
    canvas.pieslice(box(14, 14.5, 18, 18.5), 0, 180, fill=EDGE)
    canvas.rectangle(box(14, 9, 18, 16.5), fill=EDGE)
    return image.resize((size, size), Image.LANCZOS)


images = [draw(size) for size in SIZES]
images[-1].save("assets/app.png")
images[-1].save("assets/app.ico", sizes=[(s, s) for s in SIZES], append_images=images[:-1])
