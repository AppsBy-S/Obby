# -*- coding: utf-8 -*-
"""Crea una skin de Obby a partir de una sola imagen PNG con transparencia.

Uso:  python tools/skin_desde_imagen.py <imagen.png> <nombre> <carpeta_salida>

- Detecta si la imagen está ampliada (x2, x3, x4) y la reduce a su tamaño real.
- Recorta el personaje y lo coloca abajo y centrado en un fotograma cuadrado.
- Genera las cuatro animaciones a partir de esa imagen: reposo (respira),
  pensando (respira + 1, 2, 3 puntos), éxito (salta) y error (tiembla).
"""
import json
import os
import sys
from PIL import Image


def native(im):
    w, h = im.size
    for k in (4, 3, 2):
        if w % k or h % k:
            continue
        if all(im.getpixel((x, y)) == im.getpixel((x - x % k, y - y % k))
               for x in range(w) for y in range(h)):
            return im.resize((w // k, h // k), Image.NEAREST)
    return im


def build(src, name, out):
    im = native(Image.open(src).convert("RGBA"))
    spr = im.crop(im.getbbox())
    w, h = spr.size
    frame = max(32, ((max(w, h + 10) + 8 + 7) // 8) * 8)  # múltiplo de 8 con margen
    x0 = (frame - w) // 2
    y0 = frame - h - 4
    # color de los puntos: el más frecuente del personaje
    colors = {}
    for px in (spr.getpixel((x, y)) for y in range(h) for x in range(w)):
        if px[3] == 255:
            colors[px] = colors.get(px, 0) + 1
    dot = max(colors, key=colors.get)

    def f(dx=0, dy=0, dots=0):
        img = Image.new("RGBA", (frame, frame), (0, 0, 0, 0))
        img.paste(spr, (x0 + dx, y0 + dy), spr)
        for i in range(dots):
            for x in range(2):
                for y in range(2):
                    img.putpixel((frame // 2 - 6 + i * 5 + x, 2 + y), dot)
        return img

    anims = {
        "idle": ([f(), f(dy=-1), f(dy=-1), f()], 2),
        "thinking": ([f(), f(dy=-1, dots=1), f(dots=2), f(dy=-1, dots=3)], 4),
        "success": ([f(dy=d) for d in (0, -3, -5, -2)], 6),
        "error": ([f(dx=d) for d in (-1, 1, -1, 1)], 6),
    }
    os.makedirs(out, exist_ok=True)
    manifest = {"name": name, "version": 1, "provider": "claude",
                "frame_size": frame, "animations": {}}
    for n, (frames, fps) in anims.items():
        sheet = Image.new("RGBA", (frame * len(frames), frame), (0, 0, 0, 0))
        for i, fr in enumerate(frames):
            sheet.paste(fr, (i * frame, 0))
        sheet.save(os.path.join(out, n + ".png"))
        manifest["animations"][n] = {"sheet": n + ".png", "frames": len(frames), "fps": fps}
    with open(os.path.join(out, "skin.json"), "w", encoding="utf-8") as fh:
        json.dump(manifest, fh, indent=2)
        fh.write("\n")
    print("Skin creada en", out, "- fotograma", frame, "px")


if __name__ == "__main__":
    if len(sys.argv) != 4:
        print(__doc__)
        sys.exit(1)
    build(sys.argv[1], sys.argv[2], sys.argv[3])
