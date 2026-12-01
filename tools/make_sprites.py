# -*- coding: utf-8 -*-
"""Genera los sprites de la skin por defecto de Obby y los iconos de la app.

Solo usa Python 3 + Pillow. Todo el arte se dibuja aqui por codigo (sin arte externo).
Uso (desde la carpeta raiz del proyecto):  python tools/make_sprites.py
"""
import json
import os
from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SKIN_DIR = os.path.join(ROOT, "skins", "default")
ICON_DIR = os.path.join(ROOT, "src-tauri", "icons")

F = 32  # tamano de fotograma

# Paleta (cambiar aqui el naranja base)
MAIN = (0xF0, 0x70, 0x1E, 255)
LIGHT = (0xF9, 0x8A, 0x3F, 255)
SHADOW = (0xD6, 0x5E, 0x14, 255)
OUTLINE = (0x00, 0x00, 0x00, 255)
EYE = (0x1A, 0x1A, 0x1A, 255)


def rect(mask, x0, x1, y0, y1):
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            if 0 <= x < F and 0 <= y < F:
                mask.add((x, y))


def draw_frame(body_top=10, arm_l_dy=0, arm_r_dy=0, eyes="normal", eye_dx=0,
               dots=0, x_shift=0, y_shift=0):
    """Devuelve una imagen RGBA 32x32 con el personaje."""
    body = set()
    rect(body, 7, 24, body_top, 21)
    arms = set()
    rect(arms, 4, 6, 15 + arm_l_dy, 19 + arm_l_dy)
    rect(arms, 25, 27, 15 + arm_r_dy, 19 + arm_r_dy)
    legs = set()
    rect(legs, 11, 12, 22, 25)
    rect(legs, 19, 20, 22, 25)
    mask = body | arms | legs

    # contorno: dilatacion de 4 vecinos
    outline = set()
    for (x, y) in mask:
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            p = (x + dx, y + dy)
            if p not in mask:
                outline.add(p)

    px = {}
    for p in outline:
        px[p] = OUTLINE
    for p in mask:
        px[p] = MAIN
    # luz en la fila superior del cuerpo, sombra en la inferior y patas
    for x in range(7, 25):
        px[(x, body_top)] = LIGHT
        px[(x, 21)] = SHADOW
    for p in legs:
        px[p] = SHADOW
    for p in arms:
        if p[1] == max(q[1] for q in arms if q[0] == p[0]):
            px[p] = SHADOW

    # ojos (centros x=11 y x=20)
    for cx in (11, 20):
        if eyes == "normal":
            for y in range(14, 17):
                px[(cx + eye_dx, y)] = EYE
        elif eyes == "blink":
            for x in range(cx - 1, cx + 2):
                px[(x, 15)] = EYE
        elif eyes == "happy":
            for p in ((cx - 1, 15), (cx, 14), (cx + 1, 15)):
                px[p] = EYE
        elif eyes == "x":
            for p in ((cx - 1, 14), (cx + 1, 14), (cx, 15), (cx - 1, 16), (cx + 1, 16)):
                px[p] = EYE

    # puntos de "pensando" sobre la cabeza
    for i in range(dots):
        x0 = 12 + i * 3
        for y in (4, 5):
            for x in (x0, x0 + 1):
                px[(x, y)] = MAIN

    img = Image.new("RGBA", (F, F), (0, 0, 0, 0))
    for (x, y), c in px.items():
        nx, ny = x + x_shift, y + y_shift
        if 0 <= nx < F and 0 <= ny < F:
            img.putpixel((nx, ny), c)
    return img


def strip(frames):
    out = Image.new("RGBA", (F * len(frames), F), (0, 0, 0, 0))
    for i, fr in enumerate(frames):
        out.paste(fr, (i * F, 0))
    return out


def build():
    os.makedirs(SKIN_DIR, exist_ok=True)
    os.makedirs(ICON_DIR, exist_ok=True)

    idle = [
        draw_frame(),
        draw_frame(body_top=9),
        draw_frame(body_top=9),
        draw_frame(eyes="blink"),
    ]
    thinking = [
        draw_frame(eye_dx=-1, arm_l_dy=-1, dots=0),
        draw_frame(eye_dx=1, arm_r_dy=-1, dots=1),
        draw_frame(eye_dx=-1, arm_l_dy=-1, dots=2),
        draw_frame(eye_dx=1, arm_r_dy=-1, dots=3),
    ]
    success = [
        draw_frame(eyes="happy", arm_l_dy=-3, arm_r_dy=-3, y_shift=s)
        for s in (0, -3, -5, -2)
    ]
    error = [draw_frame(eyes="x", x_shift=s) for s in (-1, 1, -1, 1)]

    anims = {"idle": (idle, 2), "thinking": (thinking, 4),
             "success": (success, 6), "error": (error, 6)}
    manifest = {"name": "default", "version": 1, "provider": "claude",
                "frame_size": F, "animations": {}}
    for name, (frames, fps) in anims.items():
        strip(frames).save(os.path.join(SKIN_DIR, name + ".png"))
        manifest["animations"][name] = {"sheet": name + ".png",
                                        "frames": len(frames), "fps": fps}
    with open(os.path.join(SKIN_DIR, "skin.json"), "w", encoding="utf-8") as f:
        json.dump(manifest, f, indent=2)
        f.write("\n")

    # Iconos: fotograma 0 de idle escalado x8 (vecino mas cercano)
    big = idle[0].resize((256, 256), Image.NEAREST)
    big.save(os.path.join(ICON_DIR, "icon.png"))
    big.save(os.path.join(ICON_DIR, "128x128@2x.png"))
    idle[0].resize((128, 128), Image.NEAREST).save(os.path.join(ICON_DIR, "128x128.png"))
    idle[0].save(os.path.join(ICON_DIR, "32x32.png"))
    big.save(os.path.join(ICON_DIR, "icon.ico"),
             sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
    print("Sprites e iconos generados.")


if __name__ == "__main__":
    build()
