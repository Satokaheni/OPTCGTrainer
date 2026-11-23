"""Policy/value network: a small transformer over card tokens that scores each legal action.

Three versions share this class (config["inputs"]):
- 1, the rocks_v1 network: printed stats, a learned vector per card, the zone and 8 state features per card;
- 2, which also reads each card's official text (cardtext.py) and the 4 battle-mark features. The text table is
  part of the network (buffers saved with every checkpoint), and the reader runs once per distinct card in a batch;
- 3, which also reads the put-back and deck-knowledge columns (encode.py). widen_to_v3 turns a version 2 checkpoint
  into one with zero weights on them.
A checkpoint without an "inputs" key is a version-1 network.
"""
from __future__ import annotations

import copy
from pathlib import Path

import torch
from torch import nn

from optcg_ai.cards import F_CARD, CardDB
from optcg_ai.cardtext import TextTable
from optcg_ai.encode import ACTION_KINDS, F_SCALAR, F_TOK, F_TOK_V1, F_TOK_V2, N_CHOICE, ZONES, Batch
from optcg_ai.enums import BUTTON_TYPES

N_SEGMENTS = 4  # name, types, effect, trigger


def _mlp(d_in: int, d_hidden: int, d_out: int) -> nn.Sequential:
    return nn.Sequential(nn.Linear(d_in, d_hidden), nn.ReLU(), nn.Linear(d_hidden, d_out))


class CardTextReader(nn.Module):
    """One vector per card from its words: word + value + segment embeddings, a small transformer, a mean over the
    real words. A card with no words (unknown, or no official text) gets zeros."""

    def __init__(self, vocab: int, d: int, layers: int = 2, heads: int = 4):
        super().__init__()
        self.word_emb = nn.Embedding(max(vocab, 2), d, padding_idx=0)
        self.value_proj = nn.Linear(1, d)
        self.seg_emb = nn.Embedding(N_SEGMENTS, d)
        layer = nn.TransformerEncoderLayer(d, heads, dim_feedforward=4 * d, dropout=0.0, batch_first=True)
        self.encoder = nn.TransformerEncoder(layer, layers, enable_nested_tensor=False)
        self.out = nn.Linear(d, d)

    def forward(self, words: torch.Tensor, values: torch.Tensor, segments: torch.Tensor) -> torch.Tensor:
        mask = words != 0                                                    # [n, L]
        used = mask.any(0)
        length = int(used.nonzero().max()) + 1 if used.any() else 1         # drop columns no card here uses
        words, values, segments, mask = words[:, :length], values[:, :length], segments[:, :length], mask[:, :length]
        x = self.word_emb(words) + self.value_proj(values.unsqueeze(-1)) + self.seg_emb(segments)
        empty = ~mask.any(1)
        pad = ~mask
        pad[empty, 0] = False  # an all-padding row would make attention NaN; its output is zeroed below
        h = self.encoder(x, src_key_padding_mask=pad)
        m = mask.unsqueeze(-1).to(h.dtype)
        pooled = (h * m).sum(1) / m.sum(1).clamp(min=1)
        return self.out(pooled) * (~empty).unsqueeze(-1).to(h.dtype)


