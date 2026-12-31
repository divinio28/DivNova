"""Mots du dataset v1. Listes courantes du français, écrites pour DivNova ; aucun lexique externe n'est copié."""

# genre + nombre : noms (le « h » muet et les voyelles sont élidés par generate.py ; * = h aspiré)
NOUNS = {
    "ms": """noyau muscle poumon cerveau estomac nerf tendon squelette foie rein organe tissu atome ion électron proton
neutron cristal métal gaz liquide solide mélange solvant acide sel sucre lipide glucide aliment vaccin virus microbe
parasite champignon arbre tronc bourgeon fruit pétale pollen insecte poisson oiseau reptile mammifère prédateur
herbivore écosystème climat vent nuage orage océan fleuve ruisseau lac glacier volcan séisme sol sable rocher minerai
charbon pétrole barrage moteur circuit générateur aimant ressort levier capteur satellite télescope microscope
thermomètre laboratoire hôpital village royaume empire roi empereur sénat ministre président citoyen soldat paysan
artisan marchand commerçant client vendeur producteur marché prix salaire impôt budget contrat traité tribunal juge
avocat journal livre poème roman récit auteur lecteur personnage narrateur théâtre tableau peintre musicien verbe
adjectif pronom adverbe triangle cercle carré rectangle angle segment nombre produit quotient calcul problème résultat
programme ordinateur logiciel réseau message signal professeur élève étudiant chercheur savant médecin infirmier
ingénieur ouvrier jardinier boulanger pêcheur""",
    "fs": """cellule membrane artère veine peau rétine molécule protéine vitamine enzyme hormone bactérie levure algue
plante racine tige feuille fleur graine forêt prairie savane montagne vallée rivière mer vague marée pluie neige
glace vapeur chaleur température pression lumière ombre énergie force vitesse masse pile lampe turbine machine usine
fusée planète étoile comète galaxie orbite atmosphère roche lave plaque faille mine monnaie banque entreprise usure
taxe dette loi constitution république monarchie assemblée armée bataille révolution frontière capitale ville commune
école université bibliothèque phrase lettre syllabe voyelle consonne histoire légende fable image sculpture musique
chanson mesure équation fraction fonction courbe droite surface figure règle méthode expérience hypothèse théorie
preuve conclusion question réponse population société famille culture langue tradition religion agriculture industrie
économie demande offre maladie infection fièvre blessure""",
    "mp": """globules*rouges nutriments déchets muscles poumons os reins nerfs atomes ions métaux gaz acides sels sucres
lipides virus microbes parasites champignons arbres bourgeons fruits insectes poissons oiseaux reptiles mammifères
prédateurs herbivores vents nuages océans fleuves lacs glaciers volcans séismes sédiments minerais moteurs circuits
aimants capteurs satellites villages rois ministres citoyens soldats paysans artisans marchands commerçants clients
producteurs prix salaires impôts contrats traités tribunaux juges journaux livres poèmes romans auteurs lecteurs
personnages verbes adjectifs pronoms triangles cercles angles nombres calculs résultats programmes ordinateurs réseaux
messages signaux professeurs élèves étudiants chercheurs médecins ingénieurs ouvriers""",
    "fp": """cellules artères veines molécules protéines vitamines enzymes hormones bactéries algues plantes racines tiges
feuilles fleurs graines forêts montagnes rivières vagues marées pluies planètes étoiles comètes roches plaques mines
monnaies banques entreprises taxes dettes lois armées batailles frontières villes écoles phrases lettres voyelles
consonnes légendes images chansons équations fractions fonctions courbes surfaces figures règles méthodes expériences
hypothèses théories preuves questions réponses populations familles langues traditions industries maladies infections
usines machines""",
}

# Verbes transitifs réguliers en -er, sans changement de radical.
REGULAR = """absorber transporter transformer fabriquer filtrer capter stocker libérer éliminer attaquer détecter attirer
repousser former entourer traverser séparer mélanger dissoudre* chauffer refroidir* éclairer alimenter actionner
contrôler réguler limiter favoriser provoquer accélérer* freiner bloquer transmettre* recevoir* analyser observer
mesurer calculer comparer classer décrire* expliquer présenter étudier vérifier démontrer utiliser modifier améliorer
remplacer* conserver préparer porter pousser tirer briser creuser former user couper coller assembler gouverner diriger
administrer représenter voter adopter signer financer acheter* importer exporter taxer distribuer consommer créer
inventer dessiner raconter évoquer illustrer cultiver planter récolter* arroser nourrir* soigner sauver aider surveiller
défendre* occuper influencer* déterminer causer déclencher augmenter diminuer déplacer* déposer aspirer rejeter*
fixer lier activer copier coder envoyer* garder montrer indiquer signaler comporter* entraîner organiser structurer
condenser évaporer polariser réfracter dévier brûler oxyder contaminer infecter vacciner"""

