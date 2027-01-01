#!/usr/bin/env python3
"""Writes the PDFs of the validation corpus. Everything in them was written for DivNova.

    python3 validation/build.py <folder>

Each page is made from the text below, so what it says is known for certain. The
questions and the expected answers are in corpus.json, never in this file.
"""
import io
import os
import random
import sys
from pathlib import Path

import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from PIL import Image, ImageDraw, ImageFilter, ImageFont
from reportlab.graphics.shapes import Circle, Drawing, Line, Polygon, PolyLine, Rect, String
from reportlab.lib import colors
from reportlab.lib.pagesizes import A4
from reportlab.lib.styles import ParagraphStyle
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.platypus import Image as Picture, PageBreak, Paragraph, SimpleDocTemplate, Spacer, Table, TableStyle

FONTS = Path(matplotlib.get_data_path()) / "fonts/ttf"
pdfmetrics.registerFont(TTFont("Body", FONTS / "DejaVuSans.ttf"))
pdfmetrics.registerFont(TTFont("Bold", FONTS / "DejaVuSans-Bold.ttf"))
matplotlib.rcParams["svg.hashsalt"] = "divnova"
BODY = ParagraphStyle("body", fontName="Body", fontSize=10.5, leading=15, spaceAfter=7)
STYLES = {"# ": ParagraphStyle("h1", fontName="Bold", fontSize=18, leading=24, spaceAfter=12),
          "## ": ParagraphStyle("h2", fontName="Bold", fontSize=14, leading=19, spaceBefore=10, spaceAfter=7)}


def flow(text):
    """Lines starting with # or ## are titles, blank lines separate paragraphs."""
    out = []
    for part in text.strip().split("\n\n"):
        for mark, style in STYLES.items():
            if part.startswith(mark):
                out.append(Paragraph(part[len(mark):], style))
                break
        else:
            out.append(Paragraph(" ".join(part.split("\n")), BODY))
    return out


def grid(rows, widths=None):
    cells = [[Paragraph(str(c), ParagraphStyle("c", fontName="Bold" if i == 0 else "Body", fontSize=9.5, leading=12)) for c in row]
             for i, row in enumerate(rows)]
    table = Table(cells, colWidths=widths, hAlign="LEFT")
    table.setStyle(TableStyle([("GRID", (0, 0), (-1, -1), 0.6, colors.black), ("BACKGROUND", (0, 0), (-1, 0), colors.whitesmoke)]))
    return [table, Spacer(1, 10)]


def chart(draw, width=380, height=230, kind="pdf"):
    """A matplotlib chart kept as a picture: its numbers are nowhere in the text."""
    figure, axes = plt.subplots(figsize=(width / 72, height / 72))
    draw(axes)
    figure.tight_layout()
    data = io.BytesIO()
    figure.savefig(data, format="png", dpi=170, metadata={"Software": None})
    plt.close(figure)
    data.seek(0)
    return [Picture(data, width, height), Spacer(1, 8)]


def text(x, y, s, size=9, bold=False, anchor="middle"):
    return String(x, y, s, fontName="Bold" if bold else "Body", fontSize=size, textAnchor=anchor)


def box(x, y, w, h, title, lines=()):
    out = [Rect(x, y, w, h, fillColor=colors.white, strokeColor=colors.black), text(x + w / 2, y + h - 14, title, 10, True)]
    if lines:
        out.append(Line(x, y + h - 20, x + w, y + h - 20))
    return out + [text(x + 6, y + h - 33 - 13 * i, s, 8.5, anchor="start") for i, s in enumerate(lines)]


def drawing(w, h, *groups):
    d = Drawing(w, h)
    for g in groups:
        for shape in g if isinstance(g, (list, tuple)) else [g]:
            d.add(shape)
    return [d, Spacer(1, 8)]


def save(path, story, title):
    doc = SimpleDocTemplate(str(path), pagesize=A4, title=title, author="DivNova validation", invariant=1,
                            leftMargin=60, rightMargin=60, topMargin=55, bottomMargin=55)
    doc.build(story)


# --- Documents -----------------------------------------------------------------------

