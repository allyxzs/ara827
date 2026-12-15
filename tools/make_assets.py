#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) a partir da saída
REAL de `./bin/ara827 demo` — BPM, frases e distância parseados na hora.
A cena é o estúdio de dança da UI: parede de espelho com reflexos,
barra de balé, assoalho de madeira e os 8 bailarinos dançando do
círculo para o V enquanto a contagem 1–8 avança."""
import math
import re
import subprocess
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

RAIZ = Path(__file__).resolve().parent.parent
L, A = 820, 460
FD = "/usr/share/fonts/truetype/dejavu/"
SERIF = lambda t: ImageFont.truetype(FD + "DejaVuSerif.ttf", t)        # noqa: E731
SERIF_B = lambda t: ImageFont.truetype(FD + "DejaVuSerif-Bold.ttf", t)  # noqa: E731
SERIF_I = lambda t: ImageFont.truetype(FD + "DejaVuSerif-Italic.ttf", t)  # noqa: E731

CORES = [(192, 57, 43), (36, 113, 163), (34, 153, 85), (183, 149, 11),
         (125, 60, 152), (202, 111, 30), (20, 143, 119), (169, 50, 38)]


def ler_demo():
    saida = subprocess.run(
        [str(RAIZ / "bin" / "ara827"), "demo"],
        capture_output=True, text=True, check=True, cwd=RAIZ,
    ).stdout
    bpm = re.search(r"(\d+) BPM", saida).group(1)
    dur = re.search(r"duração ([\d,]+) s", saida).group(1)
    dist = re.search(r"distância total dançada: ([\d,]+) m", saida).group(1)
    frases = re.findall(r"Frase \d: (.+?) \(energia", saida)
    if len(frases) != 4:
        sys.exit(f"demo inesperada: {len(frases)} frases parseadas")
    return {"bpm": bpm, "dur": dur, "dist": dist, "frases": frases}


def circulo(n=8):
    return [(5 + 3.4 * math.cos(math.tau * i / n - math.pi / 2),
             3 + 2.1 * math.sin(math.tau * i / n - math.pi / 2)) for i in range(n)]


def ve(n=8):
    return [(1.2 + 7.6 * i / (n - 1), 1.2 + 3.6 * (1 - abs(2 * i / (n - 1) - 1)))
            for i in range(n)]


def bailarino(d, x, y, cor, escala=1.0, reflexo=False):
    r = 9 * escala
    pele = (150, 160, 165) if reflexo else (138, 90, 59)
    d.ellipse([x - r, y - 52 * escala, x + r, y - 52 * escala + 2 * r], fill=pele)
    d.line([x, y - 34 * escala, x, y - 8 * escala], fill=cor, width=int(8 * escala))
    d.line([x, y - 28 * escala, x - 18 * escala, y - 40 * escala], fill=pele, width=int(5 * escala))
    d.line([x, y - 28 * escala, x + 18 * escala, y - 18 * escala], fill=pele, width=int(5 * escala))
    d.line([x, y - 8 * escala, x - 11 * escala, y + 16 * escala], fill=pele, width=int(6 * escala))
    d.line([x, y - 8 * escala, x + 14 * escala, y + 12 * escala], fill=pele, width=int(6 * escala))


def cena(demo, t):
    """t em 0..1: bailarinos migram do círculo para o V."""
    img = Image.new("RGB", (L, A), (43, 29, 18))
    d = ImageDraw.Draw(img, "RGBA")
    d.text((26, 14), "ARA 827 · Coreografia", font=SERIF_B(26), fill=(243, 231, 211))
    d.text((26, 46), f"Contemporâneo a {demo['bpm']} BPM · 4 frases · {demo['dur']} s · {demo['dist']} m dançados",
           font=SERIF_I(15), fill=(203, 179, 145))
    # espelho
    d.rectangle([26, 76, 794, 246], fill=(190, 210, 218), outline=(107, 68, 35), width=8)
    for x in (282, 538):
        d.line([x, 80, x, 242], fill=(147, 174, 184), width=3)
    d.polygon([(60, 246), (330, 76), (430, 76), (160, 246)], fill=(255, 255, 255, 46))
    # assoalho
    d.rectangle([26, 282, 794, 434], fill=(201, 143, 78), outline=(107, 68, 35), width=8)
    for i in range(7):
        x = 26 + i * 128
        d.line([x, 282, x - 30, 434], fill=(168, 115, 58), width=3)
    for i in range(4):
        y = 312 + i * 36
        d.line([26, y, 794, y], fill=(178, 124, 64), width=2)
    # posições interpoladas (palco 10x6 -> pixels)
    ini, fim = circulo(), ve()
    suave = t * t * (3 - 2 * t)
    for i in range(8):
        px = ini[i][0] + (fim[i][0] - ini[i][0]) * suave
        py = ini[i][1] + (fim[i][1] - ini[i][1]) * suave
        salto = abs(math.sin(t * math.pi * 8 + i)) * 7
        x = 60 + px * 70
        bailarino(d, x, 196 - salto * 0.4, CORES[i], 0.82, reflexo=True)
        y = 312 + py * 17 - salto
        bailarino(d, x, y, CORES[i], 1.0)
        d.ellipse([x - 10, y + 22, x + 10, y + 28], fill=(90, 55, 20, 90))
        d.text((x - 4, y + 30), str(i + 1), font=SERIF_B(12), fill=(74, 50, 32))
    # barra de balé
    d.rounded_rectangle([50, 256, 770, 268], 6, fill=(201, 143, 78), outline=(138, 90, 43), width=2)
    for x in (90, 405, 720):
        d.rectangle([x, 268, x + 7, 284], fill=(76, 76, 76))
    # contagem e frase atual
    tempo = int(t * 32) % 8 + 1
    frase = min(int(t * 4), 3)
    d.text((736, 88), str(tempo), font=SERIF_B(52), fill=(74, 50, 32, 160))
    d.rectangle([26, 434, 794, 460], fill=(34, 57, 46))
    d.text((36, 439), f"Frase {frase + 1}: {demo['frases'][frase]}",
           font=SERIF(14), fill=(238, 243, 228))
    return img


def main():
    demo = ler_demo()
    (RAIZ / "assets").mkdir(exist_ok=True)
    cena(demo, 0.9).save(RAIZ / "assets" / "print.png")
    quadros = [cena(demo, i / 12) for i in range(12)]
    quadros[0].save(RAIZ / "assets" / "demo.gif", save_all=True,
                    append_images=quadros[1:], duration=260, loop=0)
    print("assets gerados: print.png e demo.gif (12 quadros, 820x460)")


if __name__ == "__main__":
    main()