class PolicyValueNet(nn.Module):
    def __init__(self, n_cards: int, d: int = 128, layers: int = 2, heads: int = 4, inputs: int = 1,
                 vocab: int = 0, text_len: int = 0):
        super().__init__()
        self.config = {"n_cards": n_cards, "d": d, "layers": layers, "heads": heads, "inputs": inputs,
                       "vocab": vocab, "text_len": text_len}
        self.inputs = inputs
        self.card_emb = nn.Embedding(n_cards + 1, d)
        self.static_proj = nn.Linear(F_CARD, d)
        self.zone_emb = nn.Embedding(len(ZONES), d)
        # version 1 reads 8 token columns, 2 adds the battle marks, 3 the put-back and deck-knowledge columns
        self.feat_cols = F_TOK if inputs >= 3 else F_TOK_V2 if inputs == 2 else F_TOK_V1
        self.feat_proj = nn.Linear(self.feat_cols, d)
        if inputs >= 2:
            self.reader = CardTextReader(vocab, d, layers=2, heads=heads)
            shape = (n_cards + 1, max(text_len, 1))
            self.register_buffer("text_words", torch.zeros(shape, dtype=torch.long))
            self.register_buffer("text_values", torch.zeros(shape, dtype=torch.float32))
            self.register_buffer("text_segments", torch.zeros(shape, dtype=torch.long))
        self._text_cache: torch.Tensor | None = None  # inference only: each card's text vector, once read
        self._text_cached: torch.Tensor | None = None
        layer = nn.TransformerEncoderLayer(d, heads, dim_feedforward=4 * d, dropout=0.0, batch_first=True)
        self.encoder = nn.TransformerEncoder(layer, layers, enable_nested_tensor=False)
        self.state_mlp = _mlp(2 * d + F_SCALAR, 2 * d, d)
        self.kind_emb = nn.Embedding(len(ACTION_KINDS), d)
        self.button_emb = nn.Embedding(len(BUTTON_TYPES) + 1, d)
        self.choice_emb = nn.Embedding(N_CHOICE, d)
        self.src_proj = nn.Linear(d, d)
        self.tgt_proj = nn.Linear(d, d)
        self.action_mlp = _mlp(d, d, d)
        self.logit_mlp = _mlp(2 * d, d, 1)
        self.value_mlp = _mlp(d, d, 1)

    def _drop_text_cache(self) -> None:
        self._text_cache = self._text_cached = None

    def train(self, mode: bool = True):
        # Entering training: the weights are about to change. Plain eval() calls (NetAgent makes one before every
        # batch of moves) keep the cache; the weights can't have changed since the last training step dropped it.
        if mode:
            self._drop_text_cache()
        return super().train(mode)

    def load_state_dict(self, *args, **kwargs):
        self._drop_text_cache()
        return super().load_state_dict(*args, **kwargs)

    def _card_text(self, uniq: torch.Tensor) -> torch.Tensor:
        """Text vectors for these card indices. Playing (eval mode, no gradients), each card's text is read once
        and kept until the weights may change (train(True), load_state_dict, set_text); training always reads
        afresh."""
        if self.training or torch.is_grad_enabled():
            return self.reader(self.text_words[uniq], self.text_values[uniq], self.text_segments[uniq])
        if self._text_cache is None:
            n, d = self.text_words.shape[0], self.config["d"]
            self._text_cache = torch.zeros(n, d, device=self.text_words.device)
            self._text_cached = torch.zeros(n, dtype=torch.bool, device=self.text_words.device)
        new = uniq[~self._text_cached[uniq]]
        if new.numel():
            self._text_cache[new] = self.reader(self.text_words[new], self.text_values[new], self.text_segments[new])
            self._text_cached[new] = True
        return self._text_cache[uniq]

    def set_text(self, table: TextTable) -> None:
        if self.inputs < 2:
            raise ValueError("a version-1 network reads no card text")
        if tuple(table.words.shape) != tuple(self.text_words.shape) or table.vocab_size > self.config["vocab"]:
            raise ValueError(f"text table {tuple(table.words.shape)} / vocab {table.vocab_size} doesn't fit this "
                             f"network ({tuple(self.text_words.shape)} / {self.config['vocab']})")
        self._drop_text_cache()
        with torch.no_grad():
            self.text_words.copy_(table.words)
            self.text_values.copy_(table.values)
            self.text_segments.copy_(table.segments)

    def forward(self, b: Batch) -> tuple[torch.Tensor, torch.Tensor]:
        feat = b.tok_feat[..., :self.feat_cols]
        tokens = (self.card_emb(b.tok_card) + self.static_proj(b.tok_static)
                  + self.zone_emb(b.tok_zone) + self.feat_proj(feat))
        if self.inputs >= 2:
            uniq, inverse = b.tok_card.unique(return_inverse=True)
            tokens = tokens + self._card_text(uniq)[inverse]
        out = self.encoder(tokens, src_key_padding_mask=~b.tok_mask)          # [B, T, d]
        mask = b.tok_mask.unsqueeze(-1)
        mean = (out * mask).sum(1) / mask.sum(1).clamp(min=1)
        mx = out.masked_fill(~mask, float("-inf")).max(1).values
        h = self.state_mlp(torch.cat([mean, mx, b.scalars], dim=-1))          # [B, d]

        def gather(ptr: torch.Tensor) -> torch.Tensor:
            idx = ptr.clamp(min=0).unsqueeze(-1).expand(-1, -1, out.shape[-1])
            picked = out.gather(1, idx)
            return picked * (ptr >= 0).unsqueeze(-1)

        a = (self.kind_emb(b.act_kind) + self.button_emb(b.act_button) + self.choice_emb(b.act_choice)
             + self.src_proj(gather(b.act_src)) + self.tgt_proj(gather(b.act_tgt)))
        a = self.action_mlp(a)                                                 # [B, A, d]
        hs = h.unsqueeze(1).expand(-1, a.shape[1], -1)
        logits = self.logit_mlp(torch.cat([hs, a], dim=-1)).squeeze(-1)
        logits = logits.masked_fill(~b.act_mask, float("-inf"))
        value = torch.tanh(self.value_mlp(h).squeeze(-1))
        return logits, value


