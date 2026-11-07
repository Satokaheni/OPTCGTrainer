"""Policy/value network: a small transformer over card tokens that scores each legal action."""
from __future__ import annotations

from pathlib import Path

import torch
from torch import nn

from optcg_ai.cards import F_CARD
from optcg_ai.encode import ACTION_KINDS, F_SCALAR, F_TOK, N_CHOICE, ZONES, Batch
from optcg_ai.enums import BUTTON_TYPES


def _mlp(d_in: int, d_hidden: int, d_out: int) -> nn.Sequential:
    return nn.Sequential(nn.Linear(d_in, d_hidden), nn.ReLU(), nn.Linear(d_hidden, d_out))


class PolicyValueNet(nn.Module):
    def __init__(self, n_cards: int, d: int = 128, layers: int = 2, heads: int = 4):
        super().__init__()
        self.config = {"n_cards": n_cards, "d": d, "layers": layers, "heads": heads}
        self.card_emb = nn.Embedding(n_cards + 1, d)
        self.static_proj = nn.Linear(F_CARD, d)
        self.zone_emb = nn.Embedding(len(ZONES), d)
        self.feat_proj = nn.Linear(F_TOK, d)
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

    def forward(self, b: Batch) -> tuple[torch.Tensor, torch.Tensor]:
        tokens = (self.card_emb(b.tok_card) + self.static_proj(b.tok_static)
                  + self.zone_emb(b.tok_zone) + self.feat_proj(b.tok_feat))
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


def save(net: PolicyValueNet, path: Path) -> None:
    torch.save({"config": net.config, "state_dict": net.state_dict()}, path)


def load(path: Path, n_cards: int) -> PolicyValueNet:
    blob = torch.load(path, map_location="cpu", weights_only=True)
    config = dict(blob["config"])
    if config["n_cards"] != n_cards:
        raise ValueError(f"checkpoint was built for {config['n_cards']} cards, this card DB has {n_cards}")
    net = PolicyValueNet(**config)
    net.load_state_dict(blob["state_dict"])
    return net
