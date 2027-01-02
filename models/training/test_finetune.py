"""Tests of the corpus, of the marking and of the LoRA chain. No download, no GPU."""

import json
import pathlib
import os
import shutil
import subprocess
import sys
import unittest

import corpus_path  # noqa: F401
import corpus
import tasks

HERE = pathlib.Path(__file__).resolve().parent


class Marking(unittest.TestCase):
    def row(self, answer, lang="en", **extra):
        return {"lang": lang, "answer": answer, "extra": extra, "kind": "problem", "solution": "x", "question": "q"}

    def test_exact_calculation(self):
        self.assertEqual(corpus.compare("48/2", "24"), "exact")
        self.assertEqual(corpus.compare("10/3", "3.33"), "rounded")
        self.assertEqual(corpus.compare("2+2", "5"), "wrong")
        self.assertEqual(corpus.compare("20%*50", "10"), "exact")
        self.assertIsNone(corpus.exact("__import__('os')"))
        self.assertIsNone(corpus.exact("9**9**9"))

    def test_answers(self):
        self.assertTrue(tasks.mark("solve", self.row("72"), "48+24 = 72\n#### 72"))
        self.assertFalse(tasks.mark("solve", self.row("72"), "#### 27"))
        self.assertTrue(tasks.mark("solve", self.row("5/2", "fr"), "#### 2,5"))
        self.assertTrue(tasks.mark("solve", self.row("1500", "fr"), "#### 1 500 €"))
        self.assertTrue(tasks.mark("solve", self.row("1500"), "#### 1,500"))
        self.assertTrue(tasks.mark("solve", self.row("3/1 ; 4/1"), "#### 3 ; 4"))
        self.assertFalse(tasks.mark("solve", self.row("3/1 ; 4/1"), "#### 4 ; 3"))

    def test_a_situation_gives_the_data_and_keeps_the_result(self):
        row = self.row("72", calculations=["48/2=24", "48+24=72"])
        self.assertEqual(tasks.given(row["extra"]["calculations"]), [48, 2])
        good = "Ana sold 48 pens in May and 2 times fewer in June. How many pens in all?"
        self.assertTrue(tasks.mark("context", row, good))
        self.assertFalse(tasks.mark("context", row, good.replace("48", "47")))
        self.assertFalse(tasks.mark("context", row, good + " The answer is 72."))

    def test_code_is_run(self):
        row = self.row("", tests=["assert f(2) == 4"])
        self.assertTrue(tasks.mark("code", row, "```python\ndef f(x):\n    return 2 * x\n```"))
        self.assertFalse(tasks.mark("code", row, "def f(x):\n    return x"))
        self.assertFalse(tasks.mark("code", row, "while True: pass"))
        self.assertFalse(tasks.mark("code", row, "def f(x):\0\ud800"))


    def test_a_question_is_about_the_passage_and_keeps_its_answer(self):
        row = self.row("100 000", "fr", passage="Le ministère estime à 100 000 le nombre de salariés du secteur sportif en France.")
        row["kind"] = "question"
        good = "Combien de salariés travaillent dans le secteur sportif ?"
        # Only a person can say that a question is good.
        self.assertIsNone(tasks.mark("question", row, good))
        self.assertFalse(tasks.mark("question", row, "Y a-t-il 100 000 salariés dans le secteur sportif ?"))
        self.assertFalse(tasks.mark("question", row, "Quelle est la capitale du Japon aujourd'hui ?"))
        self.assertFalse(tasks.mark("question", row, "Combien ?"))
        self.assertEqual([t[0] for t in tasks.tasks({**row, "question": good})], ["question"])


    def test_written_calculations_are_checked(self):
        good = {"fr": ["12 × 45 000 = 540 000 ariary", "I = U / R = 12 / 4 = 3 A", "3² + 4² = 9 + 16 = 25", "On obtient 2,5 × 4 = 10 kg.", "Pour R = 10 ohms et U = 20 volts, on calcule : I = 20 / 10 = 2 ampères."],
                "en": ["24 ÷ 6 = 4 and then", "0.5 × 2 × 3² = 9 J", "50,000 / 200 = 250 people", "10 / 3 ≈ 3.33"]}
        bad = {"fr": ["12 × 45 000 = 54 000", "3² + 4² = 9 + 16 = 26", "Pour U = 20 volts, on calcule : I = 20 / 10 = 3 ampères."], "en": ["24 ÷ 6 = 5", "0.5 × 2 × 3² = 18 J"]}
        for lang, lines in good.items():
            for line in lines:
                self.assertEqual(set(tasks.calculations(line, lang)), {"right"}, line)
        for lang, lines in bad.items():
            for line in lines:
                self.assertIn("wrong", tasks.calculations(line, lang), line)
        for line in ["x = 3", "2x + 1 = 7", "Le 3 mai = jour 4 de la semaine", "E = mc²"]:
            self.assertEqual(tasks.calculations(line, "fr"), [], line)

    def test_an_exercise_follows_its_form(self):
        row = {"lang": "fr", "answer": "", "kind": "course", "solution": "", "extra": {}, "question": "I = U / R. Si la tension double, l'intensité double."}
        good = "**Exercice :** Une résistance de 4 ohms est sous une tension de 12 volts. Quelle est l'intensité ?\n**Corrigé :** I = 12 / 4 = 3 A.\n**Réponse :** 3 A"
        self.assertIsNone(tasks.mark("exercise", row, good))
        self.assertFalse(tasks.mark("exercise", row, good.replace("= 3", "= 4")))
        self.assertFalse(tasks.mark("exercise", row, good.replace("Corrigé", "Note")))
        self.assertFalse(tasks.mark("explain", row, "I = U / R."))
        self.assertEqual([t[0] for t in tasks.tasks(row)], ["exercise", "explain"])

    def test_model_answers_pass_their_own_marks(self):
        for split in ("validation", "test"):
            file = corpus.OUT / f"{split}.jsonl"
            if not file.exists():
                self.skipTest("corpus not built")
            for line in file.read_text(encoding="utf-8").splitlines():
                row = json.loads(line)
                for task, _, answer in tasks.tasks(row):
                    if task in ("exercise", "question") and answer:
                        self.assertIsNot(tasks.mark(task, row, answer), False, (row["id"], answer))


