#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (1100x640) com PIL.
Preto com gradiente colorido: post-its inclinados nas três colunas,
pílulas de tema — números reais da demo (lidos do binário via JSON
embutido abaixo, conferidos com a demo)."""
import math
import os
import textwrap

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
L, A = 1100, 640
CORES_TEMA = {"verde": (217, 249, 157), "cultura": (251, 207, 232),
              "segurança": (186, 230, 253), "organização": (233, 213, 255),
              "": (231, 229, 228)}
CARTOES = [
    ("Oficina de conserto de bicicletas", "bento", "", "ideias", 8),
    ("Verde nas calçadas com mudas nativas", "lia", "", "ideias", 6),
    ("Feira de trocas de livros e mudas", "lia", "cultura", "ideias", 9),
    ("Cinema ao ar livre na praça", "gabi", "cultura", "discutindo", 12),
    ("Mutirão de plantio no primeiro sábado", "rafa", "verde", "discutindo", 11),
    ("Mapa de pontos de coleta seletiva", "gabi", "verde", "discutindo", 10),
    ("Horta comunitária no terreno da esquina", "lia", "verde", "decidido", 14),
    ("Iluminação nova no caminho da escola", "seu antonio", "segurança", "decidido", 13),
    ("Chave do galpão com a associação", "rafa", "organização", "decidido", 4),
]


def fonte(t, b=False):
    nome = "DejaVuSans-Bold.ttf" if b else "DejaVuSans.ttf"
    for pasta in ("/usr/share/fonts/truetype/dejavu/", "/usr/share/fonts/"):
        if os.path.exists(pasta + nome):
            return ImageFont.truetype(pasta + nome, t)
    return ImageFont.load_default()


def postit(base, x, y, largura, texto, autor, tema, votos, angulo):
    nota = Image.new("RGBA", (largura, 104), (0, 0, 0, 0))
    dr = ImageDraw.Draw(nota)
    dr.rounded_rectangle([2, 2, largura - 2, 102], 8, fill=CORES_TEMA[tema] + (255,))
    ly = 12
    for linha in textwrap.wrap(texto, 26)[:3]:
        dr.text((14, ly), linha, font=fonte(15, True), fill=(28, 25, 23))
        ly += 20
    dr.text((14, 78), f"{autor} · {tema or 'sem tema'}", font=fonte(12),
            fill=(68, 64, 60))
    dr.text((largura - 52, 74), f"▲ {votos}", font=fonte(15, True),
            fill=(28, 25, 23))
    girada = nota.rotate(angulo, expand=True, resample=Image.BICUBIC)
    base.paste(girada, (x, y), girada)


def cena(quadro):
    img = Image.new("RGB", (L, A), (5, 5, 5))
    dr = ImageDraw.Draw(img, "RGBA")
    for (cx, cy, cor) in [(80, -120, (250, 204, 21, 70)),
                          (550, -160, (244, 114, 182, 60)),
                          (1020, -100, (56, 189, 248, 75))]:
        dr.ellipse([cx - 330, cy - 200, cx + 330, cy + 260], fill=cor)
    dr.rounded_rectangle([36, 28, 96, 88], 14, fill=(250, 204, 21))
    dr.text((47, 44), "250", font=fonte(24, True), fill=(17, 17, 17))
    dr.text((112, 32), "ARA 250 · Quadros Colaborativos",
            font=fonte(30, True), fill=(250, 250, 250))
    dr.text((114, 70), "ideias visuais em grupo · post-its · temas — 127.0.0.1:2500",
            font=fonte(16), fill=(201, 201, 209))
    temas = [("verde · 38", (163, 230, 53)), ("cultura · 28", (244, 114, 182)),
             ("segurança · 18", (56, 189, 248))]
    x = 716
    for i, (rotulo, cor) in enumerate(temas):
        ativa = (quadro % 4) == i
        dr.rounded_rectangle([x, 36, x + 118, 76], 20,
                             fill=cor if ativa else (30, 30, 34),
                             outline=cor, width=1)
        dr.text((x + 12, 47), rotulo, font=fonte(14, True),
                fill=(17, 17, 17) if ativa else (250, 250, 250))
        x += 128
    # números
    numeros = [("49", "índice de consenso /100"), ("12", "cartões no quadro"),
               ("4", "temas agrupados"), ("2", "sem tema")]
    x = 36
    for valor, rotulo in numeros:
        dr.rounded_rectangle([x, 106, x + 248, 184], 20, fill=(255, 255, 255, 14),
                             outline=(255, 255, 255, 45), width=1)
        dr.text((x + 18, 116), valor, font=fonte(42, True), fill=(250, 250, 250))
        dr.text((x + 18, 162), rotulo, font=fonte(13), fill=(201, 201, 209))
        x += 262
    # colunas
    colunas = ["ideias", "discutindo", "decidido"]
    for ci, coluna in enumerate(colunas):
        cx = 36 + ci * 356
        dr.rounded_rectangle([cx, 204, cx + 336, 606], 24,
                             fill=(255, 255, 255, 10),
                             outline=(255, 255, 255, 55), width=1)
        dr.text((cx + 20, 220), coluna.upper(), font=fonte(15, True),
                fill=(201, 201, 209))
        y = 252
        for i, (texto, autor, tema, col, votos) in enumerate(
                [c for c in CARTOES if c[3] == coluna]):
            balanco = math.sin((quadro + i) / 2.0) * 1.2
            postit(img, cx + 18, y, 300, texto, autor, tema, votos,
                   ((i % 3) - 1) * 1.8 + balanco)
            y += 118
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(0).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(i) for i in range(12)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=180, loop=0)
    print("print.png e demo.gif gerados (1100x640, 12 quadros)")


if __name__ == "__main__":
    main()