@torch.no_grad()
def mean_top_prob(net: PolicyValueNet, encs: list, device="cpu", chunk: int = 256) -> float | None:
    """How sure a network is: its average chance on its favourite move over these decisions (None if none)."""
    if not encs:
        return None
    from optcg_ai.encode import collate
    was_training = net.training
    net.eval()
    total = 0.0
    for start in range(0, len(encs), chunk):
        logits, _ = net(collate(encs[start:start + chunk]).to(device))
        total += torch.softmax(logits, dim=1).max(1).values.sum().item()
    net.train(was_training)
    return total / len(encs)


def text_net(db: CardDB, table: TextTable, d: int = 128, layers: int = 2, heads: int = 4,
             inputs: int = 3) -> PolicyValueNet:
    """A new network holding this card text (version 3 unless asked for 2)."""
    net = PolicyValueNet(db.size, d=d, layers=layers, heads=heads, inputs=inputs, vocab=table.vocab_size,
                         text_len=table.words.shape[1])
    net.set_text(table)
    return net


def widen_to_v3(blob: dict) -> dict:
    """A version 2 checkpoint as version 3. The new token columns get zero weights, and zero Adam moments when the
    blob carries its optimizer, so the network gives the same outputs until training moves them."""
    config = dict(blob["config"])
    if config.get("inputs", 1) != 2:
        raise ValueError(f"only version 2 checkpoints widen to version 3, not version {config.get('inputs', 1)}")
    names = [n for n, _ in from_config(config).named_parameters()]  # the optimizer's parameter order

    def pad(t: torch.Tensor) -> torch.Tensor:
        return torch.cat([t, t.new_zeros(t.shape[0], F_TOK - t.shape[1])], dim=1)

    state = dict(blob["state_dict"])
    state["feat_proj.weight"] = pad(state["feat_proj.weight"])
    out = {**blob, "config": {**config, "inputs": 3}, "state_dict": state}
    if "optimizer" in blob:
        opt = copy.deepcopy(blob["optimizer"])
        moments = opt["state"].get(names.index("feat_proj.weight"))
        for key in ("exp_avg", "exp_avg_sq"):
            if moments and key in moments:
                moments[key] = pad(moments[key])
        out["optimizer"] = opt
    return out


def fit_state(net: PolicyValueNet, blob: dict) -> dict:
    """A checkpoint's weights for this network: a version 2 snapshot going into a version 3 network is widened first
    (a restore to an update from before the run was widened)."""
    if net.inputs == 3 and blob["config"].get("inputs", 1) == 2:
        return widen_to_v3({"config": blob["config"], "state_dict": blob["state_dict"]})["state_dict"]
    return blob["state_dict"]


def from_config(config: dict) -> PolicyValueNet:
    """The network a checkpoint's config describes (no "inputs" key: a rocks_v1 network)."""
    return PolicyValueNet(**{"inputs": 1, **config})


def save(net: PolicyValueNet, path: Path) -> None:
    torch.save({"config": net.config, "state_dict": net.state_dict()}, path)


def load(path: Path, n_cards: int) -> PolicyValueNet:
    blob = torch.load(path, map_location="cpu", weights_only=True)
    config = dict(blob["config"])
    if config["n_cards"] != n_cards:
        raise ValueError(f"checkpoint was built for {config['n_cards']} cards, this card DB has {n_cards}")
    net = from_config(config)
    net.load_state_dict(blob["state_dict"])
    return net