class Corpus(unittest.TestCase):
    def test_register_is_complete(self):
        register = json.loads((corpus.HERE / "sources.json").read_text(encoding="utf-8"))
        fields = set(register["sources"][0]) - {"fetch"}
        for s in register["sources"]:
            self.assertEqual(set(s) - {"fetch"}, fields, s["id"])
            self.assertIn(s["decision"], register["decisions"])
            # Nothing is downloaded from a source that was not accepted.
            self.assertEqual("fetch" in s, s["decision"] in ("train", "test") and s["id"] not in ("divnova", "course"), s["id"])
            if s["decision"] == "train":
                self.assertNotRegex(s["licence"], "NC|ND|aucune|annoncée")

    def test_training_never_meets_a_test(self):
        def row(i, split, text, source="a"):
            return {"id": str(i), "source": source, "split": split, "kind": "problem", "question": text, "extra": {}}
        text = "Ana buys three boxes of pens for her class and gives two of them to her friend Tom, how many are left"
        clean, _ = corpus.separate([
            row(1, "train", text), row(2, "test", text.upper()), row(3, "train", text + " today?"),
            row(4, "train", "A train leaves the station at nine and arrives in the next town one hour later, when is it"),
        ])
        self.assertEqual([r["id"] for r in clean], ["2", "4"])

    @unittest.skipUnless((corpus.OUT / "train.jsonl").exists(), "corpus not built")
    def test_frozen_corpus(self):
        manifest = json.loads(corpus.MANIFEST.read_text(encoding="utf-8"))
        register = {s["id"]: s for s in corpus.sources()}
        texts = {}
        for split, file in manifest["files"].items():
            data = (corpus.OUT / f"{split}.jsonl").read_bytes()
            self.assertEqual(corpus.sha(data), file["sha256"])
            rows = [json.loads(line) for line in data.splitlines()]
            texts[split] = {corpus.plain(r["question"]) for r in rows}
            for r in rows:
                self.assertEqual(r["licence"], register[r["source"]]["licence"])
                if split != "test":
                    self.assertEqual(register[r["source"]]["decision"], "train")
                    self.assertNotIn(r["extra"].get("skill"), corpus.UNSEEN_SKILLS)
        self.assertFalse(texts["test"] & (texts["train"] | texts["validation"]))


try:
    import peft  # noqa: F401
    PEFT = (corpus.OUT / "train.jsonl").exists()
except ImportError:
    PEFT = False