def fractions_primaire_fr():
    return flow("""# Les fractions

## Partager en parts égales

Une fraction est un nombre qui exprime une partie d'un tout partagé en parts égales.

Le dénominateur est le nombre écrit sous la barre : il dit en combien de parts égales le tout est partagé.

Le numérateur est le nombre écrit au-dessus de la barre : il dit combien de parts on prend.

Si l'on coupe une pizza en 8 parts égales et que l'on en mange 3, on a mangé 3/8 de la pizza.

## Comparer deux fractions

Quand deux fractions ont le même dénominateur, la plus grande est celle qui a le plus grand numérateur.
Ainsi 5/8 est plus grand que 3/8.

Quand deux fractions ont le même numérateur, la plus grande est celle qui a le plus petit dénominateur.
Ainsi 1/2 est plus grand que 1/3, car les parts sont plus grosses.

## Exercices

Exercice 1 : Lina mange 2/6 d'un gâteau et Paul en mange 3/6. Quelle fraction du gâteau ont-ils mangée ensemble ?

Exercice 2 : Range ces fractions de la plus petite à la plus grande : 4/5, 1/5, 3/5.

## Corrigés

Corrigé de l'exercice 1 : 2/6 + 3/6 = 5/6. Ils ont mangé 5/6 du gâteau.

Corrigé de l'exercice 2 : 1/5, puis 3/5, puis 4/5.""")


def cepe_fr():
    return flow("""# Sujet d'entraînement au CEPE

## Épreuve de français

Lis le texte puis réponds aux questions.

Chaque matin, Soa quitte la maison avant le lever du soleil. Elle marche une heure sur la piste rouge pour
rejoindre l'école du village voisin. Quand la pluie tombe, la rivière monte et le maître l'attend de l'autre
côté avec une pirogue.

Question 1 : Pourquoi le maître attend-il Soa avec une pirogue ?

Question 2 : Mets cette phrase au futur : « Soa quitte la maison. »

Question 3 : Donne la nature du mot « rouge » dans le texte.

## Épreuve de calcul

Problème : Un marchand achète 12 sacs de riz à 45 000 ariary le sac. Il paie 30 000 ariary de transport.
Il revend tout le riz 630 000 ariary.

Question 4 : Calcule le prix d'achat des 12 sacs.

Question 5 : Calcule le prix de revient.

Question 6 : Calcule le bénéfice.

## Épreuve de connaissances usuelles

Question 7 : Cite les trois états de l'eau.

Question 8 : Quel organe pompe le sang dans le corps ?
""") + [PageBreak()] + flow("""# Corrigé

Réponse 1 : Parce que la rivière a monté à cause de la pluie : Soa ne peut plus traverser à pied.

Réponse 2 : Soa quittera la maison.

Réponse 3 : « rouge » est un adjectif qualificatif.

Réponse 4 : 12 × 45 000 = 540 000 ariary.

Réponse 5 : 540 000 + 30 000 = 570 000 ariary.

Réponse 6 : 630 000 − 570 000 = 60 000 ariary.

Réponse 7 : L'état solide, l'état liquide et l'état gazeux.

Réponse 8 : Le cœur.""")


def physique_lycee_fr():
    def curve(a):
        a.plot([0, 2, 4, 6, 8], [0, 6, 12, 12, 0], "k-", lw=2)
        a.set_xlabel("temps (s)"), a.set_ylabel("vitesse (m/s)"), a.grid(True)
        a.set_title("Figure 1 : vitesse d'un cycliste")
    return flow("""# Mouvement et forces

## Décrire un mouvement

Un référentiel est un objet par rapport auquel on décrit un mouvement.

La trajectoire est l'ensemble des positions occupées par un point au cours du temps.

La vitesse moyenne est le quotient de la distance parcourue par la durée du parcours.
On écrit v = d / t, avec d en mètres, t en secondes et v en mètres par seconde.

La figure 1 montre la vitesse d'un cycliste pendant huit secondes.""") + chart(curve) + flow("""## Les forces

Une force est une action mécanique capable de modifier le mouvement d'un objet ou de le déformer.

Le poids est la force exercée par la Terre sur un objet situé à proximité.
Il se calcule par P = m × g, avec m en kilogrammes et g = 9,8 N/kg.

La masse est la quantité de matière d'un objet. Elle ne change pas quand l'objet va sur la Lune.

L'inertie est la tendance d'un objet à conserver son mouvement quand aucune force ne s'exerce sur lui.

Quand un passager est projeté vers l'avant lors d'un freinage, aucune force ne le pousse :
son corps continue simplement à avancer.

## Mesures

Le tableau 1 donne le poids d'une même sonde de 10 kg sur plusieurs astres.""") + grid(
        [["Astre", "g (N/kg)", "Poids (N)"], ["Terre", "9,8", "98"], ["Lune", "1,6", "16"], ["Mars", "3,7", "37"], ["Jupiter", "24,8", "248"]], [120, 90, 90]
    ) + flow("""## Exercice résolu

Énoncé : Un coureur parcourt 400 m en 50 s. Calculer sa vitesse moyenne en m/s.

Solution : v = d / t = 400 / 50 = 8 m/s.""")


