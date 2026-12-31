"""Tests rapides : python -m unittest (dans ce dossier, dataset déjà fabriqué)."""
import random
import shutil
import unittest

import torch

import train
from common import ROOT, check, detokenize, read_jsonl, tokenize
from model import Codec, Reformulator, generate


class Checks(unittest.TestCase):
    def test_references_of_the_benchmark_pass(self):
        rows = read_jsonl(ROOT / "benchmarks" / "fr_reformulation_v1.jsonl")
        for r in rows:
            for reference in r["references"]:
                self.assertEqual(check(r["input"], reference, r["instruction"]), [], reference)
                self.assertEqual(detokenize(tokenize(reference)), reference)

    def test_unfaithful_sentences_are_caught(self):
        source = "La lumière est absorbée par la chlorophylle."
        self.assertIn("rôles inversés", check(source, "La lumière absorbe la chlorophylle.", "simple"))
        self.assertIn("ajout", check(source, "La chlorophylle absorbe la lumière verte.", "simple"))
        self.assertIn("oubli", check(source, "La chlorophylle absorbe.", "simple"))
        self.assertIn("négation", check("Les virus ne sont pas des cellules.", "Les virus sont des cellules.", "simple"))
        self.assertIn("nombre", check("Un angle droit mesure 90 degrés.", "Un angle droit mesure 80 degrés.", "simple"))
        self.assertEqual(check(source, "", "simple"), ["vide"])


class Learning(unittest.TestCase):
    def test_unknown_words_can_be_copied(self):
        codec = Codec(["<pad>", "<unk>", "<bos>", "<eos>", "la"])
        ids, extra = codec.source(["la", "chlorophylle", "la", "stomate"])
        self.assertEqual(ids, [4, 5, 4, 6])
        self.assertEqual(codec.text(codec.target(["la", "stomate"], extra), extra), ["la", "stomate"])

    def test_hiding_changes_both_sides_alike(self):
        src, tgt = train.hide_words(tokenize("Le noyau de la cellule."), tokenize("La cellule."), 1.0, random.Random(0))
        self.assertNotIn("cellule", src + tgt)
        self.assertTrue(set(tgt) <= set(src))
        self.assertIn("noyau", src)

    def test_resuming_equals_training_without_interruption(self):
        folder, weights = ROOT / "checkpoints" / "essai", []
        for stops in ([], [["--stop-after", "3"], ["--stop-after", "6"]]):
            shutil.rmtree(folder, ignore_errors=True)
            for stop in stops:
                train.main(["essai", *stop])
            train.main(["essai"])
            weights.append(torch.load(folder / "last.pt", weights_only=True)["model"])
        shutil.rmtree(folder)
        for name, value in weights[0].items():
            self.assertTrue(torch.equal(value, weights[1][name]), name)

    def test_generation_ends_and_never_writes_unknown(self):
        torch.manual_seed(0)
        codec = Codec(["<pad>", "<unk>", "<bos>", "<eos>", "la"])
        model = Reformulator(5, 16, 2, 1, 32, 0.0, 50).eval()
        for row in generate(model, codec, [["la", "x"], ["y"]], 12):
            self.assertLess(len(row), 12)
            self.assertNotIn("<unk>", row)


if __name__ == "__main__":
    unittest.main()