@unittest.skipUnless(PEFT, "peft or the corpus is missing")
class Chain(unittest.TestCase):
    def test_a_stopped_training_goes_on_as_if_it_had_not_stopped(self):
        import finetune
        import torch
        from safetensors.torch import load_file
        config = json.loads((HERE / "configs/essai-lora.json").read_text(encoding="utf-8"))
        for name in ("test-once", "test-twice"):
            shutil.rmtree(finetune.RUNS / name, ignore_errors=True)
        finetune.train("test-once", config)
        finetune.train("test-twice", config, stop_after=12)
        state = finetune.train("test-twice", config)
        self.assertEqual(state["step"], config["steps"])
        once, twice = (load_file(finetune.RUNS / n / "adapter/adapter_model.safetensors") for n in ("test-once", "test-twice"))
        self.assertTrue(all(torch.equal(once[k], twice[k]) for k in once))
        marks = finetune.assess("test-twice", config, limit=2)
        self.assertTrue(any("mgsm solve fr" in k for k in marks))
        # Nothing is asked twice, and answers made together are those made one by one.
        self.assertEqual(finetune.assess("test-twice", config, limit=2), marks)
        words, model, device = finetune.load(config, finetune.RUNS / "test-twice/adapter")
        model.eval()
        asked = ["Combien font 2 + 2 ?", "A much longer request about a train that leaves at nine."]
        together = finetune.generate(words, model, device, asked, 12)
        self.assertEqual(together, [finetune.generate(words, model, device, [a], 12)[0] for a in asked])
        for name in ("test-once", "test-twice"):
            shutil.rmtree(finetune.RUNS / name)


class Kaggle(unittest.TestCase):
    def test_scoring_the_answers_alone_changes_neither_loss_nor_learning(self):
        """The first trial on a GPU ran out of memory: 2 January 2027."""
        import torch
        import finetune
        config = {**json.loads((HERE / "configs/essai-gemma4.json").read_text()), "lora": {"r": 4, "lora_alpha": 8, "lora_dropout": 0.0}}
        _, model, device = finetune.load(config)
        pick = torch.Generator().manual_seed(1)
        rows = []
        for question, answer in [(90, 12), (30, 25), (60, 7), (5, 18)]:
            ids = torch.randint(3, 250, (question + answer,), generator=pick).tolist()
            rows.append((ids, [-100] * question + ids[question:]))
        weights = [p for p in model.parameters() if p.requires_grad]
        whole = model(**finetune.batch(rows, 0, device)).loss
        expected = torch.autograd.grad(whole, weights, allow_unused=True)
        scored = []
        watch = model.get_base_model().lm_head.register_forward_hook(lambda _m, _i, out: scored.append(out.shape[0] * out.shape[1]))
        for at_once in (1, 2, 4):
            scored.clear()
            parts = list(finetune.loss_of(model, rows, device, at_once))
            self.assertAlmostEqual(sum(p.item() for p in parts), whole.item(), places=4)
            for got, want in zip(torch.autograd.grad(sum(parts), weights, allow_unused=True), expected):
                if want is not None:
                    self.assertTrue(torch.allclose(got, want, atol=1e-5))
            if at_once == 1:
                self.assertLessEqual(max(scored), 26)
        watch.remove()

    def test_only_the_adapter_learns_and_the_open_model_keeps_its_size(self):
        import finetune
        config = json.loads((HERE / "configs/essai-gemma4.json").read_text())
        _, alone, _ = finetune.load({**config, "lora": None})
        self.assertFalse([n for n, p in alone.named_parameters() if p.requires_grad])
        _, adapted, _ = finetune.load(config)
        learning = [n for n, p in adapted.named_parameters() if p.requires_grad]
        self.assertTrue(learning)
        self.assertFalse([n for n in learning if "lora_" not in n])

    def test_training_is_locked_and_the_notebook_only_checks(self):
        for lock in ({}, {"ALLOW_TRAINING": "no"}):
            out = subprocess.run([sys.executable, HERE / "kaggle/run.py"], env={**os.environ, "MODE": "train", **lock}, capture_output=True, text=True)
            self.assertNotEqual(out.returncode, 0)
            self.assertIn("Training refused", out.stderr)
        cells = json.loads((HERE / "kaggle/divnova-training.ipynb").read_text(encoding="utf-8"))["cells"]
        settings = {}
        exec("".join(cells[1]["source"]), settings)
        self.assertEqual((settings["MODE"], settings["ALLOW_TRAINING"], settings["SPEED_STEPS"]), ("check", False, 0))


if __name__ == "__main__":
    unittest.main()