def databases_univ_en():
    return flow("""# Relational databases

## Basic ideas

A relation is a set of rows that share the same columns.

A primary key is a column, or a group of columns, that identifies each row of a table without ambiguity.

A foreign key is a column whose values refer to the primary key of another table.

A transaction is a group of operations that succeeds entirely or has no effect at all.

An index is a structure that speeds up searches at the cost of slower writes.

Normalization is the process of organising tables so that each fact is stored only once.

## Example

The tables below describe a small library.""") + grid(
        [["book_id", "title", "author_id"], ["1", "Rivers of Ink", "7"], ["2", "The Quiet Harbour", "9"], ["3", "Salt and Stone", "7"]], [70, 150, 80]
    ) + grid([["author_id", "name", "country"], ["7", "Mara Ellison", "Ireland"], ["9", "Tomas Reyes", "Chile"]], [70, 130, 90]) + flow("""
## Querying

To list the titles written by one author, the two tables are joined on author_id:

SELECT title FROM book JOIN author USING (author_id) WHERE name = 'Mara Ellison';

If the power fails between two writes of a money transfer, the system goes back to the state before the
first write, so no money disappears.

## Exercise

Exercise 1: Write a query that counts the books of each author.

Answer 1: SELECT author_id, COUNT(*) FROM book GROUP BY author_id;""")


def uml_fr():
    d = drawing(440, 240, box(10, 150, 120, 62, "Client", ["- nom : Texte", "+ commander()"]), box(290, 150, 130, 62, "Commande", ["- date : Date", "+ valider()"]),
                box(290, 20, 130, 48, "LigneCommande", ["- quantité : Entier"]), box(10, 20, 120, 48, "ClientPro", ["- remise : Réel"]),
                Line(130, 182, 290, 182), text(140, 187, "1", anchor="start"), text(280, 187, "*", anchor="end"), text(210, 187, "passe"),
                Line(355, 68, 355, 136), Polygon([355, 150, 349, 143, 355, 136, 361, 143], fillColor=colors.black), text(364, 138, "1", anchor="start"), text(364, 74, "1..*", anchor="start"),
                Line(70, 68, 70, 137), Polygon([70, 150, 62, 137, 78, 137], fillColor=colors.white))
    return flow("""# Modéliser avec UML

Un diagramme de classes est une vue qui montre les classes d'un système et les liens entre elles.

Une classe est un modèle qui décrit les attributs et les opérations communs à des objets.

Une composition est un lien entre un tout et une partie qui ne peut pas exister sans lui.

La figure 1 représente la boutique étudiée en cours.""") + d + flow("""Figure 1 : la boutique

La lecture d'un diagramme commence par les classes, puis par les liens et leurs nombres.""")


def network_pro_en():
    net = drawing(440, 150, box(10, 90, 90, 34, "Laptop"), box(10, 20, 90, 34, "Printer"), box(170, 55, 90, 34, "Switch"), box(330, 55, 90, 34, "Firewall"),
                  Line(100, 107, 170, 78), Line(100, 37, 170, 66), Line(260, 72, 330, 72))
    return flow("""# Running a small company network

## Addresses

An IP address is a number that identifies a machine on a network.

A subnet mask is a number that separates the network part of an address from the machine part.

A default gateway is the device that forwards traffic leaving the local network.

DHCP is a protocol that hands out addresses automatically to the machines that join the network.

DNS is a service that translates names such as example.org into addresses.

In the network 192.168.10.0/24, the mask is 255.255.255.0 and 254 machines can be numbered.

## Services

Each service listens on a port. Table 1 lists the ones opened on the company firewall.""") + grid(
        [["Service", "Port", "Opened to"], ["HTTPS", "443", "Everyone"], ["SSH", "22", "Administrators"], ["SMTP", "25", "Mail server"], ["RDP", "3389", "Nobody"]], [110, 70, 130]
    ) + flow("""## Layout

Figure 1 shows how the machines are connected.""") + net + flow("""Figure 1: the office network

## Troubleshooting

When a machine reaches addresses but not names, look at the name service first.

First check the cable, then check the address, and finally check the gateway.""")


