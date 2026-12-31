"""Words of the English half of dataset v2. Common words listed for DivNova; no external lexicon is copied."""

# Things only, so that « it » and « they » are always right. An irregular plural follows a slash.
NOUNS = """nucleus/nuclei muscle lung brain stomach nerve tendon skeleton liver kidney organ tissue atom ion electron proton
neutron crystal metal gas/gases liquid solid mixture solvent acid salt sugar lipid vaccine virus/viruses microbe parasite
mushroom tree trunk bud fruit petal insect fish/fish bird reptile mammal predator herbivore ecosystem climate wind cloud storm
ocean river stream lake glacier volcano/volcanoes earthquake soil rock mineral dam engine circuit generator magnet spring
lever sensor satellite telescope microscope thermometer laboratory/laboratories hospital village kingdom empire senate court
market price wage tax/taxes budget contract treaty/treaties newspaper book poem novel story/stories theatre painting verb
adjective pronoun adverb triangle circle square rectangle angle segment number product quotient calculation problem result
program computer network message signal cell membrane artery/arteries vein skin retina molecule protein vitamin enzyme hormone
bacterium/bacteria yeast alga/algae plant root stem leaf/leaves flower seed forest meadow savanna mountain valley sea wave tide
flame lamp turbine machine factory/factories rocket planet star comet galaxy/galaxies orbit atmosphere plate fault mine
currency/currencies bank company/companies debt law constitution republic monarchy/monarchies assembly/assemblies army/armies
battle revolution border capital city/cities school university/universities library/libraries sentence letter syllable vowel
consonant legend fable image sculpture song measure equation fraction function curve line surface figure rule method
experiment hypothesis/hypotheses theory/theories proof conclusion question answer population society/societies family/families
culture language tradition industry/industries economy/economies disease infection wound bone tooth/teeth heart eye ear
sediment pollutant fuel battery/batteries wire pump valve filter bridge road port ship train canal""".split()

# infinitive: 3rd singular, participle. Regular verbs are built by verbs().
REGULAR = """absorb transport transform filter store release remove attack detect attract repel surround cross separate mix heat
cool light supply control regulate limit favour cause accelerate slow block transmit* receive observe measure compare
classify* describe explain present verify* prove use modify* improve replace preserve prepare carry* push pull form cut* cover
protect destroy produce create invent illustrate cultivate plant harvest water feed* treat save help monitor defend influence
determine trigger increase reduce move place reject fix connect activate copy* encode send* guard show* indicate signal
organise structure condense burn oxidise contaminate infect export import finance sign adopt represent govern tax distribute
consume translate define establish enlarge fill empty* conduct reflect digest lift lose* sell* build* write* eat* break* hold*
give* take* drive* hide* open close press fold weigh polish paint print""".split()

IRREGULAR = """transmit:transmits:transmitted classify:classifies:classified verify:verifies:verified modify:modifies:modified
carry:carries:carried cut:cuts:cut feed:feeds:fed copy:copies:copied send:sends:sent show:shows:shown empty:empties:emptied
lose:loses:lost sell:sells:sold build:builds:built write:writes:written eat:eats:eaten break:breaks:broken hold:holds:held
give:gives:given take:takes:taken drive:drives:driven hide:hides:hidden""".split()

CATEGORIES = """process phenomenon organ device tool instrument text object movement system group animal substance operation
technique structure period region science action step machine""".split()

ADJECTIVES = """heavy hot cold rare fragile solid damp fast slow important useful visible invisible stable unstable rich poor modern
dense light transparent sensitive large small old""".split()

ADVERBS = "slowly quickly often sometimes always gradually naturally regularly easily".split()
PLACES = ["every day", "at night", "in spring", "in winter", "during the day", "at high temperature", "in some regions",
          "in large quantities", "at the same time", "from the start"]
UNITS = "metres kilograms litres hours days degrees kilometres grams minutes years euros".split()
PARTS = "parts stages phases layers zones elements types levels groups features".split()


def _verbs():
    table = []
    for v in REGULAR:
        if v.endswith("*"):
            continue
        if v[-1] == "y" and v[-2] not in "aeiou":  # supply: supplies, supplied
            table.append((v, v[:-1] + "ies", v[:-1] + "ied"))
            continue
        third = v + ("es" if v.endswith(("s", "x", "sh", "ch")) else "s")
        table.append((v, third, v + ("d" if v.endswith("e") else "ed")))
    return sorted(set(table + [tuple(v.split(":")) for v in IRREGULAR]))


VERBS = _verbs()
VERBS = [(a, b, {"control": "controlled", "ship": "shipped"}.get(a, c)) for a, b, c in VERBS]
LEMMAS = {form: v[0] for v in VERBS for form in v}