# infinitif: 3e singulier, 3e pluriel, participe masculin singulier
IRREGULAR = """produire:produit:produisent:produit détruire:détruit:détruisent:détruit
construire:construit:construisent:construit conduire:conduit:conduisent:conduit réduire:réduit:réduisent:réduit
traduire:traduit:traduisent:traduit recevoir:reçoit:reçoivent:reçu transmettre:transmet:transmettent:transmis
émettre:émet:émettent:émis nourrir:nourrit:nourrissent:nourri refroidir:refroidit:refroidissent:refroidi
ralentir:ralentit:ralentissent:ralenti remplir:remplit:remplissent:rempli définir:définit:définissent:défini
établir:établit:établissent:établi élargir:élargit:élargissent:élargi décrire:décrit:décrivent:décrit
écrire:écrit:écrivent:écrit défendre:défend:défendent:défendu répandre:répand:répandent:répandu
découvrir:découvre:découvrent:découvert couvrir:couvre:couvrent:couvert protéger:protège:protègent:protégé
accélérer:accélère:accélèrent:accéléré acheter:achète:achètent:acheté rejeter:rejette:rejettent:rejeté
envoyer:envoie:envoient:envoyé broyer:broie:broient:broyé remplacer:remplace:remplacent:remplacé
influencer:influence:influencent:influencé déplacer:déplace:déplacent:déplacé diriger:dirige:dirigent:dirigé
récolter:récolte:récoltent:récolté dissoudre:dissout:dissolvent:dissous exercer:exerce:exercent:exercé
réfléchir:réfléchit:réfléchissent:réfléchi digérer:digère:digèrent:digéré élever:élève:élèvent:élevé
soulever:soulève:soulèvent:soulevé perdre:perd:perdent:perdu vendre:vend:vendent:vendu"""

# catégories pour les définitions
CATEGORIES = {
    "ms": "phénomène processus organe appareil outil instrument métier texte objet mouvement système ensemble animal",
    "fs": "substance opération technique structure période région science action étape machine figure plante",
}

ADJECTIVES = {  # masculin, féminin (le pluriel ajoute un s)
    "lourd": "lourde", "chaud": "chaude", "froid": "froide", "rare": "rare",
    "fragile": "fragile", "solide": "solide", "humide": "humide", "rapide": "rapide", "lent": "lente",
    "important": "importante", "utile": "utile", "visible": "visible", "invisible": "invisible", "stable": "stable",
    "instable": "instable", "riche": "riche", "pauvre": "pauvre", "moderne": "moderne",
    "dense": "dense", "léger": "légère", "transparent": "transparente", "sensible": "sensible",
}

ADVERBS = "lentement rapidement souvent parfois toujours progressivement naturellement régulièrement facilement".split()
PLACES = ["chaque jour", "pendant la nuit", "au printemps", "en hiver", "au cours de la journée", "à haute température",
          "dans certaines régions", "en grande quantité", "au même moment", "dès le début"]
UNITS = "mètres kilogrammes litres heures jours degrés kilomètres grammes habitants minutes ans euros".split()
PARTS = {"f": ["parties", "étapes", "phases", "catégories", "couches", "zones"],
         "m": ["éléments", "types", "niveaux", "groupes", "aspects", "facteurs"]}


def _verbs():
    table = []
    for v in REGULAR.split():
        if not v.endswith("*"):
            stem = v[:-2]
            if len(stem) > 2 and stem[-2] == "é":  # libérer : il libère
                stem = stem[:-2] + "è" + stem[-1]
            table.append((v, stem + "e", stem + "ent", v[:-2] + "é"))
    return sorted(set(table + [tuple(v.split(":")) for v in IRREGULAR.split()]))


def participle(verb, kind):
    base = verb[3]
    if base == "dissous":
        return {"ms": "dissous", "mp": "dissous", "fs": "dissoute", "fp": "dissoutes"}[kind]
    word = base + ("e" if kind[0] == "f" else "")
    return word + ("s" if kind[1] == "p" and not word.endswith("s") else "")


# infinitif, 3e personne du singulier, 3e du pluriel, participe masculin
VERBS = _verbs()
LEMMAS = {form: v[0] for v in VERBS for form in [*v[:3], *(participle(v, k) for k in ("ms", "fs", "mp", "fp"))]}