def anglais_fr():
    return flow("""# Anglais : le present perfect

## Quand l'utiliser

Le present perfect est un temps qui relie un événement passé à la situation présente.

On le forme avec l'auxiliaire have ou has suivi du participe passé du verbe.

On l'emploie pour une expérience vécue sans date : « I have visited London » signifie « J'ai visité Londres »
à un moment de ma vie.

Avec une date précise, on emploie le prétérit : « I visited London in 2019 ».

## For et since

For introduit une durée : « She has lived here for ten years ».

Since introduit un point de départ : « She has lived here since 2015 ».

## Exercices

Exercice 1 : Complète avec for ou since : « We have known him ___ six months ».

Exercice 2 : Traduis en anglais : « Il a perdu ses clés » (on les cherche encore).

## Corrigés

Corrigé 1 : for, car six mois est une durée.

Corrigé 2 : « He has lost his keys ».""")


def biology_en():
    """The labels are only in the picture, as in a scanned textbook plate."""
    image = Image.new("RGB", (1100, 640), "white")
    d = ImageDraw.Draw(image)
    font = ImageFont.truetype(str(FONTS / "DejaVuSans.ttf"), 30)
    d.ellipse((120, 60, 760, 580), outline="black", width=6, fill="#eef7ea")
    d.ellipse((330, 220, 560, 430), outline="black", width=5, fill="#cdb7e9")
    for x, y in ((200, 300), (590, 200), (560, 470)):
        d.ellipse((x, y, x + 110, y + 50), outline="black", width=4, fill="#f6c89f")
    for (x1, y1, x2, y2, name) in ((540, 300, 820, 200, "Nucleus"), (680, 220, 820, 110, "Mitochondrion"), (735, 420, 820, 430, "Membrane")):
        d.line((x1, y1, x2, y2), fill="black", width=3)
        d.text((830, y2 - 18), name, font=font, fill="black")
    data = io.BytesIO()
    image.save(data, "PNG")
    data.seek(0)
    return flow("""# The animal cell

A cell is the smallest living unit of an organism.

Respiration is a chemical reaction that releases energy from glucose.

Diffusion is the movement of particles from a place of high concentration to a place of low concentration.

Plate 1 shows the parts of an animal cell seen with a microscope.""") + [Picture(data, 400, 233), Spacer(1, 6)] + flow("""Plate 1

Muscles that work hard hold many more energy-producing bodies than skin does.""")


def geography_fr():
    """Names and the scale are drawn: only the positions tell what is north of what."""
    land = Polygon([30, 30, 60, 190, 150, 225, 260, 210, 330, 150, 300, 50, 170, 20], fillColor=colors.HexColor("#f2ead0"), strokeColor=colors.black)
    river = PolyLine([150, 225, 165, 170, 200, 120, 190, 70, 170, 20], strokeColor=colors.blue, strokeWidth=3)
    towns = [(95, 170, "Alba"), (255, 170, "Borel"), (215, 110, "Cormé"), (90, 70, "Darin")]
    d = drawing(440, 250, land, river, [Circle(x, y, 4, fillColor=colors.red) for x, y, _ in towns], [text(x, y + 9, n, 9, True) for x, y, n in towns],
                text(128, 120, "Le Sarn", 8), Line(400, 180, 400, 215), Polygon([400, 225, 395, 213, 405, 213], fillColor=colors.black), text(400, 230, "N", 10, True),
                Line(340, 30, 420, 30), text(380, 36, "50 km", 8))
    return flow("""# Le pays de Valdor

Un fleuve est un cours d'eau qui se jette dans la mer.

Un affluent est un cours d'eau qui se jette dans un autre cours d'eau.

Une plaine est une étendue de terrain plate et de faible altitude.

La carte 1 montre les villes et le fleuve du pays.""") + d + flow("""Carte 1 : Valdor

Les récoltes sont abondantes près du fleuve, car ses crues déposent une boue fertile.""") + grid(
        [["Ville", "Habitants", "Activité"], ["Alba", "120 000", "Port"], ["Borel", "45 000", "Mines"], ["Cormé", "310 000", "Industrie"], ["Darin", "18 000", "Pêche"]], [90, 90, 90])


