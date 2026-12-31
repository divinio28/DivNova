"""Transformer encodeur-décodeur avec copie : à chaque pas, il choisit un mot de son vocabulaire ou un mot de la source."""
import math

import torch
from torch import nn
from torch.nn import functional as F

PAD, UNK, BOS, EOS = 0, 1, 2, 3
SPECIAL = ["<pad>", "<unk>", "<bos>", "<eos>"]


def positions(length, dim):
    p = torch.arange(length)[:, None] * torch.exp(torch.arange(0, dim, 2) * (-math.log(10000.0) / dim))
    return torch.stack([p.sin(), p.cos()], -1).flatten(1)


class Reformulator(nn.Module):
    def __init__(self, vocab, dim, heads, layers, feedforward, dropout, max_length):
        super().__init__()
        self.vocab, self.dim = vocab, dim
        self.embed = nn.Embedding(vocab, dim, padding_idx=PAD)
        nn.init.normal_(self.embed.weight, std=dim**-0.5)
        self.register_buffer("pos", positions(max_length, dim), persistent=False)
        self.drop = nn.Dropout(dropout)
        options = dict(d_model=dim, nhead=heads, dim_feedforward=feedforward, dropout=dropout, batch_first=True, norm_first=True)
        self.encoder = nn.TransformerEncoder(nn.TransformerEncoderLayer(**options), layers, nn.LayerNorm(dim), enable_nested_tensor=False)
        self.decoder = nn.TransformerDecoder(nn.TransformerDecoderLayer(**options), layers, nn.LayerNorm(dim))
        self.query, self.key = nn.Linear(dim, dim), nn.Linear(dim, dim)
        self.gate = nn.Linear(2 * dim, 1)

    def inputs(self, ids):
        return self.drop(self.embed(ids) * math.sqrt(self.dim) + self.pos[: ids.shape[1]])

    def encode(self, src):
        return self.encoder(self.inputs(src), src_key_padding_mask=src == PAD)

    def decode(self, memory, src, src_ext, tgt, extended):
        """Probabilité de chaque mot : vocabulaire, puis mots inconnus de la source."""
        size = tgt.shape[1]
        mask = torch.triu(torch.ones(size, size, dtype=torch.bool), 1)
        h = self.decoder(self.inputs(tgt), memory, tgt_mask=mask, memory_key_padding_mask=src == PAD)
        generate = F.softmax(F.linear(h, self.embed.weight), -1)
        scores = self.query(h) @ self.key(memory).transpose(1, 2) / math.sqrt(self.dim)
        copy = F.softmax(scores.masked_fill((src == PAD)[:, None], -1e9), -1)
        gate = torch.sigmoid(self.gate(torch.cat([h, copy @ memory], -1)))
        out = F.pad(gate * generate, (0, extended - self.vocab))
        return out.scatter_add(2, src_ext[:, None].expand(-1, size, -1), (1 - gate) * copy)


class Codec:
    """Passe des mots aux numéros. Un mot inconnu reçoit un numéro provisoire, propre à la phrase."""

    def __init__(self, vocab):
        self.words, self.index = vocab, {w: i for i, w in enumerate(vocab)}

    def source(self, tokens):
        extra, ext = [], []
        for t in tokens:
            if t in self.index:
                ext.append(self.index[t])
            else:
                if t not in extra:
                    extra.append(t)
                ext.append(len(self.words) + extra.index(t))
        return ext, extra

    def target(self, tokens, extra):
        return [self.index[t] if t in self.index else len(self.words) + extra.index(t) if t in extra else UNK for t in tokens]

    def text(self, ids, extra):
        n = len(self.words)
        return [self.words[i] if i < n else extra[i - n] for i in ids]


def pad(rows):
    size = max(map(len, rows))
    return torch.tensor([r + [PAD] * (size - len(r)) for r in rows])


def known(ids, vocab):
    return ids.masked_fill(ids >= vocab, UNK)


@torch.inference_mode()
def generate(model, codec, sources, limit):
    """Décodage glouton d'un lot de sources déjà découpées."""
    pairs = [codec.source(s) for s in sources]
    ext = pad([p[0] for p in pairs])
    size = model.vocab + max(len(p[1]) for p in pairs)
    src = known(ext, model.vocab)
    memory, out = model.encode(src), torch.full((len(sources), 1), BOS)
    done = torch.zeros(len(sources), dtype=torch.bool)
    while not done.all() and out.shape[1] < limit:
        probabilities = model.decode(memory, src, ext, known(out, model.vocab), size)[:, -1]
        probabilities[:, [PAD, UNK, BOS]] = 0
        step = probabilities.argmax(-1).masked_fill(done, PAD)
        out, done = torch.cat([out, step[:, None]], 1), done | (step == EOS)
    rows = []
    for ids, (_, extra) in zip(out[:, 1:].tolist(), pairs):
        ids = ids[: ids.index(EOS)] if EOS in ids else ids
        rows.append(codec.text([i for i in ids if i != PAD], extra))
    return rows