def economics_en():
    def bars(a):
        a.bar(["2020", "2021", "2022", "2023"], [40, 55, 90, 70], color="0.5", edgecolor="black")
        a.set_ylabel("price of one tonne (euros)"), a.set_title("Figure 1: price of wheat")
    return flow("""# Markets and prices

Demand is the quantity of a good that buyers are willing to purchase at each price.

Supply is the quantity of a good that sellers are willing to offer at each price.

A shortage is a situation in which demand exceeds supply.

Inflation is a general rise in prices over time.

Figure 1 shows the price of wheat over four years.""") + chart(bars) + flow("""After a poor harvest there is less grain to sell, so each bag costs more.

When a government sets a price below the market level, shops run out of the product.""")


def exercises_physics_en():
    return flow("""# Worksheet: electricity

Exercise 1. A lamp carries a current of 0.5 A under a voltage of 12 V. Calculate its resistance.

Exercise 2. A heater of 2000 W runs for 3 hours. How much energy does it use, in kilowatt-hours?

Exercise 3. True or false: in a series circuit, the current is the same everywhere.

Exercise 4. Which material is the best conductor?
(a) glass (b) copper (c) rubber (d) wood

## Solutions

Solution 1. R = U / I = 12 / 0.5 = 24 ohms.

Solution 2. E = P × t = 2 kW × 3 h = 6 kWh.

Solution 3. True. There is a single path for the charges.

Solution 4. (b) copper.""")


def scan_fr(path):
    """A page photographed: grey, slightly turned, with noise and no text layer."""
    lines = ["LA PHOTOSYNTHÈSE", "", "La photosynthèse est la fabrication de matière", "organique par les plantes grâce à la lumière.", "",
             "Elle a lieu dans les feuilles.", "", "La plante absorbe du dioxyde de carbone", "et rejette du dioxygène."]
    page = Image.new("L", (1240, 1754), 246)
    d = ImageDraw.Draw(page)
    for i, line in enumerate(lines):
        d.text((130, 170 + 62 * i), line, font=ImageFont.truetype(str(FONTS / "DejaVuSerif.ttf"), 40 if i else 50), fill=40)
    page = page.rotate(0.8, fillcolor=246, resample=Image.BICUBIC).filter(ImageFilter.GaussianBlur(0.8))
    rng = random.Random(1)
    dots = page.load()
    for _ in range(25_000):
        dots[rng.randrange(1240), rng.randrange(1754)] = rng.randrange(150, 255)
    page.save(path, "PDF", resolution=150)


NAMES = "Arven Belmor Cadris Dornel Elvaux Farnes Gorlan Hestin Ivrac Jolvan Kermel Lantis Morvel Nerac Orvan Pelgor Quenza Rivol Sardan Tolvec".split()
CROPS = "blé maïs riz orge seigle avoine lin coton thé café".split()


def large_fr():
    """400 pages: each district has its own facts, so a right answer comes from one page only."""
    story = []
    for i in range(400):
        name = f"{NAMES[i % 20]}-{NAMES[(i // 20) % 20]}"
        founded, people, crop = 1100 + (i * 37) % 800, 1000 + (i * 7919) % 90000, CROPS[(i * 7) % 10]
        story += flow(f"""## District {i + 1} : {name}

Le district de {name} a été fondé en {founded}. Il compte {people} habitants et produit surtout du {crop}.

Le marché de {name} se tient le {['lundi', 'mardi', 'mercredi', 'jeudi', 'vendredi'][i % 5]}. Les champs y couvrent
{20 + (i * 13) % 70} pour cent du territoire, et la route principale mesure {5 + (i * 11) % 90} kilomètres.

Les habitants de {name} entretiennent {2 + i % 9} ponts et {1 + i % 6} moulins. Une école accueille les enfants
de six à quatorze ans, et un médecin passe chaque semaine.""") + [PageBreak()]
    return story


DOCUMENTS = [fractions_primaire_fr, cepe_fr, physique_lycee_fr, databases_univ_en, uml_fr, network_pro_en, anglais_fr, biology_en,
             geography_fr, economics_en, exercises_physics_en, large_fr]


def main():
    folder = Path(sys.argv[1] if len(sys.argv) > 1 else "/tmp/divnova-corpus")
    folder.mkdir(parents=True, exist_ok=True)
    for make in DOCUMENTS:
        save(folder / f"{make.__name__}.pdf", make(), make.__name__)
    scan_fr(folder / "scan_fr.pdf")
    print(f"{len(DOCUMENTS) + 1} PDF, {sum(os.path.getsize(f) for f in folder.glob('*.pdf')) // 1024} KB in {folder}")


if __name__ == "__main__":
    main()
