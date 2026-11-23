# Look-ahead for hidden-card games: research report

Look-ahead (search) for AI in imperfect-information card games, used with a learned policy/value net: determinization (PIMC) vs information-set MCTS vs belief-based search, how hidden cards and the opponent's deck are sampled, strategy fusion, keeping the search from peeking, search at only some decisions (counters/blocks), few-simulation search on a laptop, and whether search is used only at play time or also for training targets. Context: One Piece TCG AI (Rocks deck) trained by PPO self-play on a slow Unity sim (~2,000 games/h); it loses by mis-timing counters (spends them at 4-5 life, short ~2,000 power on the final hit); a Rust engine with ~7 us seeded "copy as a seat sees it" (unknown cards redrawn from both decklists minus seen cards) and a Python link is coming; the net runs in Python (~0.63 ms per call); the AI must never see the human's hidden cards.

22 of 22 items researched. Values the research agents could not confirm are left out of each item's body and named under "Not confirmed".

## Contents

1. [Rubin 2026, unsound search with policy and value nets in Legends of Code and Magic](#item-1)
2. [Kaggle Pokemon TCG AI Battle Challenge 2026](#item-2)
3. [Ataraxos and the update-equivalence framework (mirror descent search)](#item-3)
4. [AlphaZe** and MAPLE](#item-4)
5. [Information Set MCTS and re-determinizing ISMCTS](#item-5)
6. [Hearthstone and other card-game search agents](#item-6)
7. [Magic The Gathering determinized MCTS and learned deck belief](#item-7)
8. [Choosing when to search](#item-8)
9. [Gumbel AlphaZero and cheap-search tools](#item-9)
10. [AlphaZero and Expert Iteration](#item-10)
11. [KataGo training tricks and MuZero Reanalyse](#item-11)
12. [No-search counterpoints (ByteRL, DeepNash)](#item-12)
13. [PerfectDou and Suphx](#item-13)
14. [Bridge PIMC (GIB, Ben) and why PIMC works](#item-14)
15. [PIMC fixes (alpha-mu, EPIMC, mixed beliefs)](#item-15)
16. [Skat (Kermit), learned card inference and GO-MCTS](#item-16)
17. [DeltaDou](#item-17)
18. [Hanabi SPARTA, Learned Belief Search and RL Search](#item-18)
19. [Pluribus and DeepStack depth-limited search](#item-19)
20. [ReBeL, Student of Games and Obscuro](#item-20)
21. [Pokemon Showdown search bots](#item-21)
22. [Cicero and piKL](#item-22)

<a id="item-1"></a>
## 1. Rubin 2026, unsound search with policy and value nets in Legends of Code and Magic

*Card-game search with a net*

### Basic Info

**Name**

Unsound Search with Policy and Value Networks in Legends of Code and Magic (Rubin 2026): PIMC-style beam search over own-turn plans with imitation-learned policy/value nets

**Year and authors**

2026 (arXiv 2609.06816v1, submitted 6 Sep 2026, cs.AI; same PDF on Zenodo doi:10.5281/zenodo.22547763). Single author: Dustin Rubin, Georgia Institute of Technology. Preprint, not peer reviewed: 6 pages, 3 figures, 1 table, no venue listed. The acknowledgments say AI assistance was used for coding, review and grammar, and the Rust engine was built with LLM-based coding. I read the full PDF text, so the details below are from the paper, not an abstract summary.

**Game**

Legends of Code and Magic (LoCM) 1.5 under COG 2022 competition rules, battle phase only. ByteRL drafts both decks, so both players start with identical 30-card decks. The 120-card pool is randomly generated each game, so agents must generalize over card features. The opponent is ByteRL, the COG 2022 champion of both tracks (search-free LSTM policy).

**Hidden information**

The opponent's hand and the contents and order of their deck; your own draw order. The paper puts the belief state at about 2^101 at battle start, too many to enumerate. In the paper's protocol the decks are actually identical, so assuming the opponent has 'the same cards as us' would equal the exact list. The agent still faces combinatorial hand and draw-order uncertainty. Disambiguation is strong: Fig. 1d shows the log2 count of consistent opponent hidden states shrinking from roughly 100 bits toward roughly 60 over the first battle turns.

**Sources**

https://arxiv.org/abs/2609.06816 (abstract page); https://arxiv.org/html/2609.06816v1 (HTML); https://arxiv.org/pdf/2609.06816v1 (full PDF text read, including Fig. 1-3 labels, Table I and the references); https://zenodo.org/doi/10.5281/zenodo.22547763 (Zenodo record: CC BY-NC-ND 4.0, only main.pdf, no linked code). Cited context: ByteRL arXiv 2303.04096; Haluska and Schmid, 'Learning to beat ByteRL', arXiv 2404.16689; Long et al. AAAI 2010.

**Code engine availability**

Not public. No code, engine or weights are linked from arXiv or Zenodo, and web and GitHub searches found no repository. The Zenodo PDF is CC BY-NC-ND 4.0, and arXiv distributes it under its non-exclusive license 1.0. The Rust LoCM 1.5 reimplementation (443x faster than gym-locm) is described but not released. The certified results ran on the official LoCM referee, which is public.

### Search Method

**Search family**

PIMC/determinization with learned nets. Beam search over the agent's own-turn action sequences ('plans', ending in pass) produces candidate plans. Each plan is scored in W sampled opponent worlds: one opponent reply turn is rolled out and the value head scores the leaf. Scores are averaged across worlds and the plan with the best mean is executed. The author calls it 'essentially PIMC with the policy and state valuation coming from learned networks', and deliberately unsound (strategy fusion, non-locality). There is no MCTS, no ISMCTS and no CFR.

**Search unit and horizon**

The search unit is a whole own-turn plan, a sequence of actions ending in pass. The certified configuration uses beam 24 and 'seven expansions'; the paper does not define the latter, which is probably beam depth or steps. The horizon runs through exactly one opponent reply turn, then the value head scores the state at the start of the agent's next turn. 'More depth does not increase agent quality.' The paper says most of the value comes from 'evaluating plans', meaning composing a full turn and scoring its result. Wider beams kept helping: Fig. 2a shows beam 12 to 96 at +6.05 points pooled, p=0.0001, replicated.

**Hidden card sampling**

The opponent's remaining hand and deck are sampled from a prior over draftable cards, then filtered by game rules for consistency. The paper describes 'a partial filter ensuring sampling from consistent worlds', used instead of a recurrent belief net. Known-impossible states are eliminated. Prior options tested: (1) uniform over the draftable pool; (2) a pick model from the runner-up's (NeteaseOPD's) drafting choices, alone or mixed 50/50 with uniform; (3) assume the opponent picked the same cards as us; (4) the exact decklist. There is no likelihood weighting by the opponent's in-game choices. World counts: up to 384 worlds per decision in the certified config, evaluated in chunks under a 185 ms budget. The ablation (Fig. 2b: W = 16, 32, 64, 128) saturates at about 32 worlds, and beyond 32 'adding more does not increase performance'. The engine gives 'full control over the distribution of randomness' for determinization.

**Opponent decklist assumption**

This is measured, from internal (uncertified) head-to-head runs vs ByteRL. Uniform over the pool: 50.5%. Runner-up (NeteaseOPD) draft prior: 56.6%. Exact list: 59.6%. Table I's caption says the first two were run at W=64. Game counts are not given, and the paper notes about +/-3 points of noise at 1,000 games. With the exact list and the ByteRL-imitation policy, the certified result is 60.4% over 500 games. The strictest certified headline uses the NeteaseOPD net with NeteaseOPD prior mixed 50/50 with uniform and no knowledge of the opponent's deck: 51.35%. So decklist knowledge is worth about 9 points (uniform to exact), and a good prior recovers about two thirds of that gap. Caveat: in this protocol both decks are identical, so the 'same as ours' prior is effectively exact. Its result is not reported separately.

**Strategy fusion and fixes**

Strategy fusion is acknowledged in theory but not measured directly, and nothing is done to fix it. The argument is indirect: LoCM sits in the region where Long et al.'s three properties say PIMC defects are cheap (high leaf correlation, bias near 0.5, strong disambiguation). The design avoids most fusion structurally, because the agent commits to its own full turn before any hidden information is revealed. Fusion could only enter through the single opponent reply turn, which is simulated with the opponent's hidden cards fixed inside each world. No per-decision analysis of fusion errors is given.

**Depth and leaf evaluation**

The value head is used at the leaf, after the agent's own plan plus one opponent reply turn; there are no rollouts to game end. Depth beyond that did not help ('More depth does not increase agent quality'). The value head is a regression on game outcome from imitation self-play corpora. The paper suggests 'a saturated value net plus plan search may be the primary driver of performance even if the policy has more to learn'. Imitation fidelity did not track playing strength.

**Sample sharing and variance reduction**

Scores are averaged over the same W worlds for every plan ('We average scores across worlds and the plan with the highest average is executed'). This implies shared worlds across candidate plans, but the paper never says 'common random numbers', and whether the opponent rollout's randomness is shared per world is not stated. Extra worlds stop helping at about 32 (Fig. 2b), even though the certified agent uses up to 384 when the clock allows. For evaluation, the certified games use pre-registered, disjoint seed blocks, alternate the first player, and report Wilson 95% intervals.

**Search regularization to blueprint**

None. There is no KL penalty, magnet, deviation threshold or fallback to the greedy policy. The best mean-scoring plan is always played. Search was a huge net gain over the policy (+24.6 points), so no guard was needed here. That contrasts with the Pokemon TCG results, where a strong policy was hard to beat.

### Net Integration

**Policy prior use**

The policy head generates and ranks candidate actions in the beam search over own-turn plans. The paper does not say whether beam scoring uses policy log-probabilities or the value head at intermediate states. The policy presumably also plays the opponent's reply turn in each world. Without search, the same net playing policy argmax scores 26.8% vs ByteRL (n=497, certified).

**Value net use**

A dual-head feed-forward network (2.5M and 10M parameter variants; layer details not given). The value head is trained by regression to final game outcome on teacher self-play corpora: 126k NeteaseOPD self-play games, or 80k ByteRL self-play games of which 36k were used. Temperature-sampled early corpora were excluded from value targets. It is not a perfect-information critic, since it sees only its own side. Calibration on search-reached states (after one opponent reply in sampled worlds) is not checked. Quadrupling the data moved win rate about 8 points for both model sizes; model size itself did not matter.

**Search for training targets**

Play time only. Both heads are trained by behavior cloning on teacher self-play; search outputs are never used as training targets, and no headline agent is trained or fine-tuned against ByteRL. The paper cites ByteRL's finding that training-time search lost to generating more games because of simulator throughput. Its own claim is that a 443x faster engine makes decision-time search affordable. The value of search-generated targets is not measured.

**Cheap search tricks**

A fast Rust engine (443x gym-locm games per second) makes many world copies cheap. Worlds are evaluated in chunks against a 185 ms deadline with a safety margin under the 200 ms move clock. The paper relies on GPU-parallel net inference via libtorch on an A10G, and says the parallelism is needed to fit the time limit. Its suggestion is that smaller nets could buy more search under the clock, since model size did not help. The truncated horizon (one opponent reply plus a value leaf) avoids long rollouts. No Gumbel tricks or playout caps.

**Training throughput vs search tradeoff**

This was not tested as an equal-compute comparison of training-time search versus more games. The paper's position is that the competition capped decision-time compute (200 ms, 256 MB) but not training compute, and the incumbent won by scaling training. Decision-time search on top of a cheaply imitated policy beat ByteRL's 'industrial scale' training. Quadrupling imitation data gave about +8 points, while search gave +24.6 points for the same net.

### Cost and Scale

**Compute per decision**

Certified: beam 24, seven expansions, up to 384 worlds per decision, 185 ms per move budget under the 200 ms timer. Hardware was an AWS g5.2xlarge (NVIDIA A10G GPU, 8 vCPU, 32 GB). Peak memory was about 0.9 GB with search and about 535 MB without (libtorch alone exceeds the 256 MB competition cap); ByteRL peaks at about 37 MB. The engine runs 443x gym-locm's games per second; no absolute simulations-per-second figure is given. Exploitability runs used W=16 and W=64, far below the certified budget.

**Training compute**

Imitation corpora of 126k NeteaseOPD self-play games and 80k ByteRL self-play games (36k used), on a grid of data size and model size (2.5M and 10M parameters). The paper says this was trained 'on cheap hardware'; GPU hours are not reported. Each best-response attack ran 250 PPO iterations of 512 games, about 128k games, against a frozen defender.

### Results

**Strength gain from search**

Large and certified. With the same NeteaseOPD-imitation net vs ByteRL on the official referee and clock: greedy policy argmax scored 26.8% (n=497); plan search scored 51.35%, Wilson 95% CI [50.37, 52.33], over 10,000 pre-registered games. That is +24.6 points from search. With a ByteRL-imitation net and the exact opponent list, the certified result is 60.4% over 500 games. Ablations (internal runs): beam 12 to 96 gives +6.05 points pooled (p=0.0001, replicated); worlds saturate at about 32; more depth gives nothing. The decklist prior matters by about 9 points (uniform 50.5 / prior 56.6 / exact 59.6). By seat: 54-56% going first, 46.6% going second.

**Results vs humans or baselines**

No human games. It beats ByteRL, the LoCM COG 2022 champion of both tracks, at 51.35% certified with no deck knowledge (60.4% with the exact list), despite never training on or against ByteRL in the headline line. It would not be a legal competition entry because it exceeds the 256 MB memory cap and relies on a GPU. In the replicated best-response attack, it is more robust than ByteRL at every iteration.

**Evaluation protocol and power**

Certified mode: the official LoCM referee and 200 ms timer, the agent in an isolated process talking the competition protocol, pre-registered game counts and disjoint seed blocks, alternating first player, and Wilson 95% intervals. Power was planned from estimated win rates because about +/-3 points of noise at 1,000 games was observed. The 10,000-game headline resolves a 1.35-point edge. Internal ablations (decklist priors, beam, worlds) have no stated game counts and no CIs except the beam p-value. Opponent pool: ByteRL only for strength, plus PPO best-response attackers for robustness. Table I's labels are inconsistent: rows are labeled W=16/W=64, but the caption says both head-to-head numbers are W=64 with different priors.

**Exploitability probe**

Yes. It replicates the Haluska and Schmid protocol: a PPO best-response attacker fine-tuned against the frozen defender for 250 iterations of 512 games on a fixed 32-deck pool, with defenders running with the opponent's list known. Results are the attacker's win rate, converged (mean of last 5) / peak. ByteRL: 90.1 / 97.0 (original paper 90.4), reaching 90% within 50 iterations. Plan search W=16: 61.9 / 65.0. Plan search W=64: 69.3 / 74.5. Search cuts converged exploitability by 21-28 points, oddly with more worlds being somewhat more exploitable. Caveats: one run per defender, a reduced budget, and the certified agent's exploitability is unmeasured ('likely higher').

**Deck specificity**

The nets are not tied to one deck: LoCM cards are procedurally generated per game, and the nets use per-card feature atoms. In the evaluation both players use identical ByteRL-drafted decks, so deck choice is removed as a variable. Drafting is not studied. Deck-list knowledge matters (about 9 points, uniform to exact list), but deck construction does not enter the comparison.

**Known failures**

(1) Resource limits: 0.9 GB memory versus the 256 MB cap, so it is not a valid competition entry, plus a possible GPU dependence the official hardware may not have had. (2) Unsoundness: strategy fusion and non-locality are argued to be cheap via the Long et al. properties, not measured or fixed. (3) Exploitability: still 62-69% for a best-responder at W=16/64, and the certified agent is untested; one run each. (4) Head-to-head strength does not predict robustness: closely matched agents are 28 points apart against a best-responder. (5) Imitation fidelity does not predict strength. (6) Seat asymmetry: 46.6% going second. (7) Reporting gaps: internal game counts missing, Table I labels inconsistent, the 59.6 (internal) vs 60.4 (certified) exact-list numbers could be confused, and the opponent-rollout policy and chance handling are unspecified. (8) Structural PIMC measurements use only 32 decks. (9) Battle phase only.

### Fair Play

**Hidden info leak safeguards**

For all certified results, the agent runs in an isolated process that receives only the partially observable data from the official referee via the competition protocol. It rebuilds a game in its own Rust engine from that view and searches 'using only the information it has available'. The nets only ever see their own player's cards. Sampled worlds are consistency-filtered against public information. The headline claims do not depend on the reimplemented engine's correctness. Separately, the engine was tested to play games exactly like the reference implementation.

**Rng and seed isolation**

This is structural: the live game runs in the official referee process with its own seeds, and the agent's Rust engine samples worlds with its own randomness. The agent therefore cannot reach the real deck order or the referee's RNG state. Certified seeds were pre-chosen and disjoint across tests. The paper does not describe how the sampler's own RNG streams are seeded.

### Relevance

**Relevance to our setup**

This is the closest published analogue to our plan. It uses a fast seeded Rust engine with copies of what a seat can see. Nets see only their own side. Search is PIMC over sampled opponent worlds, with the opponent's next turn rolled out by the policy and a value head at the leaf, and the plain policy/value net comes from cheap training. Mapping to Rocks: a counter or block decision happens on the opponent's turn. The 'plan' is our counter commitment for this attack, or for the rest of the defence. The 'opponent reply' is the remainder of the opponent's turn played by our PPO policy on the opponent's seat view in each sampled world. The leaf is our value head at the start of our next turn. Our redraws from both decklists minus seen cards correspond to Rubin's 'exact list' condition, his best (59.6 vs 56.6 prior vs 50.5 uniform). If the human's list is not actually known, expect several points less. Our PPO net (0.63 ms) with about 7 us copies can afford W=32 for a handful of candidates in 1-2 s on CPU, or much less with batching. Rubin found worlds saturate near 32 and depth beyond one opponent turn adds nothing. The one thing to copy: score each candidate commitment on the same ~32 sampled worlds by rolling out only the rest of the opponent's turn with the policy and reading the value head, then pick the best mean. Do not search deeper, and do not build ISMCTS or CFR. Caveat: LoCM's favorable PIMC properties (high leaf correlation, strong disambiguation) are measured there, not here. Checking leaf correlation on our counter decisions with the Rust copies would be cheap and worth doing first.

### Not confirmed

- pimc_property_measurements
- opponent_model_in_search
- opponent_observation_in_simulation
- chance_nodes
- action_factoring_for_multiselect
- laptop_feasibility
- which_decisions_and_trigger

<a id="item-2"></a>
## 2. Kaggle Pokemon TCG AI Battle Challenge 2026

*Card-game search with a net*

### Basic Info

**Name**

Kaggle Pokemon TCG AI Battle Challenge 2026 (PTCG ABC): Simulation ladder, Strategy writeups and post-competition Playground. Search vs search-free self-play RL in a real TCG

**Year and authors**

2026. Hosted on Kaggle by The Pokemon Company with HEROZ and the Matsuo Institute. Simulation track ran 16 Jun to 17 Aug 2026; the leaderboard was final around 31 Aug (6,807 teams, 12,967 submissions). The Strategy hackathon, where writeups were judged, closed mid-Sep 2026; a later Playground ladder ran Oct-Nov 2026. Everything is community writeups and code, none peer reviewed. Final Simulation top 8: 1 Luca (yijiey, 1398.2), 2 palsystem (1297.8), 3 Unown Gradiant (1280.5), 4 flg (1266.1), 5 Petit Canard (1257.3), 6 KawattaTaido, 7 LumenLiquidity, 8 Yaruki Genki Miwa Haruki. Other sources: 'Makkkelyie' is GitHub user Danni (Kelly) Mao (Kaggle: kellydannimao), whose work is on the Playground ladder, not the main Simulation track. 'Real but Conditional' is by Bruno Ramos Martins (Strategy writeup, 7 Aug 2026). pkm-cabt-ppo is by TomatoCream / jibai-devs. Verification summary: the brief's claims are verified, with three corrections. (a) The top three were search-free at play time, but palsystem (2nd) used a limited breadth-first lookahead over our own public follow-up choices as input features, and 5th-place Petit Canard used Gumbel search worth +6.4 points. (b) Makkkelyie's search was on the Playground ladder, and its gating parameter defaulted to always searching single-pick decisions. (c) pkm-cabt-ppo's expert iteration is implemented but never evaluated.

**Game**

The Pokemon Trading Card Game with 60-card decks from a restricted competition card pool (Petit Canard counts 1,267 cards). Games run on the cabt C++ engine inside kaggle-environments. The engine presents only legal options; the agent returns option indices, and must return a 60-card deck when select is None. Ladder episodes are best-of-three matches (stated for the Playground; the main track uses the same interpreter). Ranking uses a Gaussian skill rating with mu0=600, and only the latest 2 submissions per team are active.

**Hidden information**

The opponent's hand (only its count is visible), both deck orders, face-down prize cards (shown as None), the opponent's face-down Active at setup, and the opponent's 60-card list. The metagame held thousands of lists: 3,593 distinct decks in official metagame data per Luca, 3,341 in palsystem's pool, and about 500 trained on by Unown. Your own prizes are hidden until revealed. Coin flips, shuffles and draws are stochastic. Some information becomes deducible from history, for example prizes after searching the full deck, and the tracked top card.

**Sources**

https://www.kaggle.com/competitions/pokemon-tcg-ai-battle/overview ; https://www.kaggle.com/competitions/pokemon-tcg-ai-battle/leaderboard (final standings) ; https://www.kaggle.com/competitions/pokemon-tcg-ai-battle/discussion/738791 (recap) ; https://www.kaggle.com/competitions/pokemon-tcg-ai-battle-challenge-strategy/hackathon-winners ; 1st Luca: https://www.kaggle.com/competitions/pokemon-tcg-ai-battle-challenge-strategy/writeups/new-writeup-1784257142000 ; 2nd palsystem: https://www.kaggle.com/competitions/pokemon-tcg-ai-battle-challenge-strategy/writeups/new-writeup-1788449799640 ; 3rd Unown Gradiant: https://www.kaggle.com/competitions/pokemon-tcg-ai-battle-challenge-strategy/writeups/team-unown-gradiant-solution-all-decks-on-hand ; 4th flg: https://www.kaggle.com/competitions/pokemon-tcg-ai-battle-challenge-strategy/writeups/new-writeup-1782463123738 ; 5th Petit Canard (Gumbel search): https://www.kaggle.com/competitions/pokemon-tcg-ai-battle-challenge-strategy/writeups/new-writeup-1787069823045 ; Real but Conditional (ISMCTS): https://www.kaggle.com/competitions/pokemon-tcg-ai-battle-challenge-strategy/writeups/real-but-conditional ; Makkkelyie / Kelly Mao: https://github.com/Makkkelyie/pokemon-tcg-ai (README read) and https://www.kaggle.com/code/kellydannimao/ptcg-local-harness-meta-analysis-and-search (policy_search.py and meta.py read) ; pkm-cabt-ppo: https://huggingface.co/TomatoCream/pkm-cabt-ppo and https://github.com/jibai-devs/pkm (README, LEARNINGS.md, docs/ENGINE.md, docs/RL_PLAN.md, pkm/mcts/search.py, pkm/mcts/determinize.py read) ; cabt docs: https://matsuoinstitute.github.io/cabt/ ; secondary: https://speakerdeck.com/go5paopao/furikaeri (pao retrospective, 15 Oct 2026) and https://cosmiccreature.mataroa.blog/blog/cosmics-ptcg-competition-1/

**Code engine availability**

Engine: a prebuilt libcg.so ships in the kaggle_environments pip package, exposing a 13-function C ABI that includes SearchBegin/Step/End/Release. Kaggle's Python wrapper covers only 6 of them; teams bound the search API themselves via ctypes. The hosts released the C++ source on 1 Jul 2026 under a Competition-Use-Only license. Rules 2.4/3.6b forbid publicly sharing 'Pokemon Elements' (card data, deck recipes, simulator). Code: Luca at github.com/yijieyuan/kaggle-pokemon-tcg (writeup MIT); Makkkelyie at github.com/Makkkelyie/pokemon-tcg-ai (MIT), built on Dipam Chakraborty's public policy/value net (MIT); pkm-cabt-ppo at github.com/jibai-devs/pkm (no license file) with weights on HF TomatoCream/pkm-cabt-ppo (license not stated). Top-team weights are mostly not public.

### Search Method

**Search family**

Mixed across the field. (1) Top 3 (Luca, palsystem, Unown Gradiant) and 4th (flg): no search at play time; transformer or pointer policies played by argmax. palsystem did run a limited breadth-first lookahead over our own public follow-up selections in a modified engine, stopping when the opponent must act or hidden information is needed, but only to build per-option 'transition features'. (2) 5th Petit Canard: Gumbel MCTS (mctx-style) with determinization, a fresh sampled world per simulation. (3) Makkkelyie: flat policy-guided determinized Monte-Carlo, a root-only bandit over the top-k policy candidates (PUCT or uniform allocation) with policy rollouts and a value leaf; in other words PIMC. (4) Real but Conditional: plain single-observer ISMCTS (SO-ISMCTS) with UCB1, uniform random rollouts and terminal reward. (5) pkm-cabt-ppo: determinized PUCT MCTS with one tree per determinization and root visits summed. That is ensemble determinization, not a shared information-set tree, despite being called IS-MCTS. (6) Unown: 'value-based MCTS', details not given.

**Search unit and horizon**

Makkkelyie: one root action, for single-pick decisions only. It applies the action, then rolls out to `depth` turn boundaries (default 1, the end of the current turn) and reads the value head; a 'none' variant reads the value head right after the action. Petit Canard: every simulation restarts from the root and stops at the beginning of our next turn, so it passes through the opponent's reply turn. Value is read only at our own decision points, so candidates are compared at the same point in game time. Real but Conditional: random rollouts to game end, plus an exploratory variant with a static leaf V(s). pkm: a PUCT tree per decision with a value-net leaf and no rollouts, 32 simulations. palsystem: breadth-first over our own public choices within the turn, used for features only.

**Hidden card sampling**

Makkkelyie: 4-8 determinizations per decision. Our own unknown cards come from our decklist minus seen cards (Dipam tracker). The opponent's unknown cards come from one ladder decklist chosen per world. The pool is ladder lists with usage counts; among lists with the maximum containment of revealed opponent cards (active, bench, attached energy, discard, known hand/deck cards), one is sampled proportional to usage. Petit Canard: revealed cards are matched by Jaccard similarity to the replay decklists, the nearest list fills the remainder, and each simulation uses a fresh world. Real but Conditional: three conditions. Mirror uses the known list; ladder default uses inert filler placeholder cards; self-deck assumes the opponent plays our list. pkm: unseen multiset = decklist minus hand, board, discard, revealed prizes and seen deck cards, shuffled into deck, prizes and hand. The opponent list is visible cards plus padding: basics and energy, or archetype-weighted staples from an archetype classifier. The face-down Active is forced to be a Basic, 2 determinizations in expert-iteration training, and the exact list in self-play. Luca deliberately used no sampling or Bayesian priors, giving the model only facts and bounds from history. KawattaTaido (6th) used 'Bayesian hidden-hand estimation' as input; not read in detail. No one I read weighted worlds by the opponent's observed choices.

**Opponent decklist assumption**

Measured only by Real but Conditional, and the effect is large. ISMCTS versus a heuristic was 0.780 [0.742, 0.814] with the list known (mirror, 500 paired seeds). With the list unknown and filler placeholders, it dropped to 0.506 [0.462, 0.550] (-27.4 points, McNemar p=1e-17), and on the live ladder it lost to the plain heuristic. Assuming the opponent plays our own list recovered +11.0 points (p=0.023). The authors conclude 'the binding constraint is the opponent model, not the search.' Makkkelyie used a ladder prior (usage-weighted, filtered by revealed cards) but did not ablate it against uniform. Petit Canard used the nearest replay list. Luca avoided priors, arguing they could underweight off-meta decks and so give those opponents an advantage.

**Strategy fusion and fixes**

No one measured strategy fusion directly. Related defects were found and fixed by Petit Canard. (a) 'One sampled world lies about chance': a draw that hits in the sampled world looks certain. Fix: spend the budget on breadth, many simulations each in a fresh world. (b) Not zero-sum across information sets: V(us) is not -V(them), because negating a pessimistic opponent value made search favor 'end turn'. Fix: evaluate only on our own turn and our own decision. (c) Ply depth is an unfair horizon. Fix: always stop at the start of our next turn. pkm keeps the first sampled child per edge, an acknowledged approximation that fuses chance outcomes, and sums per-world trees (PIMC). Unown suspected that partial observability limits search effectiveness.

**Pimc property measurements**

None found. The nearest statistic is Makkkelyie's Playground ladder analysis (1,665 BO3 matches, 2026-10-19): the first player wins 56.9% [55.3, 58.4] of games, and agents choose to go first 98.7% of the time. That is a bias-like quantity, not Long et al.'s measure.

**Chance nodes**

The cabt engine re-randomizes chance (coin flips, shuffles, draws) inside each search_step. Its RNG is seeded from std::random_device and cannot be injected. pkm keeps the first sampled child per edge. Makkkelyie re-runs search_begin for every simulation, so chance is resampled each time. Petit Canard samples a fresh world per simulation. No afterstates, bucketing or expectimax.

**Depth and leaf evaluation**

Makkkelyie: greedy rollouts to end of turn plus value head scored 0.490 at 508 ms per decision; reading the value head right after the action with 8 worlds scored 0.570 at 136 ms. The cheapest configuration was the best, though none differed from the policy. Real but Conditional: random-rollout ISMCTS rises with iterations then plateaus by about 1,000 (0.58 to 0.76 vs the heuristic). A hand-set leaf V(s) (prize, HP and threat terms; r=0.80 with outcome) beat random rollouts head-to-head, 0.680 [0.542, 0.792], but tied in the field (0.795 vs 0.775, p=0.72). Petit Canard: value net at the start of our next turn.

**Action factoring for multiselect**

Makkkelyie searches only single-pick decisions (maxCount=1, at least 2 options); multi-select choices are played by the policy's own decomposition. pkm: multi-pick nodes use as candidates the greedy pick sequence plus up to 5 sequences sampled from the policy, with priors proportional to sampled probability. STOP gets a uniform-ish share when minCount=0. Policy nets: Luca uses autoregressive picks with STOP once the minimum is met; attach and evolve are split into two picks (card, then target), and equivalent options are merged with multiplicity. palsystem predicts how many to choose, then takes the top-scoring items. Unown and pkm use pointer networks with autoregressive multi-select and a learned STOP.

**Sample sharing and variance reduction**

Makkkelyie uses common random numbers inside the search. A fixed set of `dets` worlds is drawn per decision, each with a fixed torch seed, and candidate j's n-th simulation uses world N[j] mod dets, so candidates are compared on the same worlds. Engine chance during search_step is not seedable, so the sharing is partial. Configurations tried: 4 worlds with rollouts and 8 worlds without; there was no saturation curve, and no setting beat the policy. Petit Canard deliberately does the opposite, a fresh world per simulation. For evaluation, paired common-random-numbers comparisons are impossible because engine shuffles cannot be seeded (Makkkelyie; other notebooks agree). Real but Conditional paired by seeds on its harness. Search saturation: Real but Conditional plateaus by about 1,000 iterations, and its adaptive budget matched a fixed 1,000-iteration run (-2.0 points, not significant).

**Search regularization to blueprint**

Makkkelyie has an explicit override rule: deviate from the policy argmax only if the candidate has at least min_visits rollouts (2-3) and a mean advantage of at least `margin` (0.05) over the argmax; otherwise play the argmax. The PUCT version almost never overrode the prior: 2 overrides in 159 searched decisions in one traced match. Petit Canard uses Gumbel search, whose root selection (Gumbel top-k plus sequential halving, completed Q-values) improves on the policy rather than replacing it. No KL or magnet regularization was found.

### Net Integration

**Policy prior use**

Makkkelyie: the top-k (k=4) candidates come from policy probabilities, which serve as PUCT priors. The gate is the top-1 minus top-2 probability, and the policy plays rollouts and all non-searched decisions. pkm: PUCT priors from the network, and sampled policy sequences generate multi-pick candidates. Petit Canard: Gumbel sampling of root candidates from policy logits. Real but Conditional: no learned policy.

**Value net use**

Makkkelyie: Dipam Chakraborty's public RL policy/value net scores leaves; calibration on search states was not checked. pkm: V(s)=tanh(MLP), trained as the PPO critic with MSE to GAE returns and potential-based prize shaping, used as the MCTS leaf. Training-only oracle critics: palsystem's PerfectDou-style critic saw hidden cards and the opponent's starting deck, and Unown's critic also saw hidden information. Neither was used at submission, and palsystem's critic-based re-ranking 'did not consistently improve play'. Luca: value head trained by MSE on bootstrapped return. flg: critic outputs P(win) minus P(loss), trained by cross-entropy to TD(lambda) targets.

**Search for training targets**

Tried by several teams; no measured success. pkm-cabt-ppo implemented expert iteration: both seats move by IS-MCTS with 32 simulations and 2 determinizations. Single-pick targets are KL(MCTS visits || policy) plus value MSE, and multi-pick targets behavior-clone the MCTS sequence. A checkpoint exists (00_basic/exit_latest.pt), but no evaluation was reported; the card's only results are 80-100% vs a random agent on about 20 games for the PPO agents. Petit Canard spent the first half of the competition on an AlphaZero-style loop. It reached about 20% against public 850-Elo bots at 'hundreds of engine steps per decision against one for PPO', and was abandoned because noisy search output makes a noisy training target. Luca: 'Search during training and inference. Neither sufficiently benefited the final approach.' pao's team (114th) used C++ search with AlphaZero-like learning and later judged that self-play RL at scale was the right direction. All top-8 finalists trained by PPO self-play.

**Cheap search tricks**

Makkkelyie: gating on policy uncertainty, top-k=4, and a time manager: per-decision budget = min(budget, 0.04 x (remaining pool - 60 s reserve)). Leaves can be the value head only (136 ms); heuristic rollouts are about 50x cheaper than net rollouts; CPU torch with 2 threads. Real but Conditional: adaptive budget t = max(0.05, (bank - 60)/80) seconds. Petit Canard: Gumbel root selection for few simulations. pkm: numpy-only inference at submission, and lazy observation validation; full pydantic validation would add 20 us to a 28 us search_step. palsystem: scores all options in one pass after building features.

**Training throughput vs search tradeoff**

Strong but uncontrolled evidence that more self-play beat search here. The top 3 were search-free, with billions of PPO steps. Unown found 'value-based MCTS was promising early on, but gains vanished beyond 1B training steps'. Petit Canard's AlphaZero loop lost to PPO throughput. pao's retrospective says top teams' scale (about 180 billion actions for 1st, a secondary claim) was decisive. No one ran an equal-compute comparison of search targets against extra games. Play-time search still helped one top-5 agent (+6.4 points).

### Selective Search

**Which decisions and trigger**

Makkkelyie: searches only single-pick decisions with at least 2 options, an available search_begin_input, and remaining time above the 60 s reserve. The uncertainty gate (top-1 minus top-2 prior below `gate`) defaults to gate=1.0, which searches every eligible decision, and the reported tables do not say whether a tighter gate was used. Forced decisions are skipped. Petit Canard: values only at our own decisions. pkm: falls back to the raw policy on single-option decisions and low time. Real but Conditional: every decision, with adaptive time. No team reported a game-condition trigger such as an attack at low life.

### Results

**Strength gain from search**

On top of a strong learned policy: (1) Makkkelyie (Playground, baseline deck, 100 BO3 matches each vs the same policy): argmax 0.550 [0.452, 0.644] as a sanity check; PUCT 4x4 with greedy rollouts 0.490 [0.394, 0.587]; uniform plus margin 0.480 [0.385, 0.577]; value leaf with 8 worlds 0.570 [0.472, 0.663]; 1.5 s budget 0.53 [0.37, 0.67] (40 matches). None distinguishable from the policy, so the submission played the policy. (2) Petit Canard (5th): Gumbel search +6.4 points against the archetype pool (0.71 to 0.77); game count and CI not given. (3) Unown (3rd): MCTS gains vanished after 1B steps. (4) Luca (1st): no sufficient benefit. (5) palsystem (2nd): beam search and critic re-ranking slower and not consistently better. On top of weak or no policies: Makkkelyie's determinized MC with heuristic rollouts (0.1 s) beat his heuristic 0.583 [0.494, 0.668] over 120 matches, but scored 0.025 against the public policy. Real but Conditional's ISMCTS beat its heuristic 0.780 in the mirror but only 0.506 with an unknown opponent list. Verdict on the brief: 'no measurable gain over the policy but helped a weak heuristic agent' is verified for Makkkelyie.

**Results vs humans or baselines**

No human matches reported. A Round 2 against or with The Pokemon Company was planned for late 2026; results not found. Ladder: Luca 1st at 1398.2, ahead of every team for 97.3% of tracked time from Day 2, though he won only about 50% against top Slowking decks. Petit Canard was 5th with search. Makkkelyie's Playground agents reached about 1022-1058 versus a ladder top of about 1359. Real but Conditional's ISMCTS lost to its own heuristic on the live ladder (497.8 vs 475.4 same-instant rating).

**Evaluation protocol and power**

The ladder was noisy: about 20-50 games per 24 h per submission (blog), sequential Gaussian rating updates, and Kaggle staff said future competitions would re-rate with Bradley-Terry. Luca: about 100 games per opponent are too few, and at least 500 are needed. Real but Conditional saw a frozen agent drift 38 rating points in 11 days, and its paired tests cannot detect effects under about 14 points. Makkkelyie: 100 BO3 matches give about +/-0.1 on match score, and engine shuffles cannot be seeded, so local runs cannot be paired. Real but Conditional used pre-registered hypotheses, 500 paired seeds, Wilson bounds and McNemar tests. Small search gains of a few points were essentially undetectable for most teams.

**Exploitability probe**

None. No best-response attack was run against any searching or search-free agent in the sources I read. The related observations are qualitative: Luca's argument that a deck prior could be exploited by off-meta lists, and Real but Conditional's note that 'head-to-head superiority is not field superiority'.

**Deck specificity**

Deck choice dominated search. With the same network piloting different decks, Makkkelyie's match score against one opponent ranged from 0.09 to 0.88, 'far more than any search I added'. Matchups were cyclic, and the meta shifted within 10 days. Specialization: Petit Canard's per-archetype fine-tuning took Slowking from 47.6% to 72.1% (+24.5 points), while per-opponent specialists added +3.5 points. Luca's single-deck Stage 4 lifted Dragapult's mean arena win rate from 76.2% to 85.7-86.8%. pkm agents are tied to one deck. Search code was deck-agnostic, but its opponent model needs a deck prior.

**Known failures**

(1) No gain over a strong policy at small budgets. Makkkelyie's cause: rollout noise at about 5 ms per forward swamps small value differences between top moves. Fix: none; he played the policy. (2) Opponent-model failure: filler placeholder worlds erased ISMCTS's +28-point edge (0.780 to 0.506). Fix: a coherent deck guess, either our own list (+11 points), a meta prior, or the nearest replay list. (3) Value negation across information sets made search like 'end turn'. Fix: evaluate only at our decisions (Petit Canard). (4) The ply horizon favored lines that do not advance game time. Fix: stop at the start of our next turn. (5) A single world overstates lucky draws. Fix: a fresh world per simulation. (6) The AlphaZero-style training loop was too noisy and slow (about 20% vs 850-Elo bots). (7) MCTS gains vanished as the policy improved (Unown, about 1B steps). (8) Engine and rules pitfalls: a simulator-specific Knock Out timing discrepancy confirmed by the hosts; agents stuck repeating rejected damage-counter placements (Luca capped games at 1,000 decisions); clocks injecting timeout losses (Real but Conditional); a match loss on any exception. (9) Unknown cards mapped to UNK embeddings left nets unable to pilot new meta decks (Makkkelyie). (10) pkm's expert-iteration results are unreported, so the brief's 'PPO + ISMCTS expert iteration' is real code without evidence of gain.

### Fair Play

**Rng and seed isolation**

The engine seeds its RNG from std::random_device at BattleStart and reseeds mt19937 again. The public ABI takes only the 120 card IDs, with no seed injection. std::shuffle also differs between libstdc++ and libc++ builds. So sampled worlds cannot reuse or recover the live game's shuffle, which makes the setup leak-safe by construction, but there are no reproducible games and no paired evaluation (pkm ENGINE.md; Makkkelyie). Chance inside search_step is re-randomized by the engine. Makkkelyie seeds torch per world only for rollout-sampling consistency.

### Relevance

**Relevance to our setup**

This is the closest real-TCG evidence for our question, and it is mostly cautionary. A strong PPO policy was hard to beat with small determinized search, and the top three skipped search entirely. Search still won when (a) the policy was weak, (b) the horizon was a full opponent turn ending at the start of our next turn, with value read only at our own decisions (Petit Canard, +6.4 points), and (c) the opponent's list was modeled coherently, since list knowledge was worth about 28 points in Real but Conditional. Rocks's counter and block decisions happen on the opponent's turn, so Petit Canard's horizon fits them exactly: commit counters, roll out the rest of the opponent's turn with our PPO policy on the opponent's seat view, and read our value head at the start of our turn. Our Rust seat copies (about 7 us) are much cheaper than cabt-plus-Python, but the net call (0.63 ms) is the budget. Plan on about 4-8 candidates x 16-32 worlds rather than deep trees. Use Makkkelyie's override guard (minimum visits plus a margin over the policy argmax) so search only overrides the PPO policy when the evidence is clear. Search only where the policy is uncertain or the stakes are high, such as counter decisions at 1-2 life. Redrawing from both known decklists is the favorable 'exact list' condition; against unknown human lists, use a meta prior conditioned on leader and seen cards, never filler. The one thing to copy: Petit Canard's horizon rule. Stop every simulation at the start of our next turn, score only from our own perspective there (never negate an opponent value), and spend budget on many fresh worlds rather than depth. Then measure against plain argmax with paired seeds, which our seeded engine allows and cabt did not.

### Not confirmed

- opponent_model_in_search
- opponent_observation_in_simulation
- compute_per_decision
- training_compute
- laptop_feasibility
- hidden_info_leak_safeguards

<a id="item-3"></a>
## 3. Ataraxos and the update-equivalence framework (mirror descent search)

*Belief-based search*

### Basic Info

**Name**

Ataraxos (Stratego, Barrage Stratego, Hanabi, Dou Dizhu) and its test-time search: update-equivalent magnetic mirror descent search (MMDS/MDS) from the Update-Equivalence Framework for Decision-Time Planning

**Year and authors**

Ataraxos: Samuel Sokota, Eugene Vinitsky, Hengyuan Hu, Zhiyuan Fan, J. Zico Kolter, Gabriele Farina (CMU, NYU, Stanford, MIT). arXiv 2511.07312, v1 10 Nov 2025 ('Superhuman AI for Stratego Using Self-Play Reinforcement Learning and Test-Time Search'), v2 4 Oct 2026 retitled 'Scalable Decision Making for Games of Imperfect Information'. MIT News (30 Sep 2026) says it appeared in Nature that day, so it is peer reviewed. Framework: Sokota, Farina, D. J. Wu, H. Hu, K. A. Wang, Kolter, N. Brown, 'The Update-Equivalence Framework for Decision-Time Planning', ICLR 2024 (peer reviewed; arXiv 2304.13138; work done at Meta AI).

**Game**

Classic Stratego (main target; superhuman vs the world #1), Barrage Stratego (superhuman), 2- to 5-player Hanabi (state of the art), and Dou Dizhu (state of the art vs PerfectDou and DouZero). The ICLR 2024 framework paper tested MDS in 5-card/8-hint and 7-card/4-hint 2-player Hanabi, and MMDS in 3x3 Abrupt Dark Hex and Phantom Tic-Tac-Toe.

**Hidden information**

Stratego: the types of all unrevealed opposing pieces (40 per side; positions are public, types are revealed only in battle; a piece that has moved must be a movable type), so the hidden state is huge with almost no public information. Hanabi: each player's own hand (seen by the others); the deck order is random. Dou Dizhu: the unseen cards held by the other two players (17 or 20 each at the start). No hidden decklists: piece sets and decks are fixed and known in all four games.

**Sources**

https://arxiv.org/abs/2511.07312 ; https://arxiv.org/html/2511.07312v2 and the v2 PDF (full text read, including Methods, Extended Data Table 1 and Supplementary S3.7, S5.7, S6.4, S7.4, S8, S9) ; https://arxiv.org/abs/2304.13138 (ICLR 2024 PDF v3 read: Algorithm 1, MDS/MMDS, Tables 1-3) ; https://github.com/AtaraxosAI/stratego (pyengine/core/search.py, pyengine/belief/masking.py read) ; https://github.com/AtaraxosAI/hanabi (pyhanabi/search.py, cpp/search/search.cc, cpp/search/game_sim.cc read) ; https://github.com/AtaraxosAI/doudizhu (kagami/search/update_equivalent.py, rollout_value_estimator.py, README read) ; https://news.mit.edu/2026/game-playing-ai-stratego-new-champ-0930 ; https://the-decoder.com/ai-beats-strategos-greatest-player-ending-one-of-the-last-human-strongholds-in-board-games/ (news summary only)

**Code engine availability**

Public under MIT: github.com/AtaraxosAI/stratego (CUDA C++ GPU simulator plus Python training, belief, search and eval scripts; pretrained/final_run contains model42400.pthw at about 59 MB plus setup arrangements; about 120 stars), github.com/AtaraxosAI/hanabi (MIT, built on hengyuan-hu's Hanabi stack), github.com/AtaraxosAI/doudizhu (MIT; a one-commit extract of 'nanogamekits' with MARVEL policy training, the Yomi belief model and the Kagami search with 'update-equiv' and 'local-subgame' routines). The Stratego README requires Linux and a CUDA 11.8 GPU. I did not check whether the Stratego belief weights or the Hanabi and Dou Dizhu weights are included.

### Search Method

**Search family**

Belief-based decision-time planning of the 'update-equivalence' kind, not subgame solving and not tree search. Sample hidden states from a learned belief net, estimate Q(a) for each legal action at the current decision with policy rollouts, then apply one tabular step of (magnetic) mirror descent, i.e. a KL-regularized policy-improvement step on the current decision only. Monte Carlo search is the special case with a greedy update (policy iteration). It is close to SPARTA/LBS-style single-step rollout search, but it always plays the regularized updated policy with no validation check. The framework claims it avoids public belief states, so cost does not grow with the amount of non-public information.

**Search unit and horizon**

One action at the current decision point; only the root policy is changed. Stratego: depth-limited rollouts of 40 plies (the first move is forced, the move network plays the next 39 for both players), scored by the move network's value head at the reached positions on the searcher's turn, or by the terminal reward if the game ends. The code requires an even depth and can apply a TD(lambda) mix of intermediate values. Barrage: depth 10. Hanabi and Dou Dizhu: rollouts to the end of the game, scored by the actual return. Dou Dizhu decomposes each combination play into a sequence of option choices, and search is applied at every prefix step.

**Hidden card sampling**

Learned belief network, trained after RL on self-play games of the final policy, so it approximates the posterior under the self-play policy rather than under a uniform or human prior. Stratego: a transformer encoder over the player's information state, plus a transformer decoder that autoregressively predicts opponent piece types in row-major order. It is trained by teacher forcing to maximize the log-likelihood of the true types, with dropout to generalize to human-like out-of-distribution positions. Sampling is hard-masked so that remaining piece-type counts match and moved pieces are movable types (pyengine/belief/masking.py). Worlds per decision: about 1,000 divided by the number of legal actions (code: n_sample = min(num_envs / |A|, max_num_samples)), each paired with every legal move. Barrage: at least 10 samples per legal action. Hanabi: an LBS-style autoregressive belief (2-layer MLP encoder, LSTM, autoregressive card head, about 7M params) samples 10,000/|A| hands (the code draws twice that many), then rejection-filters against remaining card counts and hint knowledge (hand.CanSetCards). Search is aborted, and the blueprint plays, if fewer than half the needed consistent samples survive. Dou Dizhu: a 4-layer, 3.3M-param autoregressive transformer predicts which player holds each unseen card in descending rank order; ceil(200/|A|) hands per option. Measured effect (Stratego, Extended Data Table 1): replacing the learned belief with the belief under a uniform-random policy cut search Elo from 2218 (CI 2177-2266) to 2148 (2108-2188). The no-search policy is 2095, so the uniform belief kept about +53 of the +123 Elo gain.

**Opponent decklist assumption**

Not applicable as a decklist question: the army composition (Stratego), the 50-card Hanabi deck and the 54-card Dou Dizhu deck are fixed and known. The closest analogue is the belief over hidden assignments: learned posterior under self-play (2218 Elo) vs posterior under a uniformly random opponent (2148 Elo) vs no search (2095 Elo) in Stratego.

**Strategy fusion and fixes**

Avoided by construction. The search optimizes only the root action distribution, and Q(a) is averaged over sampled worlds for the whole information state. All later decisions, the searcher's own included, are made by the fixed policy network acting on information-state inputs, so no future choice is tailored to a particular sampled world. The cost is that improvement is bounded to one policy-update step. The authors say a more sophisticated search could keep improving with more compute, and they point to knowledge-limited subgame solving; the Dou Dizhu repo already contains a 'local-subgame' routine. The ICLR paper notes that naive Monte Carlo search in common-payoff games breaks when the search policy's posterior drifts too far from the blueprint's. Mirror descent's KL step-size control is the fix: MDS improvement is a unimodal function of step size in 7-card Hanabi.

**Pimc property measurements**

None. Leaf correlation, bias and disambiguation (Long et al. 2010) were not measured for any of the four games.

**Opponent model in search**

The same self-play policy (the move network) plays both sides in rollouts, with no minimax. The paper argues the averaged values approximate self-play action values 'regardless of the policy of the opponent Ataraxos is facing', because the belief is the self-play posterior, the rollouts are self-play and the value head predicts self-play values. Robustness to real opponents comes from the KL regularization toward the move network and the magnet rather than from opponent modelling. The ICLR paper's MMDS variants (with subgame updates, belief fine-tuning, or opponent updates) were only studied on small games. In Hanabi all search players share the same simulated-player models.

**Opponent observation in simulation**

Each simulated player acts on its own information state in the sampled world. In the Stratego code each rollout step calls the model on env.current_infostate_tensor, the current player's information-state tensor computed by the simulator, so the opponent knows its own (sampled) pieces but not the searcher's unrevealed ones. The opponent is not omniscient. The belief net conditions only on the searcher's information state. The paper does not state this explicitly; it comes from reading search.py.

**Chance nodes**

Stratego and Barrage have no chance events after setup; setups come from the setup network with no search. Dou Dizhu has no chance after the deal. Hanabi: future draws are sampled inside each simulation. The simulator copies the reference state, puts the real hand cards back into the deck, deals the sampled hand, and reseeds the simulated game with a per-sample seed (game_sim.cc). No afterstates or bucketing are used.

**Depth and leaf evaluation**

Stratego (Elo, 95% CI, H100 seconds per move): no search 2095 (0.004 s); depth 40 with 1,000 rollouts 2218 (1.26 s, the evaluation setting); depth 10 with 1,000 rollouts 2189 (0.46 s); depth 40 with 200 rollouts 2189 (0.50 s); depth 10 with 200 rollouts 2169 (0.26 s). Elo rises with both depth and rollout count, but the CIs overlap; even the 0.26 s setting gains about +74 Elo. Leaves are scored by the move network's categorical win/draw/loss value head (trained with lambda-returns), or the terminal reward. Barrage uses depth 10. Hanabi and Dou Dizhu roll out to the terminal state and use the true return, with no value net at leaves.

**Action factoring for multiselect**

Stratego uses a flat piece-and-destination action space (the code indexes 1,800 move ids), and every legal move is a root candidate. Dou Dizhu, whose combination action space is huge, uses action-prefix decomposition (following Fan & Farina): the policy appends one valid option at a time to an action-description prefix, and the search runs separately at every intermediate decision point, evaluating each valid continuation given the current prefix. This is the direct analogue of choosing a subset of counter cards one at a time with a STOP option. Hanabi actions are flat.

**Sample sharing and variance reduction**

Common worlds across candidates. Stratego: 'at least one rollout for each combination of legal move and sampled opponent configuration'. In the code, rollout slots are assigned to actions deterministically and evenly (sample_deterministic on a uniform policy), and the belief samples are tiled so each action block sees the same sampled configurations; the rollout policy is still sampled stochastically. Hanabi: the same filtered hands and the same per-sample simulation seeds are used for every legal move (parallel_search_moves with shared samples and sim_seeds), which is true common random numbers. Dou Dizhu: the paper says ceil(200/|A|) hands per option, while the code draws max(rollout_counts) determinized histories once per decision from the infoset string. Diminishing returns: 1,000 vs 200 rollouts at depth 40 gave 2218 vs 2189 with overlapping CIs. The ICLR paper used 10,000 belief samples in Hanabi at about 2 s per decision, and 10 or 100 particles in Dark Hex and Phantom TTT.

**Search regularization to blueprint**

Central to the method. Stratego: pi_search = argmax_pi <q_hat, pi> - alpha*KL(pi, rho) - beta*KL(pi, pi_theta), which is proportional to [exp(q_hat) * rho^alpha * pi_theta^beta]^(1/(alpha+beta)). Here rho is a weighted-uniform magnet over legal moves, alpha = 0.002 (reverse KL to the magnet) and beta = 0.02 (reverse KL to the move network). The effective step on Q is about 1/0.022, roughly 45, for values in [-1, 1]. The move is sampled from pi_search. Ablations (Elo): beta = 0.02 gives 2218; beta = 0.05 gives 2160; beta = 0 (no KL to the policy) gives 1733, far below the 2095 no-search policy, because 'the search overfits to idiosyncrasies of the move network that fail to generalize to other opponents'; alpha = 0 gives 2174. Barrage: step size 10, magnet (step x temperature) 0.01. Hanabi: logits = log pi + 30*Q, then argmax. Dou Dizhu: logits = 5*Q + log pi, temperature 0; Fig. S8 sweeps step sizes 0.32 to 10 against PerfectDou, but the values are only in the figure. The paper says the test-time step can be more aggressive than training updates because it is tabular and uses better advantage estimates. Unlike SPARTA and RL Search there is no deviation threshold or validation check; the ICLR paper notes those checks usually fail, so SPARTA and RLSearch deviate on only a handful of turns.

### Net Integration

**Policy prior use**

The policy net is used three ways: (1) as the rollout policy for both players after the forced first move; (2) as the KL anchor of the mirror-descent step, so the final policy is the blueprint reweighted by exp(step*Q); (3) through the root logits pi_theta(x). Root candidates are not pruned: all legal actions are evaluated with evenly split rollouts. Rollout temperature is 0 (greedy) in Hanabi and Dou Dizhu. Stratego rollouts sample from the network.

**Value net use**

Stratego and Barrage: the move network's outcome head (categorical win/draw/loss in the code), trained on self-play with lambda-returns, scores positions reached by self-play rollouts from belief-sampled states. The authors argue these states stay near the self-play distribution, so the values are approximately the self-play action values. No separate calibration study on search-reached states was reported. Hanabi and Dou Dizhu use terminal returns from full rollouts and no learned leaf value. No perfect-information critic is used.

**Search for training targets**

Play-time only. RL uses dynamically damped self-play (reverse KL to a magnet, reverse KL to the data-collection policy, PPO-style ratio clipping, annealed learning rate and regularization) with no search in the loop. The belief net is trained afterwards on the frozen final policy's self-play. The update-equivalence view is that the search is 'an additional damped self-play reinforcement learning update' applied only at the current decision, so it inherits the training algorithm's improvement properties without an expert-iteration loop. No search-as-target (expert iteration or reanalyse) variant was measured. In Barrage, the policy network alone was already superhuman (it beat world #4, #3 and #1), and search added more on top.

**Cheap search tricks**

The whole search is one batched GPU job. Rollouts are parallel environments in a custom CUDA Stratego simulator that can reset boards to arbitrary non-initial states, including the history needed for the two-square and continuous-chasing rules. Net calls run under bfloat16 autocast. There is no tree: one batched forward pass per ply over all rollouts, so 40 sequential batched calls cover 1,000 rollouts. Rollouts are allocated evenly across legal actions, and belief samples are shared. Shallow, small budgets keep most of the gain: depth 10 with 200 rollouts is +74 Elo at 0.26 s vs +123 at 1.26 s. Hanabi parallelizes moves with C++ async threads. The ICLR paper's MDS used 10,000 samples at about 2 s per decision vs 180-450 s for multi-agent SPARTA and RLSearch.

**Training throughput vs search tradeoff**

Not tested, because search is never used during training. The paper credits cheap, stable self-play RL plus play-time search for its economy: about 160M games and 50B training examples, vs DeepNash's 5.5B games and 5-10T examples, at under $8,000 vs an estimated $3-4.5M.

### Cost and Scale

**Compute per decision**

Stratego evaluation setting: about 1,000 belief samples spread across legal actions, 1,000 rollouts x 40 plies, about 1.26 s per move on one H100 (faster than humans under 15+3 time controls). Cheaper settings run 0.26-0.50 s, and the policy alone takes about 0.004 s. The simulator runs 'millions of state updates per second'. Barrage: 1,024 rollouts x 10 plies. Hanabi: 10,000 full-game simulations per search step. The ICLR MDS took about 2 s per decision vs 1-3 s for single-agent SPARTA, 35 s for RLSearch, and 180-450 s for multi-agent variants. Dou Dizhu: 200 full-game rollouts per (sub)decision; time per move was not reported.

**Training compute**

Stratego: RL on 16 H100s for 1 week (163M finished games, 208B environment steps, 8.56M move-network gradient steps), plus the belief net on 4 H100s for 4 days, under $8,000 at 2025 prices. Barrage: policy on 4 H100s for 12 days, belief on 1 H100 for 2 days. Hanabi: each policy on 1 L40 for 2 days, each belief on 1 L40 for 1 day. Dou Dizhu: policy on 4 H100s for 2 days, belief on 4 H100s for 8 hours.

### Selective Search

**Which decisions and trigger**

Every decision is searched; there is no selective trigger. Stratego searches every move but never the setup, which is sampled directly from the setup network. Dou Dizhu searches at every intermediate prefix decision. In Hanabi only the designated search players search, at each of their own turns. The only fallback: Hanabi aborts search and plays the blueprint when the belief samples left after consistency filtering are fewer than half the needed number. The paper does not study gating by policy uncertainty, top-k margin or game state.

### Results

**Strength gain from search**

Stratego (Extended Data Table 1, Elo with 95% CI): move network without search 2095 (2091-2100) vs evaluation search 2218 (2177-2266), +123 Elo. Barrage vs Pim Niemeijer: policy network 26-21-3 (effective win rate 0.55) vs search policy 31-14-5 (0.67) in a later 50-game series. Pim had already studied the shared setup policy, which the authors say handicapped the search agent. Hanabi (10,000 games per cell; score / perfect-game rate, no search -> all players search): 2p 24.454/69.58% -> 24.654/77.53%; 3p 24.612/77.61% -> 24.863/89.90%; 4p 24.466/68.52% -> 24.852/88.40%; 5p 23.485/26.81% -> 24.410/58.05%. Each extra search player helps, e.g. 5p perfect-game rate 26.8, 39.2, 47.4, 53.9, 56.8, 58.0%. Dou Dizhu (10,000 duplicated deals, role-averaged score): Ataraxos vs its own policy network +0.107 +/- 0.012. Against PerfectDou, search raised the score from 0.152 to 0.199; against DouZero from 0.286 to 0.350. By role, as peasants against a policy-network landlord the score rose from 0.707 to 0.827; as landlord against policy-network peasants, the peasants' score fell from 0.707 to 0.612. ICLR 2024 MDS: 5-card Hanabi 24.24 (PPO blueprint) -> 24.62; 7-card/4-hint 23.66 -> 24.28. MMDS on a uniform-random blueprint cut approximate exploitability from 74 to 50 (3x3 Abrupt Dark Hex) and from 78 to 50 (Phantom TTT) on a 0-100 scale.

**Results vs humans or baselines**

Stratego: beat Pim Niemeijer (4-time world champion, over 600 weeks ranked #1) 15-1-4 over 20 games (85% effective win rate; one-sided binomial p < 2.6e-4 if the games were i.i.d.). Pim was told Ataraxos would not adapt and had three weeks to look for exploits. At the 2025 World Championship demo the paper reports 38-2-0 over 40 games; MIT News says 39-2, so sources conflict. Against the Stratego Evaluator bots it won 99, 98, 97, 99 and 98 of 100 games vs Asmodeus, Celsius, Celsius1.1, Vixen and Peternlewis. There was no head-to-head with DeepNash, because DeepMind said the code no longer runs. Barrage: the policy network alone beat world #4 Hangg 29-17-4, #3 Crot 36-12-2 and #1 Pim 26-21-3; the search policy then beat Pim 31-14-5. Hanabi: new state of the art for 2-5 players, with perfect-game rates of 77.5/89.9/88.4/58.0% vs earlier state-of-the-art figures of 75.93/74.5/64.2/32.9%. Dou Dizhu: +0.199 vs PerfectDou and +0.350 vs DouZero. ICLR MDS in 5-card Hanabi: 24.62 at 2 s, matching multi-agent SPARTA (24.61 at 450 s) and RLSearch (24.62 at 180 s), which used exact beliefs.

**Exploitability probe**

None for Ataraxos itself: no best-response or RL-exploiter was trained against the Stratego, Barrage or Dou Dizhu search agents. The closest probe is Pim's 20-game attempt to find exploits against a non-adapting agent, which failed (15-1-4). The ICLR 2024 paper did run approximate best responses (OpenSpiel DQN, 10M steps, 5 seeds): MMDS on a uniform-random blueprint cut exploitability from 74 to 50 (Dark Hex) and 78 to 50 (Phantom TTT). MMD(10M) training alone reached 20 and 15. Phantom TTT was evaluated with only 10 particles.

**Deck specificity**

Not applicable; there are no deck choices. The Stratego networks are tied to the standard 40-piece army, and the setup network supplies varied setups (Flag bombed-in about two-thirds of the time). Barrage required a separate training run.

**Known failures**

(1) Over-trusting the search, i.e. no KL to the policy: Stratego Elo fell to 1733, 362 below the 2095 no-search policy, because the search overfits to idiosyncrasies of the move network. Fix: the reverse-KL anchor (beta = 0.02); a stronger anchor (0.05) also lost Elo (2160), so the step size must be tuned. (2) Step size: MDS improvement is unimodal in step size; too large drives the search posterior away from the blueprint and can make things worse (ICLR Fig. 2; Dou Dizhu Fig. S8). (3) Bounded improvement: only one update step, so more compute cannot keep improving play; suggested fix is knowledge-limited subgame solving. (4) Belief quality: a uniform belief loses about 70 Elo against the learned belief, and the belief can be out of distribution against humans (mitigated with dropout). Hanabi aborts search when belief samples fail consistency filters. (5) Human adaptation: in Barrage, Pim learned the shared setup policy between series; Ataraxos does not adapt. (6) No study of strategy fusion or leaks, and no exploitability probe for the large games. Evaluation Elo against a fixed reference opponent is 'useful but flawed', because randomized strategies compress margins.

### Fair Play

**Hidden info leak safeguards**

From the code, not documented in the paper. Stratego: SearchBot receives the real env_state and overwrites the opponent's hidden piece types with belief samples (pystratego.util.assign_opponent_hidden_pieces). The belief net sees only the searcher's information-state tensor, piece counts, positions and has-moved flags. Simulated players act on their own information-state tensors. Caution: if no belief model is passed, the code prints a warning and searches the ground-truth state, an easy leak path; eval_perfect_search_vs_bp.py is an explicit oracle-search comparison. Hanabi: the searcher's observation comes from hanalearn.search_observe(state, player_idx). Sampled hands are filtered against hint knowledge via HanabiHand::CanSetCards, and the true hand is put back into the deck before dealing the sampled one. Dou Dizhu: the search API is driven by the active player's infoset string (compute_policy_action_prob requires an active-player infoset_str; the belief samples determinized histories from it), the cleanest design. No explicit leak tests were reported.

### Relevance

**Relevance to our setup**

This is the closest published recipe to what Rocks needs: play-time-only search that sits on top of an existing self-play policy/value net, samples hidden cards, rolls out with the same policy, and makes one regularized improvement step at the current decision. No change to PPO training. Mapping: at a counter or block decision, take the K Rust seat copies (unknown cards redrawn from both decklists minus seen cards, which is roughly Ataraxos' 'uniform belief' ablation). For each candidate option, force it in every copy and use the same copies and seeds for all candidates, as in Hanabi. Roll forward with the PPO policy for both seats, each acting on its own seat view (as Ataraxos' simulator does), to the end of the opponent's attack turn or to game end. Score with the PPO critic from Rocks' seat view, then average to get Q_hat(a). For multi-card counters, follow the Dou Dizhu action-prefix trick: search each 'add this counter card' vs 'STOP' step separately, conditioned on the cards already committed. Expected value: uniform-belief search kept about 43% of the Stratego gain (+53 of +123 Elo), and a cheap learned hand belief trained later on self-play logs adds the rest. Budgets of 200 rollouts gave a clear +0.107 in Dou Dizhu, and shallow searches kept most of the gain in Stratego. Laptop cost: about 4,000 policy calls per searched decision unbatched (about 2.5 s), or about 20 batched calls if the Rust side steps all rollouts in lockstep. Biggest warnings: never argmax Q_hat alone, because removing the KL anchor made search far worse than no search; and do not build copies by overwriting the real state with a ground-truth fallback, as Ataraxos' Stratego code does. Build them only from the seat view, as the Dou Dizhu infoset-string API does. THE ONE THING TO COPY: the KL-regularized one-step update. Play from logits = (log pi_PPO(a) + eta*Q_hat(a) + tau*eta*log rho(a)) / (1 + tau*eta). Here Q_hat comes from common-world, seat-view PPO rollouts, eta is a tuned step size (effectively about 45 in Stratego, 30 in Hanabi, 5 in Dou Dizhu for returns in [-1, 1]), rho is uniform over legal options and tau is small (about 0.1). Sweep eta on a few thousand seeded duplicate games and keep the setting where search beats the plain policy.

### Not confirmed

- laptop_feasibility
- evaluation_protocol_and_power
- rng_and_seed_isolation

<a id="item-4"></a>
## 4. AlphaZe** and MAPLE

*Net-guided search with hidden information*

### Basic Info

**Name**

AlphaZe** (AlphaZero with policy-combining PIMC, PC-PIMC, plus TrueSight Learning) and MAPLE (Multi-State Aggregated PoLicy Evaluation: one AlphaZero search tree whose leaf evaluations are averaged over k sampled worlds)

**Year and authors**

AlphaZe**: Jannis Bluml, Johannes Czech, Kristian Kersting (TU Darmstadt / hessian.AI), 'AlphaZe**: AlphaZero-like baselines for imperfect information games are surprisingly strong', Frontiers in Artificial Intelligence vol. 6, 12 May 2023, DOI 10.3389/frai.2023.1014561. Peer-reviewed journal (Methods article). MAPLE: Qian-Rong Li, Hung Guei, I-Chen Wu, Ti-Rong Wu (National Yang Ming Chiao Tung University and Academia Sinica, Taiwan), arXiv 2605.24139, 22 May 2026, accepted at IEEE Conference on Games (CoG) 2026. Peer-reviewed conference paper, 8 pages.

**Game**

AlphaZe**: Barrage Stratego (main; 8 pieces per side; starting positions sampled from Gravon human setups rather than learned), some classic Stratego runs, Abrupt DarkHex on 3x3, 5x5, 8x8 and 11x11, and a chess sanity check (identical to CrazyAra there). MAPLE: 9x9 Phantom Go (komi 1) and 11x11 Dark Hex.

**Hidden information**

Barrage/Stratego: the types of the opponent's unrevealed pieces (positions public, types revealed in battle). DarkHex/Phantom Go: the positions of the opponent's stones, learned only through 'illegal move' referee feedback and revealed captures. Information sets can be very large (MAPLE notes Dark Hex 11x11 sets are much larger than Phantom Go's). No cards, no deck order, no decklist uncertainty, and no chance events.

**Sources**

https://frontiersin.org/articles/10.3389/frai.2023.1014561/full (HTML) and the Frontiers PDF (full text read, including Algorithms 1-3 and Tables 4-6) ; https://arxiv.org/abs/2605.24139 and https://arxiv.org/pdf/2605.24139 (MAPLE full text read, including Tables I-II and Figs. 2-4) ; https://github.com/BluemlJ/AlphaZe ; https://github.com/BluemlJ/open_spiel_stratego_hex ; https://github.com/QueensGambit/CrazyAra ; https://github.com/rlglab/minizero (MAPLE's base framework; checked the rlglab org for a MAPLE repo)

### Search Method

**Search family**

AlphaZe**: PIMC/determinization with an AlphaZero network-guided PUCT MCTS run separately in each sampled world ('policy-combining PIMC'). The per-world MCTS policies are averaged, not the per-world values, to avoid biasing toward favorable worlds. MAPLE: a hybrid between PIMC and IS-MCTS. A single search tree whose nodes are action sequences (information-set nodes, as in IS-MCTS) is shared by a fixed set of k sampled worlds. At each leaf, every world that can legally reach it is evaluated by the network, and the priors and values are averaged. Both are AlphaZero-style MCTS; MAPLE uses Gumbel AlphaZero root selection.

**Search unit and horizon**

Both search a full multi-ply MCTS tree from the current decision through both players' replies, as deep as the simulation budget grows it. There is no fixed per-turn horizon (these are one-action-per-turn board games), and leaves are scored by the value head. AlphaZe**: 800 nodes per world tree by default (not split across worlds), 25,000 in the strongest test. MAPLE: N = 16 simulations per move in self-play and 100 at evaluation. Each simulation evaluates all k valid worlds at the leaf, so a move costs k x N network calls.

**Hidden card sampling**

AlphaZe**: hand-built probability planes. Each hidden piece's type probability starts as a discrete uniform over the remaining types and is updated from revealed information (e.g. once the last Scout is captured, P(Scout) = 0 for all other pieces). Worlds are drawn from these planes, with no opponent-behavior weighting. DarkHex uses a uniform distribution over hidden cells. Worlds per decision: 3 in Barrage (tested 1-10); in Stratego, 3 beat 6 or 12, and only 20 turned it around. DarkHex used 12 in main runs, with 6, 12 and 20 tested. Worlds are resampled every move. MAPLE: k = 5 worlds per decision. MAPLE-r samples k distinct worlds uniformly from the information set. Full MAPLE draws m = 50 candidates and keeps the 5 whose Siamese-network embedding is closest to an 'anchor' embedding of the last 8 turns of the searcher's observations. The Siamese net is trained jointly with the AlphaZero net by triplet loss: anchor = observation history, positive = the true state, negative = a random consistent state. Measured: Dark Hex MAPLE-r reached 1,076 Elo vs MAPLE 1,266 (AlphaZe** 1,130), so learned world selection mattered with large information sets. In Phantom Go, random sampling already gave most of the gain (MAPLE-r 1,209 vs MAPLE 1,354). Candidate pool size: m_T from 10 to 30 helps clearly, m_T 30-100 is similar in Phantom Go, and m_T = 50 is best in Dark Hex. Changing m at evaluation barely matters.

**Opponent decklist assumption**: Not applicable. The army composition is fixed and known in Stratego, and Go and Hex have no decks.

**Strategy fusion and fixes**

AlphaZe** has strategy fusion and says so. Each world gets its own perfect-information tree, so the planner assumes it will know the hidden pieces later. Evidence: in Stratego, 6 or 12 worlds played worse than 3, and only 20 recovered. The authors attribute this to fusion: with more, more-different worlds the averaged policy tries to fit all of them. They state that even infinitely many samples would not remove it. Mitigations: average policies rather than values; TrueSight Learning (train early on the true state) to bootstrap; nothing that removes fusion. They also name 'strategy hopping', where independent resampling each move makes the agent switch plans between moves. MAPLE's fix is to share one tree across all k worlds, so the searcher's nodes are keyed by action sequence rather than by world and its future choices cannot depend on the unseen world. The measured gain over the PIMC baseline at matched network-call budget is +291 Elo in Phantom Go and +136 Elo in Dark Hex. The authors attribute it to mitigating fusion, but they do not measure fusion directly and list 'how much MAPLE can mitigate strategy fusion' as future work.

**Pimc property measurements**

None. Neither paper measures leaf correlation, bias or disambiguation. AlphaZe** cites Long et al. (2010) and Frank & Basin (1998) for strategy fusion, non-locality and exploitability without measuring them.

**Opponent model in search**

In both, the same self-play network plays both sides inside a PUCT tree, a minimax-like alternating search with policy priors. There is no separate opponent model, human model or blueprint. AlphaZe** uses no Dirichlet noise or root temperature. In MAPLE the opponent's tree nodes are also shared across worlds and selected with world-averaged priors and values.

**Chance nodes**

None; Phantom Go, Dark Hex and Barrage Stratego are deterministic apart from hidden information. Neither method handles draws or shuffles. AlphaZe** gets training diversity from random Gravon starting setups instead of Dirichlet noise.

**Depth and leaf evaluation**

Value head at leaves, no rollouts, in both. AlphaZe**: going from 800 to 25,000 nodes per world raised the average win rate against bots from 36% to 59.6% (over 70% excluding P2SRO). Under a fixed time budget on 5x5 DarkHex, 20 shallow world-trees lost to 12 deeper ones at 1,600 ms per move: 'the depth of the trees is as relevant as the number of trees'. Without a time limit, more worlds helped in DarkHex. MAPLE: shallow, cheap trees (16 simulations in training with Gumbel sampling of 16 actions in Phantom Go and 8 in Dark Hex; 100 at evaluation). No depth ablation.

**Action factoring for multiselect**

Not addressed; actions are single placements or moves. AlphaZe** uses a fixed 3,600-way policy head (4 directions x 9 lengths x 100 squares) masked to legal moves. MAPLE handles actions that are legal in some worlds but not others: an action's aggregated prior averages only over the worlds where it is legal (W_j); worlds where the selected path becomes illegal are dropped for that simulation; children illegal in every world are not expanded.

**Sample sharing and variance reduction**

AlphaZe**: candidate actions in one world tree share that world, but each world gets an independent tree and budget, and worlds are redrawn every move. MAPLE: all candidate actions and all simulations in the decision share the same k worlds, giving common worlds for the whole search, with no fresh world per simulation as in IS-MCTS. Where more worlds stop helping. MAPLE (win rate vs a fixed pool; k_T = training worlds, k_E = evaluation worlds): Phantom Go with k_T = 5 gives 72.2%, 83.7% and 85.6% for k_E = 1, 5, 10; Dark Hex with k_T = 5 gives 81.9%, 82.2% and 86.1%. So most of the gain comes by k = 5. Training with k_T = 10 was worse than k_T = 5 in both games, and even worse than k_T = 1 in Dark Hex for k_E of 5 or 10. AlphaZe**: 3 worlds best in Stratego (6 and 12 worse); in DarkHex more worlds help only when depth is not sacrificed.

**Search regularization to blueprint**

No explicit KL, magnet or deviation threshold in either. The only anchoring is the standard PUCT prior. MAPLE's Gumbel AlphaZero root, with sequential halving over prior-sampled actions and a completed-Q policy target, guarantees policy improvement even with few simulations, an implicit prior-based regularization. AlphaZe** gates network updates during training (the new net replaces the old only if it evaluates better), but this is not search regularization.

### Net Integration

**Policy prior use**

PUCT prior in both. AlphaZe**: per-world network priors guide each world tree, and the root policies are averaged into the move distribution; the move is the argmax during self-play. MAPLE: the expansion prior is the average of per-world policy outputs over the worlds where each child is legal. Gumbel top-k sampling at the root (16 or 8 actions) prunes candidates. Neither uses policy rollouts.

**Search for training targets**

Both use search at training time (expert iteration, AlphaZero style). AlphaZe**: every self-play move runs PC-PIMC. The combined policy pi_t is the policy target and the outcome the value target. Training starts with TrueSight Learning epochs, where MCTS runs on the true state as deliberate training-only cheating: Barrage 25 TSL + 15 PC-PIMC epochs, DarkHex 11x11 6 + 4. TSL agents trail during the TSL phase but end slightly stronger: TSL+PC-PIMC beat PIMC 55/100 in Barrage, and gave slightly higher DarkHex round-robin Elo. MAPLE: every self-play move runs MAPLE search (k = 5, N = 16 Gumbel), and the root search policy and outcome are stored as targets. The Siamese sampler is trained jointly from the same replay buffer. Measured effect of training-time worlds: at k_E = 5, k_T = 1 / 5 / 10 gave 67.5 / 83.7 / 81.8% in Phantom Go and 76.6 / 82.2 / 67.9% in Dark Hex. Neither paper compares against play-time-only search on a search-free policy.

**Cheap search tricks**

MAPLE: Gumbel AlphaZero, so 16 simulations per move suffice for policy improvement in training. A fixed k x N network-call budget (5 x 16 = 80 per move, plus 50 Siamese evaluations), unlike IS-MCTS, whose cost depends on N x depth because priors must be re-evaluated per world along the whole path. A small network (3 residual blocks, 256 filters). The k world evaluations at a leaf are naturally batchable. AlphaZe**: the CrazyAra C++ MCTS engine with a mobile RISEv2 network. Budgets are not split across worlds by default, and the authors note splitting would cut time but weaken play.

**Training throughput vs search tradeoff**

Not measured in either paper. MAPLE compares methods at roughly equal network-evaluation budgets (k x N = 80 for both AlphaZe** and MAPLE, plus 50 cheap Siamese calls), but not against spending that compute on more search-free games. AlphaZe** notes training cost grows linearly with worlds per move: on 8x8 DarkHex a game takes about 3.6 s per sample, about 10.8 s with 3 samples.

### Cost and Scale

**Training compute**

AlphaZe**: 3 NVIDIA V100s. Barrage Stratego: 40 epochs, over 32M training samples, about 16 days (about 10 h per epoch), 409,600-819,200 samples per iteration, single run. DarkHex 11x11: 10 epochs, about 4M samples, about 26 h, 3 seeds. MAPLE: 200 iterations x 1,000 self-play games (200K games), 40K SGD steps at batch 1,024, replay buffer of 20K games. Hardware and wall-clock not reported.

### Selective Search

**Which decisions and trigger**

Every decision is searched, in both training self-play and evaluation. There is no selective trigger, uncertainty gating or meta-policy in either paper.

### Results

**Strength gain from search**

Neither paper reports the network without search against the network with search. Closest numbers: AlphaZe** at 800 vs 25,000 nodes per world averaged 36% vs 59.6% wins against five Barrage bots (Asmodeus 58->74%, Celsius 38->72%, Celsius 1.1 34->68%, Vixen 46->68%, P2SRO 4->16%). PC-PIMC and PIMC are roughly equal at small world counts on 8x8 DarkHex and differ clearly only at 20 worlds. MAPLE vs PIMC-AlphaZero (AlphaZe** reimplemented in MiniZero, same budget), final Elo against the same 6-checkpoint pool: Phantom Go 1,063 (AlphaZe**, 58.96%) vs 1,209 (MAPLE-r, 76.90%) vs 1,354 (MAPLE, 88.45%), i.e. +291 Elo; Dark Hex 1,130 (67.87%) vs 1,076 (60.80%) vs 1,266 (82.20%), i.e. +136 Elo, with random-sampling MAPLE-r 54 Elo worse than PIMC. More evaluation worlds for the same MAPLE net: Phantom Go k_E = 1 -> 5 raised the pool win rate from 72.2% to 83.7%.

**Results vs humans or baselines**

AlphaZe** (Barrage, 25,000 nodes): 74% vs Asmodeus, 72% vs Celsius, 68% vs Celsius 1.1 and 68% vs Vixen (2012 heuristic competition bots). It beat P2SRO's record vs Celsius and Vixen (P2SRO scored 70% and 65%) but lost head-to-head to P2SRO (16% wins at 25,000 nodes, 4% at 800). No comparison with DeepNash (closed); no human games. On untrained rule variants (open pieces, blocked fields, revealed Flag or Marshal) it improved its win rate in 9 of 12 cases. MAPLE: no humans and no external programs; only self-trained AlphaZe**, MAPLE-r and MAPLE checkpoints.

**Exploitability probe**

None in either paper. AlphaZe** explicitly lists exploitability (from Long et al. 2010) and the lack of Nash convergence as open problems.

**Deck specificity**

Not applicable; there are no decks. AlphaZe** tested robustness to rule changes without retraining (9 of 12 bot matchups improved). MAPLE trains one net per game.

**Known failures**

AlphaZe**: (1) Strategy fusion: more worlds (6, 12) hurt in Stratego compared with 3, and averaging cannot fix it even in the limit. (2) Strategy hopping: resampling each move makes plans inconsistent across moves; the suggested fix is reusing trees and samples. (3) Non-locality and opponent omniscience inside each determinization, unaddressed. (4) No Nash-convergence guarantee and no exploitability test. (5) Clearly weaker than P2SRO (4-16% head-to-head) and presumably DeepNash. (6) TSL agents are weaker during the TSL phase and need a switch to sampling. (7) Under a time limit, many shallow trees lose to fewer deeper ones. MAPLE: (1) Random world sampling was worse than PIMC in Dark Hex (-54 Elo), so the shared tree needs good worlds when information sets are large; fixed with the Siamese filter. (2) More training worlds (k_T = 10) hurt, badly in Dark Hex. (3) Worlds that cannot follow a path are dropped, so deep nodes may rest on fewer worlds (my inference; not measured). (4) No code, no external baselines, no humans, one run per method, and a reported-number inconsistency in Phantom Go.

### Fair Play

**Hidden info leak safeguards**

Neither paper describes explicit leak tests. AlphaZe**' TrueSight Learning deliberately uses the true state during early training only. The authors stress that evaluation always uses sampled worlds and that TSL 'can be considered a form of cheating and is only used to learn'. Sampling probability planes come from public information (revealed and captured pieces). MAPLE: the Siamese sampler uses the true state only as the positive example in its training loss. At play time, candidates are drawn from the information set and ranked against the searcher's own 8-turn observation history. Neither discusses how the search state is built from the true game state.

**Rng and seed isolation**

Not described in either paper. These games have no chance events, so the only randomness is world sampling, Gumbel noise and starting setups.

### Relevance

**Relevance to our setup**

Both are AlphaZero-style systems where search is also the training-target generator. That is a bigger change than Rocks needs, since a PPO policy/value net already exists, but three lessons transfer to counter and block decisions with Rust seat copies. (1) From AlphaZe**: naive PIMC with a strong net is a 'surprisingly strong' baseline, and a few worlds (3-5) are enough. More worlds can hurt because each world gets its own perfect-information plan, which is strategy fusion. If Rocks ran a separate mini-search inside each redrawn world and combined the results, it would be exactly this setup, and should average per-world action distributions rather than raw per-world values to avoid overweighting lucky redraws. (2) From MAPLE: the fix that cost no extra network calls was one decision tree keyed by observable action sequence, shared by a fixed set of k = 5 worlds, with each candidate evaluated on the same worlds and the results averaged. That gave +291 and +136 Elo over PIMC at the same 80-call budget. For a counter decision ('commit counters c1..cj, then the opponent resolves its remaining attacks'), all candidates should be scored on the same 5-10 seat-view copies, not re-optimized per copy. (3) World selection matters when the information set is large: draw m = 50 redraws from 'both decklists minus seen cards' and keep the k most plausible, e.g. by the likelihood of the opponent's observed actions under the PPO policy, or by a small learned scorer trained on self-play logs where the true hand is known, as with MAPLE's Siamese net. This is cheap and helped most where uniform sampling was weakest (Dark Hex: MAPLE-r 1,076 vs MAPLE 1,266). Mismatches: MAPLE's network sees full sampled boards, while Rocks' net sees only its seat view. The root seat view is identical in every redrawn copy, so world-averaging only matters after simulated steps where the hidden cards change what is observable (opponent counters, blockers, triggers, life cards). MAPLE also models the opponent as averaged over worlds instead of acting on its own seat view, and it has no chance nodes, while OPTCG has draws and life cards. Seat-view rollouts per copy, as in Ataraxos, fit Rocks' engine better than MAPLE's shared opponent nodes. Cost on one laptop: 80 calls per searched decision is about 50 ms unbatched, so this is affordable at play time and even for counter-only search during training. THE ONE THING TO COPY: evaluate every candidate counter or block option on one fixed, shared set of about 5 redrawn worlds, chosen as the most plausible of about 50 candidates, and combine evidence across worlds for a single decision instead of searching each world separately.

### Not confirmed

- code_engine_availability
- opponent_observation_in_simulation
- value_net_use
- compute_per_decision
- laptop_feasibility
- evaluation_protocol_and_power

<a id="item-5"></a>
## 5. Information Set MCTS and re-determinizing ISMCTS

*Information Set MCTS*

### Basic Info

**Name**

Information Set MCTS (SO-ISMCTS, SO-ISMCTS+POM, MO-ISMCTS; Cowling, Powley, Whitehouse 2012) and its inference/bluffing extension (particle-filter inference and self-determinization, MT-ISMCTS; Whitehouse 2014 thesis, Cowling, Whitehouse, Powley CIG 2015), plus Re-determinizing IS-MCTS (RIS-MCTS; Goodman 2019)

**Year and authors**

ISMCTS: Peter I. Cowling, Edward J. Powley, Daniel Whitehouse (University of York), IEEE Transactions on Computational Intelligence and AI in Games 4(2):120-143, June 2012, peer reviewed. Inference and bluffing: Daniel Whitehouse PhD thesis 'Monte Carlo Tree Search for games with Hidden Information and Uncertainty' (York, 2014, chapter 7) and Cowling, Whitehouse, Powley, 'Emergent bluffing and inference with Monte Carlo Tree Search', IEEE CIG 2015 pp. 114-121, peer reviewed. RIS-MCTS: James Goodman, 'Re-determinizing Information Set Monte Carlo Tree Search in Hanabi', arXiv 1902.06075 (v1 Feb 2019, v2 May 2019), a single-author technical report on the winning CIG 2018 Hanabi Mirror-track entry; it complements a shorter paper accepted at IEEE CoG 2019.

**Game**

Cowling 2012: Lord of the Rings: The Confrontation (LOTR:C, 2-player board game with hidden piece identities and simultaneous card play in combat), the Phantom (4,4,4) game (k-in-a-row where opponent moves are invisible), and Dou Di Zhu (3-player Chinese climbing card game). Thesis and CIG 2015: The Resistance, Saboteur, Scotland Yard, Mini Dou Di Zhu, and Spades (the commercial AI Factory mobile app, where ISMCTS was deployed). Goodman 2019: Hanabi, cooperative, 2-5 players, CIG 2018 competition with a Mirror track (all seats the same agent) and a Mixed track (unknown partner agents), 40 ms per move.

**Hidden information**

Dou Di Zhu: the other two players' hands (the root player sees its own 17 or 20 cards). LOTR:C: identities of the opponent's pieces until revealed in combat, plus the card each player picks simultaneously in combat (perfect recall of revealed identities is encoded in the state). Phantom (4,4,4): every opponent stone and move. Hanabi: unusual inverse structure: each player cannot see its own 4-5 card hand but sees everyone else's, and the deck order is hidden from all; this is what makes the ISMCTS leak severe. The Resistance/Saboteur: hidden roles (spy or saboteur sets), Saboteur also hands, deck order and gold location.

**Sources**

- https://eprints.whiterose.ac.uk/75048/1/CowlingPowleyWhitehouse2012.pdf (Cowling, Powley, Whitehouse 2012 ISMCTS, full text read)
- https://arxiv.org/abs/1902.06075 and https://arxiv.org/pdf/1902.06075 (Goodman 2019 RIS-MCTS, full text read)
- https://etheses.whiterose.ac.uk/id/eprint/8117/1/Feb%2016%20-%20FINAL.pdf (Whitehouse 2014 PhD thesis; chapters 5 and 7 on PIMC vs ISMCTS, Spades, inference and self-determinization read)
- https://api.crossref.org/works/10.1109%2FCIG.2015.7317927 (Cowling, Whitehouse, Powley 2015 bibliographic record; content taken from thesis chapter 7)
- https://github.com/hopshackle/fireworks (Goodman's CIG 2018 Hanabi entries, Java; repository metadata checked)
- https://github.com/google-deepmind/open_spiel/blob/master/open_spiel/algorithms/is_mcts.h (OpenSpiel IS-MCTS implementation header read)
- https://github.com/GAIGResearch/TabletopGames (TAG framework MCTSParams/MCTSEnums: Information_Set mode, OneTree/MultiTree/SelfOnly opponent tree policies)

### Search Method

**Search family**

ISMCTS: one tree whose nodes are information sets; every iteration samples a fresh determinization (one concrete world) consistent with the root player's information set and descends only the actions legal in that world. Variants: SO-ISMCTS (single tree from the root player's view, opponent moves treated as fully observable), SO-ISMCTS+POM (edges are moves as the root player observes them, so opponent actions the root cannot tell apart share one edge), MO-ISMCTS (one tree per player, descended simultaneously, each player's choice made from its own tree). Baselines in the same paper: determinized UCT (PIMC ensemble of separate trees) and cheating UCT (sees the true state). Extensions: MT-ISMCTS / self-determinization (also searches worlds only the opponent considers possible, for bluffing). RIS-MCTS (Goodman): single-tree MO-ISMCTS plus re-sampling of the acting non-root player's hidden information at every node it acts in. Goodman's Mixed-track entry was 'Predictor IS-MCTS' (tree only for the root player, partners modeled by fixed heuristic policies).

**Search unit and horizon**

One action per decision (in Dou Di Zhu a move is split into base move then kicker as two consecutive tree nodes). Cowling 2012: 10,000 iterations per decision with uniformly random rollouts to game end, reward scored at the terminal state. Goodman: random or heuristic (Van den Bergh) rollouts to game end with scores normalized to 0-1; the 40 ms competition entry drops rollouts and scores newly expanded leaves with a learned Q/V function. Measured tree depth in Hanabi (4 players): mean deepest-node depth 3.2 at 100 ms rising to 5.2 at 3,000 ms with full action space; 6.7-11.0 once rule-based action restriction cut branching from 32 to 9.

**Hidden card sampling**

Cowling 2012: uniform sampling from the root player's information set, one new determinization per iteration (so 10,000 worlds per decision), with hard consistency constraints (in LOTR:C every revealed piece identity and every deduced possibility is respected; in Dou Di Zhu unseen cards are randomly reassigned among opponents). The tree policy then becomes a 'subset-armed bandit': UCB uses an availability count (how often a child was legal when its parent was visited) in place of the parent's visit count. Determinized UCT instead fixes a small set of worlds (e.g. 40 worlds x 250 iterations or 10 x 1,000). Cowling et al. argue accurate beliefs matter less than robustness in these games: in a simplified Dou Di Zhu a perfect opponent model gave only a small gain over uniform beliefs (thesis: inference raised determinized minimax win rate ~10%, ~23% with a perfect opponent model). Likelihood-weighted variant (thesis ch. 7, CIG 2015): a particle-filter belief over determinizations; after each observed opponent move the belief is (i) zeroed for worlds where the move was illegal, then (ii) mixed toward the frequency with which each world reached that move's node in the player's own last search tree, weighted by w = that node's visits / total iterations so rarely explored branches cannot dominate. This uses the searcher's own ISMCTS statistics as the opponent model instead of an external model. A second belief psi (what opponents could have inferred about me) is kept for self-determinizations and updated from the merged trees of all self-determinizations so the player's real hidden information does not leak into it. Goodman 2019: the root player's own hand is redrawn every iteration from cards consistent with the hints received; then at each node where another player acts, that player's hand is redrawn uniformly from hands consistent with the hints they have received (their own information set), the action is applied to the redrawn card (so a played card is the sampled one, not the true one), and on leaving the node the known hand is restored, incompatible cards removed and empty slots re-determinized; cards drawn after a play are drawn after the restore. Beliefs are uniform within each information set (no soft inference beyond the 'playable now' convention, which acts as hard inference). Mixed track: partner policy, not cards, is sampled per iteration from a Bayesian posterior over 10 candidate policies whose likelihoods come from a learned 10-way classifier on observed moves (per-move update capped at log(10^6)).

**Opponent decklist assumption**

Not applicable in the strict sense: all games use a fixed, publicly known card or piece set (standard Dou Di Zhu deck, 50-card Hanabi deck, fixed LOTR:C pieces), so only the location of known cards is hidden and the unseen-card pool is exactly 'all cards minus seen cards'. No deck-list uncertainty was modeled or measured. The closest measured analogue is the value of better beliefs about hands: small in Dou Di Zhu, large in The Resistance (inference cut a non-bluffing spy team's win rate from 71.7% to 5.3%).

**Strategy fusion and fixes**

The central motivation. Determinized UCT/PIMC solves each world as perfect-information, so it implicitly assumes it can act differently in worlds it cannot tell apart (strategy fusion) and ignores non-locality. ISMCTS fixes strategy fusion for the root player by sharing one node per information set; SO-ISMCTS still fuses across opponent moves it cannot observe (bad in phantom games); SO+POM fixes that but models the opponent as random among indistinguishable actions; MO-ISMCTS fixes both by giving each player its own information-set tree. Measured: Phantom (4,4,4) ranking at 95% confidence was cheating ensemble UCT > cheating UCT > MO-ISMCTS > determinized UCT > SO-ISMCTS > SO-ISMCTS+POM; LOTR:C Dark player: determinized UCT lost to all three ISMCTS variants by a large margin; LOTR:C Light player: MO-ISMCTS about 4.4 points ahead of determinized UCT (significant at 95%); Dou Di Zhu over 5,000 deals x 75 plays: determinized UCT 43.6%, ISMCTS 42.3%, cheating UCT 56.5% overall, but in the 1,421 deals where cheating helps significantly ISMCTS beat determinized UCT. Goodman showed a second form: strategy fusion inside the opponent model. MO-ISMCTS determinizes once at the root, so other players act as if they know everything the root player knows; in Hanabi a partner always 'knows' its playable card, hints become worthless, and the search does not improve with time. RIS-MCTS fixes this by re-determinizing from the acting player's view at every node.

**Pimc property measurements**

Long et al. 2010 leaf correlation, bias and disambiguation were not measured in these works. Closest proxies: Cowling 2012 split 5,000 Dou Di Zhu deals by whether cheating UCT beat determinized UCT (1,421 deals yes, 3,562 no difference, 17 the reverse), showing hidden information matters in a minority of deals; and measured the branching blow-up (about 88 unique opponent leading plays per determinization versus about 1,500 unique across 1,000 determinizations, nearly 10x after only 40). Not done per decision type.

**Opponent model in search**

SO-ISMCTS: opponent decisions are made by UCB at opponent nodes of the root player's own tree, under the root's determinization (a max-n style self-model that effectively lets the opponent see the sampled world). SO+POM: opponent picks uniformly among moves the root cannot distinguish. MO-ISMCTS: each opponent chooses by UCB in its own information-set tree, still under the root's determinization. RIS-MCTS: same as MO-ISMCTS but the acting player's hidden information is re-sampled from its own view at each node. Mirror track: all seats use the same algorithm. Mixed track: Predictor IS-MCTS, partners replaced by one of 10 fixed heuristic or learned policies sampled from a Bayesian posterior. Self-determinizing players (CIG 2015) keep opponent trees for worlds the opponent thinks possible, so the opponent model does not assume it knows the player's hidden role or cards.

**Opponent observation in simulation**

This is exactly the failure Goodman documents. In SO-ISMCTS and MO-ISMCTS the simulated opponent's choices and their outcomes are computed in the root player's determinization, so the opponent effectively acts on the full sampled state including what the root player knows (opponent omniscience relative to the root's knowledge). In Hanabi this leak is immediate (the next player's move at depth two is affected) and crippling: vanilla MO-ISMCTS with random rollouts scored 3.87-3.94 in 4-player Hanabi at every budget from 100 ms to 3,000 ms. Goodman notes the leak is weaker in games where the hidden information is about one's own position, since it only bites after the root's next move. RIS-MCTS makes every acting player act on its own seat view (its hand redrawn from its own information), at the price of sometimes creating worlds incompatible with the root's information set. The thesis notes the same leak for bluffing: any bias toward true determinizations bleeds the player's real hidden information into the modeled opponent policy, so the self-determinization belief is updated only from merged trees.

**Chance nodes**

Chance outcomes (deck order, LOTR:C defender choice) are fixed inside each determinization and so are sampled per iteration; LOTR:C models reveals as an environment player. Goodman's implementation is open-loop: a card drawn from the deck does not create a new information-set node (formally incorrect, but avoids up to 25 child information sets per play/discard), statistics are shared, and actions illegal in the current iteration's world are ignored, as in the partially-observable-move handling of ISMCTS.

**Depth and leaf evaluation**

Cowling: random rollouts to game end; depth mattered more than world count in LOTR:C (at a fixed 10,000 iterations, 1 world x 10,000 iterations reached mean tree depth 8.6 versus 4.1 for 40 x 250, and as Light beat the 40 x 250 player by 22.9 points; a 40 x 10,000 player won 73.2% as Light and 83.0% as Dark against 40 x 250). Human testers said MO-ISMCTS's weakest aspect was combat card play: it spent powerful cards where weaker ones would do, attributed to not searching deep enough to see the value of holding a strong card. Goodman: heuristic rollouts beat random rollouts when they can use hint information; in the 40 ms entry leaves are scored by a learned Q/V net with no rollout, all children of a leaf are expanded at once and the best estimate is backed up, and 30 ms of such search matched 1,000 ms of full RIS-MCTS with rollouts.

**Action factoring for multiselect**

Dou Di Zhu: move-with-kicker choices factored into two consecutive decision nodes (base move, then kicker), similar to move grouping. Hanabi: nine heuristic rules each propose at most one action, cutting a 4-player branching factor from 32 to 9 with no later unpruning. Simultaneous combat-card choice in LOTR:C handled through partially observable moves. No pointer networks or explicit subset/STOP factoring.

**Sample sharing and variance reduction**

ISMCTS shares statistics across all worlds in one information-set tree, but each iteration uses a different world, so candidate actions are not compared on common random numbers. Availability counts correct the UCB bias from actions that are only sometimes legal. Trade-off measurements: determinized UCT in LOTR:C got worse with more worlds at a fixed 10,000-iteration budget because each tree got shallower, while Dou Di Zhu was insensitive once both counts were large enough; Dou Di Zhu ISMCTS suffered because worlds with different legal moves flood the info-set tree with new branches near the root. Whitehouse (The Resistance, 40,000 iterations): spy win rate rose from 7.2% with no self-determinizations to a 13-14% plateau when 3/8 to 7/8 of the budget went to self-determinizations, falling to 10.2% at 100%; about 5,000 true determinizations sufficed.

**Search regularization to blueprint**

None. No KL or magnet term toward a policy. The closest mechanisms are hard rule-based pruning and Goodman's node initialization (each expanded node starts with one implied visit at the learned evaluation's value), which biases but does not regularize the search.

### Net Integration

**Policy prior use**

Cowling 2012: none (knowledge-free). Goodman: rules act as a hard candidate filter; the first learned net is a rule classifier (31 inputs, 30-unit hidden layer, 9 outputs) and the learned evaluation EvalFn(1) is used as the rollout policy when generating data for EvalFn(2); in the 40 ms entry the evaluation initializes expanded nodes (n(a)=1, V(a)=estimate), similar to a prior.

**Value net use**

Goodman: a shallow MLP (38 inputs: 11 core game features, 4 per player, 7 action features; one 30-unit ReLU hidden layer; one output) predicts the mean final score Q(s,a); V(s) is read by zeroing the action features. Targets are MCTS child-node mean scores (search-backed values, not raw game outcomes), taken from the root and from every deeper node with at least 50 visits, so the net is trained on a 'penumbra' of states around the played line, which is closer to the states the later search reaches (the DAgger argument the author cites). Trained with DL4J, squared error, Adam, batch 16. No perfect-information critic. Cowling: no value net.

**Search for training targets**

Goodman used offline RIS-MCTS as an expert to train the evaluation, iterated three times (expert-iteration style): EvalFn(1) from 300 five-player games at 3 s per move with random rollouts (258k records); EvalFn(2) from 500 games at 10 s per move using EvalFn(1) as the rollout policy; EvalFn(3) from 200 games at 30 s per move with exploration C raised from 0.1 to 3 to widen the sampled states (704k records), which was needed to get any gain in the third round. Measured: the greedy policy from each net played at least as well as the search that produced its data, often better (iteration 1: training search averaged 14.8 +/- 0.3 in 5-player games, greedy EvalFn(1) 17.8 +/- 0.2 at about 3 ms per move; iteration 3: 30 s per move search 19.3 +/- 0.1, greedy EvalFn(3) the same). Adding 30 ms of RIS-MCTS on top of the net (no rollouts) beat the greedy net in every setting: iteration 3, 2/3/4/5 players: 18.8/20.0/20.1/19.2 greedy versus 20.5/21.0/20.9/19.7 with search (standard error 0.1). Using non-root tree nodes as extra training data is presented as a contribution. Cowling et al.: play-time search only.

**Cheap search tricks**

Goodman: 40 ms competition limit (30 ms used for search with 10 ms slack) on a single Google Cloud n1 vCPU; learned leaf evaluation instead of rollouts; expand all children at a leaf and back up the best estimate; one implied prior visit per new node; rule-based branching cut (32 to 9); open-loop node sharing across draws. Cowling: ISMCTS costs 2-4x more per iteration than determinized UCT (about one third of the iterations per second in Dou Di Zhu and LOTR:C), but relative strengths held when compared at equal time. OpenSpiel's max_world_samples option caps the number of distinct root worlds (sampled with replacement) to reuse states.

**Training throughput vs search tradeoff**

Not measured against simply playing more games without search. Indirect evidence from Goodman: a cheap net distilled from slow offline search matched that search, and a small amount of play-time search on top still added 0.5-1.7 points, but no equal-compute comparison with search-free self-play was run.

### Cost and Scale

**Compute per decision**

Cowling 2012: 10,000 iterations per decision (chosen as roughly 1 s on efficient code); per-second rates measured on a 2.53 GHz Xeon E5630 desktop: SO/MO-ISMCTS 2-4x slower per iteration than determinized UCT; Phantom 10,000 iterations in under 1 s. Whitehouse: The Resistance experiments used 20,000-40,000 iterations; 1,000,000 iterations was called infeasible for a commercial product. Goodman: experiments at 100, 300, 1,000 and 3,000 ms and at 1 s and 10 s per move; competition 40 ms per move on one vCPU.

**Laptop feasibility**

Yes for play time with the game logic in Rust: ISMCTS itself is cheap, and RIS-style re-determinization at each opponent node costs one extra seat copy (~7 us) per opponent decision, negligible next to a 0.63 ms Python net call. The binding cost is net calls: a full ISMCTS with one net leaf evaluation per iteration at 2,000 iterations is about 1.3 s per decision before batching, acceptable only at selected decisions (counters and blocks), and 10,000 iterations (Cowling's budget) would be about 6 s. Goodman's recipe (tiny net, 30 ms search) is laptop-trivial. Training-time search (Goodman-style offline expert games) is feasible on a laptop only if search runs at a small subset of decisions or with few iterations; the Unity simulator at ~2,000 games/h cannot host it, the Rust engine can.

### Selective Search

**Which decisions and trigger**

Every decision is searched in all these works; there is no uncertainty- or margin-based trigger. The only selectivity is rule-based action pruning (Goodman) and skipping forced moves.

### Results

**Strength gain from search**

Gain over the same net without search (Goodman, 40 ms table, standard error 0.1, players 2/3/4/5): EvalFn(1) 20.0/19.5/19.0/17.8 versus RIS-MCTS-NR(1) 20.0/20.1/19.8/19.0; EvalFn(2) 20.0/19.9/19.6/18.5 versus 21.0/20.5/20.0/19.1; EvalFn(3) 18.8/20.0/20.1/19.2 versus 20.5/21.0/20.9/19.7. Gain of RIS over MO-ISMCTS (4 players, rule-restricted, random rollouts, 100 to 3,000 ms): 9.49-10.67 versus 17.43-18.14, i.e. 8-11 points; without rules the gain was small (MO 3.87-3.94 vs RIS 4.21-5.21 random rollouts; 11.40-18.36 vs 11.90-18.48 with Van den Bergh rollouts). The 'playable now' convention added up to 2 points (RIS+C, Van den Bergh rollouts: 17.86 at 100 ms to 20.81 at 3,000 ms). Search over a heuristic: the Van den Bergh rules alone score 17.20 +/- 0.08 in 4-player games; rule-restricted RIS-MCTS beats it even at 100 ms. Cowling: no net; see strategy_fusion_and_fixes for ISMCTS versus determinized UCT.

**Results vs humans or baselines**

LOTR:C: MO-ISMCTS played 64 games against intermediate-to-expert humans (random setups, revealed identities shown to the human): 14/32 wins as Light and 16/32 as Dark, i.e. evenly matched. Dou Di Zhu: both ISMCTS (10,000 iterations) and determinized UCT (40 x 250) significantly beat AI Factory's commercial flat-Monte-Carlo agent (1,000 games against two copies); with 100x more iterations for the commercial agent the three were not significantly different. Spades: ISMCTS beat AI Factory's heuristic AI at its normal (hardest shipped) level and was on par at a very large budget; ISMCTS shipped in AI Factory Spades (over 2.5 million downloads). Hanabi: RIS-MCTS won the CIG 2018 Mirror track and gave the best published 2-4 player scores at the time (e.g. RIS-MCTS+vdb+C 10 s: 20.5/22.0/21.3/20.0 for 2-5 players), but trailed the hand-coded WTFWThat and SmartBot bots and the 2-player deep-RL results of Foerster et al. 2018 (23.9).

**Evaluation protocol and power**

Cowling: LOTR:C round-robin with 750 games per pairing and per seat, Clopper-Pearson 95% intervals, repeated with random setups; Dou Di Zhu 5,000 deals x 75 plays per algorithm (first study 1,000 preselected deals); Phantom round-robin with 95% significance. Goodman: 500 games per setting (standard error 0.06-0.15 points), 200 games at 1 s (SE 0.2) and 100 games at 10 s (SE 0.3); self-play mirror games (cooperative, so seat alternation is moot). Gains of ~0.3 points were detectable at 500 games; with random rollouts the 1 s versus 10 s differences were not significant, while the Van den Bergh-rollout version kept improving.

**Exploitability probe**

No best-response attack was run. Related evidence: in The Resistance a non-bluffing ISMCTS spy team fell from 71.7% to 5.3% when the non-spies ran particle-filter inference, showing how exploitable an agent that ignores what its moves reveal can be; the explicit bluffing variant recovered to 37.0%.

**Deck specificity**

No decks. LOTR:C experiments used one hand-designed setup (repeated with random setups); Goodman trained EvalFn on 5-player games and applied it to 2-5 players. The algorithms are game-agnostic; nothing is tied to a deck.

**Known failures**

(1) Hidden-information leak into the opponent model (Goodman): MO-ISMCTS determinizes once at the root, so simulated partners and opponents act on what the root knows; in Hanabi scores stayed at 3.9 regardless of time. Fix: RIS-MCTS re-determinizes the acting player's hidden information at every node. (2) RIS-MCTS's own flaw: re-sampled worlds can contradict the root's information set (a partner 'plays' a sampled card the root knows it does not hold), and those impossible results are backed up into root statistics, polluting them; Goodman speculates this explains the slight decline at larger budgets and leaves a fix (only back up to nodes the world could have come from) to future work. It also does nothing new for non-locality and keeps uniform beliefs. (3) ISMCTS branching blow-up when worlds differ in legal moves (Dou Di Zhu): the info-set tree accumulates moves from many worlds and rarely gets past opponent leading plays at 10,000 iterations, so it only ties determinized UCT. (4) SO-ISMCTS strategy fusion under partially observable opponent moves, and SO+POM's near-random opponent model (Phantom). (5) Shallow search wasting strong combat cards (LOTR:C human feedback). (6) Cheating players are overly pessimistic because they assume the opponent also cheats. (7) No inference or bluffing makes ISMCTS exploitable in deduction games; adding self-determinizations is costly and any bias toward true worlds re-leaks hidden information into the opponent model. (8) 2-4x per-iteration cost over determinized UCT. (9) Open-loop draw handling is formally incorrect (accepted for branching reasons).

### Fair Play

**Hidden info leak safeguards**

By construction: worlds are sampled only from the searching player's information set (OpenSpiel enforces this through State::ResampleFromInfostate or a custom resampler, and keys nodes by information-state or observation string); RIS-MCTS adds per-node re-sampling so other players' simulated decisions use their own information; the bluffing belief psi is updated from merged trees so the player's true role does not leak into its model of what opponents know. Goodman's diagnosis doubles as a test: a search that does not improve with more time, or that makes hints/counter-information worthless, signals a leak. No explicit holdout or unit tests for leaks are reported.

### Relevance

**Relevance to our setup**

Rocks's counter and block choices are made during the opponent's attack step, so any lookahead must simulate the rest of the opponent's turn (further attacks, events, DON attachments) and Rocks's own later counter and block replies. ISMCTS gives four directly usable lessons. (a) Goodman's leak: if, inside a sampled world, the opponent's attack choices are produced from the full world, which contains Rocks's real counters and life cards, the opponent model knows exactly how much counter power Rocks holds and routes attacks around it; the search then cannot see any value in hidden, held counters and can be pushed toward spending early, the same direction as the observed failure (spending at 4-5 life, short ~2,000 on the final hit). The fix maps one-to-one onto the Rust seat copy: at each simulated opponent decision, build the opponent's seat view from the sampled world (Rocks's hand, life and deck redrawn from Rocks's decklist minus cards the opponent has seen) and run the PPO policy on that view; effects then resolve against the sampled world, as in RIS-MCTS's ENTERNODE/EXITNODE. With a policy net that only reads an observation tensor, most of this is automatic as long as the encoder is always called on the acting seat's copy; full RIS-style re-sampling matters if any opponent logic reads the state directly. Goodman's caveat applies: worlds re-sampled for the opponent can contradict Rocks's knowledge, so keep the outcome on the true sampled world and only re-sample the opponent's input. (b) Strategy fusion on Rocks's own later decisions: Rocks's second and third counter choices inside the rollout must also act on Rocks's seat view, or the search assumes it will know the opponent's hand and life triggers when it counters later. At the root, score every counter option over the same set of worlds and pick by the average, which is the info-set-node idea in flat form. (c) Horizon: Cowling's report that a shallow MO-ISMCTS wasted strong combat cards where weaker ones sufficed is the same symptom as mis-timed counters; the lookahead should run at least to the end of the opponent's turn and score with the PPO value head at the start of Rocks's next turn, so held counters keep their value. (d) Goodman's distillation loop (offline search games, train on root plus non-root nodes with at least 50 visits, greedy net matched the 30 s/move search, then 30 ms of search on top added 0.5-1.7 points) is a cheap expert-iteration path: run seat-view search only at counter and block decisions in Rust self-play and train the policy/value on those labels, including nearby off-path states. Cost on one laptop: re-determinization adds only Rust copies; a flat evaluation of 2-4 counter options x 16-32 worlds x ~10 policy calls per rollout is about 0.3-1.3 s per decision before batching, fine for selected decisions; a full ISMCTS tree with thousands of net-evaluated iterations is not. The one thing to copy: every policy call inside the lookahead runs on the acting seat's own view (a seat copy re-sampled from that seat's information), never on the sampled world, for the opponent's simulated attacks and for Rocks's own later counters alike.

### Not confirmed

- code_engine_availability
- training_compute
- rng_and_seed_isolation

<a id="item-6"></a>
## 6. Hearthstone and other card-game search agents

*Card-game search*

### Basic Info

**Name**

Hearthstone and other collectible/deck-building card-game search agents: determinized UCT with chance-node bucketing and learned high-level rollout policies (Zhang & Buro 2017); MCTS with a supervised value network and board solver (Swiechowski, Tajmajer, Janusz 2018); prediction-based determinization of the opponent's hand and deck (Dockhorn, Frick, Akkaya, Kruse 2018; Dockhorn & Kruse 2020; Dockhorn PhD 2020); the Hearthstone AI Competition on partially observable SabberStone (2018-2020); the Tales of Tribute AI Competition (2023-2026) and Loos 2026 behavioral-cloning thesis; Duelyst II one-ply MCTS with action factoring (McKenney & Ruml 2023)

**Year and authors**

Zhang & Buro, University of Alberta, IEEE CIG 2017 pp. 309-316 (peer reviewed; also Zhang's 2017 MSc thesis). Swiechowski, Tajmajer, Janusz (Warsaw / Silver Bullet Labs), IEEE CIG 2018 pp. 445-452 (peer reviewed; arXiv 1808.04794 is a pre-camera-ready draft with partly garbled tables). Dockhorn, Frick, Akkaya, Kruse (OVGU Magdeburg), IPMU 2018 (peer reviewed, Springer CCIS); Dockhorn & Kruse, 'Predicting Cards Using a Fuzzy Multiset Clustering of Decks', Int. J. Computational Intelligence Systems 13(1) 2020 (peer reviewed); Dockhorn PhD thesis 'Prediction-based Search for Autonomous Game-Playing' (Magdeburg, defended June 2020). Hearthstone AI Competition: Dockhorn & Mostaghim, arXiv 1906.04238 (2019) plus official results slides for CoG 2019 and 2020 (community competition reports). Tales of Tribute: Kowalski, Miernik, Polak, Budzki, Kowalik (University of Wroclaw), arXiv 2305.08234 (preprint, v4 2024), competitions at CoG 2023-2026; Tamas Loos, Aalborg University MSc thesis, Feb 2026 (not peer reviewed). Duelyst II: Bryan McKenney & Wheeler Ruml (University of New Hampshire), IEEE CoG 2023 short paper (peer reviewed), plus McKenney's 2024 MSc thesis.

**Game**

Hearthstone (Blizzard CCG; Zhang & Buro on Silverfish's simulator with full-game support added; Swiechowski on a custom C++ simulator with 483 cards; Dockhorn and the competition on SabberStone, C#). Tales of Tribute (Elder Scrolls Online deck-builder) via the ScriptsOfTribute .NET engine. Duelyst II (CCG on a 9x5 tactics grid), in the game's own JavaScript codebase.

**Hidden information**

Hearthstone: the opponent's hand (count visible, contents hidden), the opponent's 30-card deck list (chosen from over 1,000 cards) and its order, and one's own deck order; random card effects. Zhang & Buro explicitly assumed both decks known in experiments. In the competition the opponent's hand and deck are replaced by dummy cards; the agent sees the board, its own hand, its own remaining deck contents and the opponent's hand size. Tales of Tribute: the opponent's hand and draw pile are merged into one known multiset (contents known, split and order not), one's own draw pile is given sorted (order hidden), and the tavern pile is face down except the five visible cards. Duelyst II: opponent deck (39-54 cards from a faction plus neutrals) and hand (max 6) unknown; some actions are stochastic.

**Sources**

- https://skatgame.net/mburo/ps/cig17-hsai.pdf (Zhang & Buro 2017, full text read)
- https://arxiv.org/abs/1808.04794 and https://ar5iv.labs.arxiv.org/html/1808.04794 (Swiechowski et al. 2018, read)
- https://adockhorn.github.io/files/slides/Predicting%20Opponent%20Moves%20for%20Improving%20Hearthstone%20AI.pdf (Dockhorn et al. IPMU 2018 talk slides, read; paper DOI 10.1007/978-3-319-91476-3_51 not read)
- https://www.atlantis-press.com/journals/ijcis/125943384/view (Dockhorn & Kruse 2020 fuzzy multiset deck clustering, read)
- https://adockhorn.github.io/phdthesis.html and https://adockhorn.github.io/files/slides/phd_defense.pdf (Dockhorn PhD 2020 abstract and defense slides; full thesis PDF too large to fetch)
- https://github.com/ADockhorn/StateDeterminizationExperiments (thesis experiment code and raw results, inspected)
- https://arxiv.org/abs/1906.04238 and https://ar5iv.labs.arxiv.org/html/1906.04238 (Introducing the Hearthstone-AI Competition, read)
- https://hearthstoneai.github.io and https://hearthstoneai.github.io/files/slides/2019-Results-Hearthstone-AI-Competition.pdf and https://hearthstoneai.github.io/files/slides/2020-Results-Hearthstone-AI-Competition.pdf (competition site and results slides, read)
- https://arxiv.org/html/2305.08234v4 (Introducing Tales of Tribute AI Competition, read)
- https://github.com/ScriptsOfTribute/ScriptsOfTribute-CompetitionsArchive (2025 ranking.csv, 2025/2026 READMEs, SakkirinaSolo.cs source read)
- https://projekter.aau.dk/learning-based-decision-making-in-a-competitive-card-game-ca046171.html and https://projekter.aau.dk/projekter/files/822057972/MasterThesis_LT_02_2026.pdf (Loos 2026 thesis, read)
- https://www.cs.unh.edu/~ruml/papers/duelyst-cog-23.pdf (McKenney & Ruml 2023, full text read)
- https://scholars.unh.edu/thesis/1889 (McKenney 2024 MSc thesis record, abstract only via search snippet)
- https://pure.korea.ac.kr/en/publications/enhancing-monte-carlo-tree-search-for-playing-hearthstone/ (Choe & Kim CoG 2019 record, abstract only)

### Search Method

**Search family**

Mostly determinization (PIMC-style) MCTS, nearly all limited to the searcher's own turn. Zhang & Buro: determinized UCT (DUCT) over a fixed set of pre-sampled worlds whose statistics are aggregated where worlds share an action. Swiechowski: per-iteration determinization (a PIMC/ISMCTS hybrid that uses information sets only as transposition keys). Dockhorn 2018: an ensemble of MCTS runs on several predicted opponent hands combined by (weighted) majority vote, searching three plies (own turn, opponent turn, own turn) per the description in McKenney & Ruml. Hearthstone competition winners: own-turn depth-limited search ('dynamic lookahead', pruned BFS plus heuristics) and MCTS variants; Choe & Kim (MCGS, 2019 user-deck winner) used sparse sampling to handle hidden information and randomness. Tales of Tribute: root-parallel MCTS over 5 seeds (2023 winner); single-sampled-world MCTS with sampled chance children (2025 winner SakkirinaSolo); beam search, decision trees, behavioral-cloning nets without search (Loos). Duelyst II: one-ply MCTS (1MC) plus flat rollout baselines. None use CFR or belief-state search.

**Search unit and horizon**

Zhang & Buro: multi-action turns; returns a whole move sequence for the turn (most visited child recursively, with a re-search if a later move in the sequence is rarely visited); rollouts run up to d=5 turns and are scored with Silverfish's expert-tuned end-of-turn evaluation. Swiechowski: atomic actions in tree; random rollouts cut at the end of a player's turn once at least 20 steps have been simulated, then scored by the value net. Dockhorn 2018: three plies, with the n best end-of-turn states of one ply seeding the next ply's search and returning a full action sequence. Competition and ToT entries: own turn only, heuristic evaluation of the state after END_TURN (2023 ToT winner; SakkirinaSolo rolls out to END_TURN and evaluates, with tree depth capped at 20). Duelyst 1MC: rollouts stop at the end of the agent's own turn because the opponent's turn cannot be simulated without a model of their deck and hand; one action chosen per search.

**Strategy fusion and fixes**

Not analyzed in any of these papers. Strategy fusion is mostly sidestepped by stopping at the end of the searcher's own turn: within one's own turn the only hidden information is one's own future draws and random effects, which the worlds or chance children cover. Zhang & Buro's DUCT aggregates statistics across the pre-sampled worlds that share an action at a node (partially information-set-like). Swiechowski's information-set transposition keys play the same role. No measurements of how much fusion hurt.

**Pimc property measurements**: None reported for Hearthstone, Tales of Tribute or Duelyst.

**Opponent model in search**

Zhang & Buro: inside rollouts (up to 5 turns) both sides use the same rollout policy (Silverfish-style heuristics, later the learned high-level card-play net plus greedy target choice); Silverfish itself uses an opponent-modeling module that generates commonly played actions for its 3-ply expectimax. Swiechowski: random (or heuristically biased) rollout moves for the opponent until the turn cutoff. Dockhorn 2018: the opponent's ply is searched with MCTS from the predicted hand (same search). Competition, ToT and Duelyst: opponent's turn generally not modeled at all; SakkirinaSolo's tree stops at END_TURN.

**Opponent observation in simulation**

Where opponents are simulated, they act on the full sampled world: Zhang & Buro's rollout policies and their card-play networks were trained on and fed open-hand (fully observed) states; Swiechowski's rollouts and value net use the determinized full state and the net was trained on cheater-MCTS games; Dockhorn's opponent ply runs on the predicted complete hand. None restrict the simulated opponent to its own seat view. The own-turn-only agents avoid the issue by not simulating the opponent.

**Chance nodes**

Zhang & Buro: explicit chance nodes, bucketed by mana cost with pre-sampling (the main contribution, CNB). Swiechowski: no explicit chance nodes; outcomes recomputed each time a move is applied and averaged in the move statistics. Choe & Kim: sparse sampling of stochastic outcomes. SakkirinaSolo: a move is flagged stochastic if it reveals new cards in hand or tavern; such children keep a growing list of sampled successor states created with new seeds (progressive chance sampling). Duelyst: stochastic outcomes sampled by the game code; mulligan handled by assuming an arbitrary opponent mulligan.

**Depth and leaf evaluation**

Zhang & Buro: rollout depth limit d=5 turns, leaf scored by Silverfish's hand-tuned end-of-turn evaluator; depth not varied. Swiechowski: rollouts cut at end of turn after at least 20 steps and scored by a value net (3 dense layers 256-128-64, tanh, softmax over the two players), which helped most at the shorter 0.5 s budget. Dockhorn: 3 plies with a greedy static evaluator in rollouts. Competition and ToT: own-turn depth with heuristic evaluation (ToT 2023 winner: EA-tuned weights per game stage plus human tier lists). Duelyst: one ply with a hand-written static evaluator; preliminary multi-ply planners with a belief about the opponent's deck and hand were 'unpromising', attributed to an evaluator not accurate enough for deeper lookahead.

**Action factoring for multiselect**

Zhang & Buro: two-level actions (high-level 'play card X' chosen by a learned policy, low-level target chosen by a greedy cost-effect heuristic); the card-play net predicts the whole set of cards played this turn. Swiechowski: complex actions split into atomic moves (card, placement, target) plus a once-per-turn 'board solver' macro action that greedily builds the attack sequence (lethal check, then threat removal, then gain-loss scoring over up to 64 attacker-defender pairs) to tame attack ordering (about 10^10 orderings in pessimistic cases). Duelyst 1MC: action tree factored as action type (Mulligan, MoveUnit, AttackWithUnit, PlayCard, ReplaceCard, EndTurn, FollowUp), then action source (which unit/card), then ground action; it helped only with greedy rollouts and choosing by visits (34% to 51% win rate), not when choosing by value. Loos: a pointer-style network that scores actions by card content rather than position, with heads for 64 choice slots. ToT engines expose multi-card choices as MAKE_CHOICE moves.

**Sample sharing and variance reduction**

Zhang & Buro's DUCT is effectively common random numbers: 10 fixed worlds visited in turn by every iteration, so candidate actions are compared on the same worlds; the number of worlds was not varied. ToT 2023 winner: 5 seed-specific trees with the time budget split between them and moves chosen by average score. Dockhorn: several predicted hands, results combined by weighted majority vote; the slides flag the trade-off between better prediction and more predicted hand sets as open. Swiechowski: a fresh world every iteration (no sharing). No study of where extra worlds stop helping.

**Search regularization to blueprint**

None. Search fully replaces any policy; the closest mechanisms are rule-based pruning (Silverfish move pruning; SakkirinaSolo's rule-based root moves that bypass search) and policy-shaped rollouts.

### Net Integration

**Value net use**

Swiechowski: value net predicting each player's win probability from 750 low-level features plus 10-dim word2vec card-text embeddings; trained on game outcomes, first from 3.5M states of cheater MCTS games (1 s per move, 400 decks; validation accuracy 0.76), then iteratively on self-play (20k initial MCTS games, +3,000 games per iteration, FIFO buffer of 1M samples, 64 iterations; accuracy 0.775 first player / 0.794 second player on one matchup). It is applied at end-of-turn states the rollouts reach, but no calibration study was reported, and training on cheater games means targets come from perfect-information play. Zhang & Buro, competitions, Duelyst: hand-crafted evaluators, no value net.

**Search for training targets**

Zhang & Buro: search games were distilled into the rollout policy: 3 mirror matches x 27,000 open-hand DUCT-Sf+CNB games at 10,000 rollouts per move gave about 4M (state, cards-played-this-turn) samples; the nets predicted turn card sets better than Silverfish (e.g. CNN 1.75M params 74.9-91.9% strict accuracy by mana band versus Silverfish 66.2-86.7%). Used as a rollout policy inside the same search it raised win rate to 57.2% (stderr 1.3) combined over the search without it; used alone with a greedy target chooser and no search it beat Silverfish 1-turn 54.6% but lost to Silverfish 3-turn search 18.8%. Swiechowski: expert-iteration-like loop where MCTS self-play games retrain the value net each iteration (best nets came from iterations 21 and 33, selected by Glicko-2 over about 50k matches among 64 versions). Loos 2026: pure behavioral cloning of the ToT 2025 winning MCTS bot (6,400 games, 673,619 decisions) plateaued at about 59% move agreement across 84K-2.3M parameters, with data beyond 4,000 games adding nothing (58.83% vs 58.87%); live, the 457K-parameter net won 12% against its teacher (50 games, 95% CI 4.5-24.3%), 36.9% overall against eleven competition bots and 12-15% against the strongest MCTS bots; three DAgger rounds (+169k teacher-labeled learner states) gave no consistent gain. The author attributes the ceiling to the teacher using information produced by search that the student cannot see from the current state, compounded by behavioral-cloning error accumulation.

**Cheap search tricks**

Zhang & Buro: chance bucketing and pre-sampling; time management (2/3 of the budget for the first search, re-search from the first rarely visited move with fewer than 50 visits); high-level net evaluated once per turn; a small DNN (60 us per minibatch) preferred over a CNN 10x slower; C#-to-Python via PythonNet with a preallocated NumPy array where only indices are sent (negligible delay). Swiechowski: rollout truncation with the value net; board-solver macro action. SakkirinaSolo: tree reuse across moves in the same turn, rule-based easy moves skip search, per-move budget min(0.65 s, remaining turn time / 4) within a 9.8 s turn cap, fast policy fallback when time runs out. Duelyst: skip search when only one action is legal. No Gumbel or batching tricks.

### Cost and Scale

**Compute per decision**

Zhang & Buro: 5 s per move (DUCT vs Silverfish) and 10 s per move (rollout-policy test), 10 worlds, on an Intel i7-4710HQ laptop CPU with a GTX 860M laptop GPU for the nets; HLR rollouts were 5-10x slower than plain rollouts; one 500-game mirror match took a day. Swiechowski: 0.5 s and 1 s per move on a C++ simulator of about 10k full games/s (SabberStone about 200 games/s, which is why their competition entry limited MCTS to the current turn). Hearthstone competition: 60 s per turn. ToT: 10 s per turn, 256 MB; SakkirinaSolo spends at most 0.65 s per move. Duelyst: 15 s per action allowed; 1MC averaged about 13 s per action, Rollout(1 greedy) about 16 s, Rollout(7 random) about 5 s, because the JavaScript state copy serializes the whole state to JSON.

**Training compute**

Zhang & Buro: 81,000 open-hand search games at 10,000 rollouts per move for about 4M samples, nets trained in Keras on a GTX 860M (500-1,000 episodes to converge). Swiechowski: 3.5M samples from 1 s/move cheater games plus 20k + 64 x 3,000 self-play games; hardware not stated. Dockhorn & Kruse: 956 decks and 3,062 replays (no game-playing training). Loos: 12,800 teacher games collected (6,400 used), small MLP/pointer nets. Hearthstone competition, Duelyst: no learning.

**Laptop feasibility**

Yes for the designs that matter: Zhang & Buro already ran a C# simulator plus Keras nets via a Python bridge on a 2014 laptop (i7-4710HQ), close to our Rust engine plus Python net, though with seconds per move. With 7 us seat copies and 0.63 ms net calls, a DUCT-style evaluation of 2-4 counter/block options over 10-32 shared worlds with policy rollouts to the end of the opponent's turn (roughly 10 net calls each) is about 0.1-0.8 s per decision before batching; SakkirinaSolo-style own-turn MCTS within 0.65 s per move is feasible only if most rollout steps use a cheap heuristic rather than the Python net. Training-time search at every decision would multiply self-play cost by hundreds; restricted to counter/block decisions it is plausible on the Rust engine, not on the ~2,000 games/h Unity sim.

### Selective Search

**Which decisions and trigger**

Mostly every decision is searched. Exceptions: SakkirinaSolo skips search for forced moves and for moves a rule set marks as obvious, and falls back to its fast policy when the turn's time is used up; Duelyst 1MC skips search when only one action is legal; Zhang & Buro trigger an extra search when a move later in the chosen turn sequence has fewer than 50 visits. No uncertainty- or game-condition-based triggers.

### Results

**Strength gain from search**

Zhang & Buro (vs Silverfish 3-ply expectimax, mirror matches, win % with stderr): DUCT-Sf 66.5/54.0/60.0 for Mech Mage/Hand Warlock/Face Hunter, combined 60.1 (2.0); with chance-node bucketing 76.0/71.5/69.5, combined 72.3 (1.8); learned rollout policy added on top 53.4/62.6/55.6, combined 57.2 (1.3) against the search without it (500 games per mirror, 10 s per move). Same nets without search: 54.6% vs Silverfish 1-turn, 18.8% vs Silverfish 3-turn. Swiechowski (vs plain MCTS, 500 games, fixed seats): first player 73.5% baseline mirror rose to 82.0% with the value net at 0.5 s (76.0% vs 70.6% at 1 s); the second player roughly doubled from 26.5% to about 47-56% depending on configuration (table partly garbled). Duelyst (vs starter AI, 1,000 games each): Random and 1-step Hillclimb below 50%, Rollout(1 random) below 50%, Rollout(7 random) and 1MC about 61-65%, Rollout(1 greedy) 68%, so a flat end-of-turn rollout matched MCTS. Loos: the search-free distilled net won 12% against its MCTS teacher.

**Exploitability probe**: None in any of these works.

**Deck specificity**

Strongly deck-tied in the learned parts: Zhang & Buro's buckets are chosen per deck and their policy nets are trained per mirror matchup and per maximum-mana band (20-23 outputs depending on matchup); Swiechowski's value nets were trained and evaluated on one matchup, one net per seat. Search itself is deck-agnostic. Deck choice mattered a lot in the Hearthstone competition: the 2019 and 2020 organizers noted winning user-deck agents used top meta decks, and user-deck win rates (64-80%) were far above premade-track rates (37-58% in 2019).

**Known failures**

(1) Opponent deck assumed known and opponent simulated on open-hand states (Zhang & Buro), so results overstate play under real hidden information. (2) Value and policy targets from cheating play: Swiechowski's value net trained on cheater-MCTS games, Zhang & Buro's nets on open-hand games; neither measured the effect. (3) Uniformly guessed hidden states give weak MCTS in Hearthstone, and ensembles of guesses help but not enough (Dockhorn); better priors fix most of it. (4) Opponent's turn not simulated in most agents (Duelyst authors: too inaccurate without a deck/hand model; multi-ply with beliefs unpromising), so they cannot plan defensive resource use across the opponent's turn. (5) Duelyst: very slow JSON state copies (13-16 s per action), an untuned exploration constant (C=10) likely let a flat rollout beat MCTS, and greedy rollouts chosen by visit count collapsed to 34%. (6) Distillation ceiling (Loos): imitation of an MCTS bot stalls at ~59% agreement and loses badly to the teacher; DAgger did not help. (7) Learned rollout policies cost 5-10x per rollout (Zhang & Buro). (8) Hearthstone competition: several 2020 bots disqualified for exceeding time limits, and the organizers judged the deck-playing meta stale.

### Fair Play

**Rng and seed isolation**

ToT is the only clear case: the agent picks seeds for ToSeededGameState and ApplyMove from its own generator (SakkirinaSolo uses a fixed SeededRandom(12345679) stream), independent of the live game's seed, and competition games use random seeds with mirrored pairs. Not discussed for the Hearthstone or Duelyst agents.

### Relevance

**Relevance to our setup**

These are the closest real-CCG systems, and they almost all search only their own turn with an end-of-turn evaluator. OPTCG counter and block decisions sit inside the opponent's turn, so the mirror image applies: search from the attack declaration to the end of the opponent's turn and score with the PPO value head at the start of Rocks's next turn. What to take: (1) Zhang & Buro's DUCT pattern, a fixed set of pre-sampled worlds that every candidate action is evaluated on, is common random numbers; use 16-32 seat-consistent Rust copies per counter decision and compare counter options (no counter, +1000, +2000, block with X) on the same worlds. (2) Their chance-node bucketing maps to stratified world sampling: bucket hidden cards by what changes the counter decision (opponent hand +power events or rest effects, presence of a trigger in Rocks's next life card) and sample 1-2 worlds per bucket so few worlds cover the outcome classes. (3) Dockhorn: meta-deck and co-occurrence priors for the opponent's hidden hand were nearly as good as the true state and uniform guesses were weak; our 'redraw from the exact decklist minus seen cards' is the best case when the list is known, and a leader-conditioned ladder prior is the fallback against a human whose list is unknown. (4) Swiechowski: truncating rollouts at a turn boundary with a value net gave +5-9 points as first player and roughly doubled the second player's win rate over plain MCTS; but they trained it on cheater games, which is the leak to avoid (train value targets only on seat-view data). (5) Loos: distilling an MCTS teacher hit a hard ceiling and DAgger did not lift it, so keep play-time search at the decisions where PPO fails instead of hoping distillation alone fixes counter timing. (6) SakkirinaSolo, the 2025 ToT winner, spends search only where rules do not decide the move and caps each move at 0.65 s, a working template for searching only counter/block decisions. (7) Duelyst: a flat rollout per action (Rollout 1 greedy, 68%) matched or beat MCTS, suggesting flat Monte Carlo over a handful of counter options is enough. Cost: 4 options x 32 worlds x ~10 policy calls is about 0.8 s with a 0.63 ms Python net, less with batching. The one thing to copy: Zhang & Buro's shared pre-sampled worlds, i.e. score every counter/block option on the same set of seat-consistent sampled worlds (rolled to the end of the opponent's turn, value head at the leaf), stratified by the hidden cards that matter for that fight.

### Not confirmed

- code_engine_availability
- hidden_card_sampling
- opponent_decklist_assumption
- policy_prior_use
- training_throughput_vs_search_tradeoff
- results_vs_humans_or_baselines
- evaluation_protocol_and_power
- hidden_info_leak_safeguards

<a id="item-7"></a>
## 7. Magic The Gathering determinized MCTS and learned deck belief

*Card-game search*

### Basic Info

**Name**

Magic: The Gathering determinized search: Ward & Cowling 2009 flat Monte Carlo card selection; Cowling, Ward & Powley 2012 ensemble-determinization MCTS; forge-mtgx (lborthwein) PIMC look-ahead over a learned policy/value with the PR #150 learned opponent-deck belief ('belief=deck', N11)

**Year and authors**

(1) Ward & Cowling, IEEE CIG 2009, Univ. of Bradford, peer reviewed (closed access; only the abstract was read). (2) Cowling, Ward & Powley, IEEE Trans. Computational Intelligence and AI in Games 2012 (vol. 4, doi 10.1109/TCIAIG.2012.2204883), Bradford/York, peer reviewed (accepted manuscript read in full). (3) forge-mtgx: a GitHub fork of Card-Forge/forge by one developer (Lukens Orthwein, lborthwein), Sept-Nov 2026. PR #150 opened and merged 2026-10-31. PR texts are written with Claude Code and reviewed by AI reviewers. Community work, not peer reviewed. The training and evaluation code lives in a private companion repo (lborthwein/mtgx), so most results cannot be checked.

**Game**

Magic: The Gathering. 2009/2012: a cut-down two-player game with only lands and vanilla creatures of one colour, the same fixed 40-card deck for both seats (17 lands, 23 creatures from 1/1(1) to 6/6(7)), and only attack, block and main-phase play decisions. forge-mtgx: full-rules Magic in the Forge Java engine, mostly cube draft (the 'mush' cube, about 540-545 cards), played live against humans on the author's site and in Forge-vs-Forge benches.

**Hidden information**

2012: the opponent's hand and both deck orders. The deck list is exactly known, because both seats use the same fixed list. forge-mtgx: the opponent's hand, the opponent's library contents (the deck list is NOT known; it is a cube-draft deck from a pool of about 540 cards) and our own library order below any known top. Face-down cards and remembered or revealed hand cards make up a partly known layer (InfoStates, knownHand).

**Sources**

https://eprints.whiterose.ac.uk/75050/1/EnsDetMagic.pdf (Cowling, Ward, Powley 2012, read in full); https://doi.org/10.1109/CIG.2009.5286501 and https://api.openalex.org/works/doi:10.1109/CIG.2009.5286501 (Ward & Cowling 2009, abstract only); https://github.com/lborthwein/forge-mtgx (GPL-3.0); https://github.com/lborthwein/forge-mtgx/pull/150 (body and full diff: DeckBeliefModel.java, LookaheadSearch.redrawOpponentsDeck); PRs #155, #157 (provenance gate); #101 (honest belief), #102 (co-draft prior defense), #105 (deck guessing), #125 (posterior, open), #188 (opponent belief worlds), #195 (deck-aware solver worlds), #248 (attack hold-back, knownHand), #245 (lethalBlock guard), #10/#14/#13/#23/#25/#27/#40/#44/#66/#69/#79/#100 (search design and reads); LookaheadSearch.java and RlSearch.java source headers on the default branch

### Search Method

**Search family**

2009: flat Monte Carlo over card-play choices, with random or rule-based rollouts (from the abstract). 2012: PIMC/determinization done as ensemble UCT. 40 independent UCT trees each get one determinization (lazy: a card draw is sampled the first time the tree reaches it and stays fixed), and root visit counts are summed across trees. forge-mtgx: PIMC/determinization with no tree ('one-step look-ahead over belief-sampled worlds, the mtgx PIMC recipe'). K worlds x B candidates are played out, the mean is taken, and the argmax wins if it passes a confidence gate. Alongside it run a forced-win line solver (ForcedWinSolver, OppMin determinized MIN, and oppBelief, an IS-MCTS-like fix) and turn-plan search (S-b).

**Search unit and horizon**

2012: the root is one decision (attackers, blockers or main-phase cards). UCT trees run to the end of the game, and leaves are scored by rollouts to game end (reward discounted 0.99 per turn). forge-mtgx: the unit is one decision of the searching seat: a contested priority action, a block declaration (blocks=1), an attack declaration (attacks=1) or the choice asks inside the action's resolution (S-t macros). Each candidate is played out to the start of turn now+horizon (default 2, so the opponent's reply turn is included). The leaf is Forge's static GameStateEvaluator or the RL policy's own observation-only value head v(o), read as P(win)=(v+1)/2 at the seat's first priority in the horizon turn. A terminal state scores 1/0/0.5.

**Hidden card sampling**

2012: uniform. Each determinization fixes a random order of each player's unseen cards, sampled lazily at draw nodes. An 'interesting ordering' filter spends at most 5% of the simulation budget at the root to find a deal where passing and the expert move give different rollout results; a leaf-level version (1%) was about as strong but up to 2x slower. 40 determinizations x 250 simulations per decision. More worlds beat deeper trees: the best was 20-100 worlds at 10k simulations, and 100-1000 simulations per world at 100k. forge-mtgx dealers, in order of history: (a) 'resample' reshuffled the opponent's REAL hand and library. This was a leak, removed from live play by PR #101. (b) Uniform over an observation-only pool: the cube or event pool, minus our deck, minus every opponent card we have seen, plus basics. Exact hidden counts. (c) A human-trained hand model behind a service (PR #27): conditional-Bernoulli hand draw with a uniform library. (d) A co-draft prior (PR #102): weights 1 + gain x max over shown cards of CubeCobra 'often drafted with' score squared, gain 20. (e) A linear posterior with PMI and popularity features (PR #125, open). On 1,175 held-out human positions its hit rate was 10.97% against 4.48% for uniform. (f) PR #150's learned deck model: masked-card prediction over deck multisets, h = MLP([mean a(S), log1p|S|]), p(c|S) = softmax(<h,u(c)> + b(c)), card vectors projected from oracle text. Given the card instances the opponent has shown this game (battlefield, graveyard, exile, command zone, their stack spells, visible hand cards), it draws the hidden cards one at a time and adds each to the context, so a world is a coherent deck (Doomsday makes Thassa's Oracle likelier). It draws exactly hand-hidden + library-hidden cards. It never redraws a kept (visible) hand card or the known library top, never draws a shown or repeated non-basic, leaves basics uncapped, and shuffles the draw, dealing hand first. (g) The colour-identity DeckBelief (PR #195): a 1-3 colour set consistent with the shown colours, a 0.425 land share, and hand weights x0.35 for cards the opponent declined to cast with open mana (likelihood weighting by observed choices). Worlds per decision: K=8 by default, 16 in the counter defense, and deckWorlds=N only when the opponent holds a hidden card and an untapped mana source.

**Strategy fusion and fixes**

2012: discussed (Frank & Basin strategy fusion and non-locality, Russell & Norvig's 'averaging over clairvoyance'), not measured, no fix beyond averaging many worlds. forge-mtgx PR #188 names it directly: OppMin took its MIN inside each of our worlds, so the opponent 'knows our hand and library order'. Fix oppBelief=K: K opponent worlds are re-dealt from our opponent-unseen cards, and the opponent's candidate replies are information-set policies (from names and public context, never card ids), scored by mean over its worlds. Unit scenario: the determinized MIN valued holding an enabler to end step at 0.625 and casting it in the main phase at 0.25; with belief, 0.5625 vs 0.50, about halving the over-credit. Leak tests: permuting our unseen cards gave identical opponent worlds, and 48/48 identical picks. On 72 owner rows: 15 vs 14 solved (+3/-2), within the intervals, at +29% cost. Known remaining fusion: our own line is still chosen knowing our hand, and the deck list is assumed known inside oppBelief.

**Pimc property measurements**

Not measured in any source. Cowling et al. 2012 argue qualitatively that Magic has high leaf correlation (games are rarely decided by one late move) and disambiguation that grows slowly as cards are played. forge-mtgx reports no leaf-correlation, bias or disambiguation numbers.

**Opponent model in search**

2012: inside each determinized tree both seats are UCT nodes (each sees the sampled state). Rollouts use the 'reduced rules' stochastic player for both seats. forge-mtgx K8 and S-c: Forge's rule-based AI plays the opponent seat in every play-out (a fixed heuristic, not the learned policy). Our seat is Forge AI (playout=forge) or the RL policy itself (playout=policy, greedy or sampled). The solver uses a determinized MIN (OppMin) with response budgets, or the opponent-belief replies of PR #188. The attack and lethal checks also use Forge AI for the human.

**Chance nodes**

2012: lazy determinization (sample at first visit, then fixed). The 'all possible deals' alternative, with chance nodes weighted by card-type counts, was much weaker (23% vs expert). forge-mtgx: no chance nodes. Each world fixes the opponent's hidden hand and library and our library order, and each play-out runs on a per-thread seeded random stream. The same world and the same stream are used for every candidate.

**Depth and leaf evaluation**

2012: rollouts to game end. The stochastic reduced-rules rollout policy beat the deterministic expert-rules rollout policy by about 10 points in most settings (Table II: 47% vs 31% at 40 trees vs expert), and uniform-random rollouts were very weak. forge-mtgx: depth is horizon 2 turns, maxSteps 5000, plus 400 extra steps to reach the value leaf. Leaves: static evaluator, or the value head v(o). A first learned outcome leaf ('C5', K=1) scored 55.5% vs Forge Default against 59.4% for the static leaf, -3.9 pp [-8.9, +1.0], not resolved. Which depth helped was not reported.

**Action factoring for multiselect**

2012: binary decision trees. Choosing a subset of hand cards is split into play/don't-play decisions per card (descending mana cost order), so the statistics of partial decisions build up separately. It was among the strongest enhancements, 3x faster (0.23 s vs 0.75 s), and the only one that kept improving at 100k simulations (BT alone 52.0% vs expert). Dominated-move pruning removes any play that is a strict subset of another legal play. Attacks and blocks were not binarized (proposed as future work). forge-mtgx: whole declarations as candidates, not factored. Blocks: the policy's declaration, its sampled ones, no blocks, Forge AI's (blockTop 1-8, blockSamples 0-64). Attack hold-back (PR #248): the policy's declaration, that declaration minus each one attacker (up to 4, highest power first), and no attacks; it never adds an attacker. Priority: the policy's choice first, then other menu entries by prior up to breadth 4; X variants pooled; target variants; S-t macro candidates fix one in-resolution choice answer (choiceAlts 2, choiceCap 10).

**Sample sharing and variance reduction**

2012: no common random numbers across candidates (each tree is its own world). Experiments used 50-100 pre-generated 'unbiased' deck orderings shared by both arms, played twice with seats swapped. forge-mtgx: every candidate shares the same K sampled worlds and the same play-out random stream (common random numbers), so comparisons are paired differences against the default. The gates are a paired z-test (departZ) and an optional median paired difference > 0. More worlds: 16 vs fewer worlds in the defense gave +0.034 on the bank. Where extra worlds stop helping was not measured. Under the deck belief, the solver's verification used up the budget and left the paired search 0 worlds (PR #195, fixed by capMs).

**Search regularization to blueprint**

forge-mtgx uses a deviation threshold, not a KL penalty. The default candidate is the policy's own greedy choice (or Forge AI's in K8). A departure needs its mean paired difference over K worlds to exceed departZ standard errors (1.645 in the S1 specs), plus an optional margin. departMedian (off|shadow|on) also requires the median paired difference > 0, because no-ops give a few large outliers (Manamorphose [-10,575,-10,136,483,...]). Class guards keep the search from preferring evaluator artefacts: deadEtb, zeroX, crewNoop, deadPump, deadAltCost, deadFaceUp, ownHarm, and lethalBlock, which refuses a block declaration that an engine-witnessed single-ability line by the attacker makes lethal. Also maxDeparturesPerTurn 12, sameDepartures 2, and a wall budget that falls back to the policy. departZ was introduced for noise departures (discards at paired t 0.6-1.35).

### Net Integration

**Policy prior use**

forge-mtgx S1/S-c: the policy's probabilities (SCORE) order and prune the candidate set: the default first, then by prior up to breadth B=4. The policy plays our seat in play-outs (playout=policy). Its prior ranks the macro alternatives. An optional confidence filter choiceMaxProb skips choice asks where the policy's top prior is high, but the authors found the policy confidently wrong (Woodfall Primus over Craterhoof for Natural Order at prior 1.0), so the default 1.0 searches every ask with an alternative. A 17Lands human policy prior can add human-likely extras (priorExtra). 2009/2012: no learned prior; rule-based players are used for rollouts, and their decisions in some ablations.

**Cheap search tricks**

forge-mtgx: threaded play-outs (auto threads = min(K x B, cores, 8)) with fully independent copies; exact identical-position dedup; reuse of worlds across decisions (off live, because it can carry real card ids); a per-decision wall budget (live 8 s; past it, the policy's or Forge's answer); a per-game CPU cap; precomputed card-affordance caches (cold-JVM defense calls cut from 8-11 s to 0.5-1.9 s); one batched v(o) pass for choice scoring; skipping the leaf call when over budget. 2012: binary trees cut CPU per move about 3x, and searching for interesting deals at the root costs nothing extra.

### Cost and Scale

**Laptop feasibility**

2012: yes. It ran about 1 CPU-second per decision on 2008 server hardware, single-threaded. forge-mtgx: K8 and S-c fit an 8 s per-decision budget on a desktop JVM with 4-8 threads, and the EI ranker was rehearsed on a laptop. The deck model is a small MLP over fixed card vectors and costs microseconds per world (beliefCreateNanos is tracked). On the owner's setup (Rust copies of about 7 us, Python net at about 0.63 ms per call), a K8 x B4 x 2-turn play-out search is affordable only if play-outs use a cheap policy or batched net calls; done only at counter and block decisions, it fits easily.

### Selective Search

**Which decisions and trigger**

2012: every decision (attack, block, main phase) is searched. forge-mtgx: only some. (1) Priority asks that are contested (at least 2 candidates, empty stack unless stack=1), after the policy's greedy decision. (2) Block declarations with blocks=1. (3) Attack declarations with attacks=1, only when the policy declares at least one attacker (3 times in a 23-turn game). (4) The counter defense, only when the opponent's spell is on the stack and we hold a castable counter. It counters when P(their forced win) drops by at least 0.25 if countered, holds when a bigger threat is likely to come, and otherwise abstains. It fired in 3 of 49 do-no-harm games. (5) More belief worlds (deckWorlds) only when the opponent holds a hidden card and an untapped mana source. (6) choiceMaxProb, a policy-uncertainty trigger, left off. The early combat search departed less than once per game, -0.2 pp [-3.4, +3.3].

### Results

**Results vs humans or baselines**

2012: the expert rules player won 42.1% (48/114) against 7 strong human players and 63.7% (±0.94%, 10,000 games) against the reduced-rules player. The best MCTS was slightly above 50% against the expert rules player, so it is roughly level with strong humans by proxy only; MCTS was not tested against humans. forge-mtgx: the look-ahead was made the default Forge opponent on the author's live site (PR #17) and the policy-search seat runs live against humans. The bench yardstick is the paired win rate vs Forge Default (e.g. a K=1 look-ahead at 57.0%). No human-facing win rates were published.

**Evaluation protocol and power**

2012: 100-game round robins over 50 fixed 'unbiased' deck orderings, alternating seats; 95% CIs; combination study with 100 replications and multiway ANOVA. Differences of about 3 points were resolved only with many replications. forge-mtgx: predeclared reads with hashed preregistrations, paired units (same seeds, mirrored seats), Wilson or bootstrap 95% intervals, identity gates (keys off must give byte-identical games), and do-no-harm reads. Many reads were too small: PR #195's deck-belief do-no-harm had n=12 ('supports no claim'), and the combat search's ±3.4 pp interval at about 190 games/arm could not resolve small gains.

**Deck specificity**

2012: one fixed deck for both seats, with search and rollout heuristics tuned to it. forge-mtgx: the search is deck-agnostic over the cube, and the deck model is pool-wide. PR #155 adds a per-deck gate: the export lists the deck keys it was held out from, and a game against an unlisted registered deck is refused (sticky, JVM-wide, voids the game). On the counter bank, deck knowledge mattered more than any search setting (uniform 0.477 vs real deck 0.703).

**Known failures**

(1) Hidden-info leaks, each found by audit and fixed with tests. Look-ahead worlds reshuffled the opponent's REAL hand and library; the solver verified lines in worlds from the real remainder; fallbacks dropped back to real cards; Forge AI routines read hidden cards (fixed in PR #101). A random-order library move gave ordered names (PR #170). The live tracker kept a same-name card after an unknown copy left the hand (PR #248). (2) A rule-based opponent model in play-outs misses lethal replies. The block search departed to 'no block' at 8 life because no play-out had the human pay Polukranos's Monstrosity X; the fix is an engine-witnessed lethalBlock guard (PR #245). Attack search held back a flier only on a 2-life difference because Forge AI never found the Kolaghan dash crack-back (PR #248). (3) Noise departures (paired t 0.6-1.35) led to departZ. (4) No-op departures (Crew, Manamorphose) made of a few outlier worlds led to departMedian and crewNoop. (5) Static-evaluator artefacts (Portable Hole scored at 50+30 x MV) led to deadEtb and zeroX. (6) Uniform deck worlds never contain the combo piece, so the AI never sees the threat; the fix is deck priors. (7) The policy is confidently wrong at prior 1.0, so confidence-gated search would skip it. (8) Determinized MIN opponent omniscience (strategy fusion) led to oppBelief. (9) Budget starvation: the solver used about 6.3 of 8 s, leaving the paired search 0 worlds, fixed with capMs. 2012: more simulations without binary trees made play weaker (37.3% at 100k vs 43.9% at 10k), which the authors blame on large branching that chases arbitrary lines.

### Fair Play

**Hidden info leak safeguards**

forge-mtgx: (a) An observation-only pool, with no fallback to real cards, and live play has no switch to turn honest belief off. (b) HonestBeliefTest: no world, fallback, solver redraw or hide-or-sample holds a real hidden card. (c) Invariance tests: 'Deck worlds are the same whatever the opponent's real hidden cards are', swapping the hidden hand and library gives identical worlds, and permuting our unseen cards leaves the opponent's worlds identical. (d) Shown cards come only from canBeShownTo(seat) instances, and copied spells and tokens are excluded. (e) Deck-model provenance: sha256-pinned exports, a 'mix' bank label must be null, a lineage holdout at Jaccard <= 0.5 against every faced bank (0 of 3,391 faced decks have a near copy in training; median nearest 0.25, max 0.485), live humans excluded, and the per-deck gate. (f) fairNaming: Forge AI names cards only from seen ones. (g) InfoStates/knownHand keep a hand card only through continuous observable identity and forget when unsure. (h) Lethal witnesses replace unseen cards with neutral placeholders. 2012: none needed (the deck is known, and determinization is by design).

**Rng and seed isolation**

forge-mtgx: every copy draws from a per-thread stream (MyRandom.setThreadRandom), with per-thread AI caches and scoped id counters (IdScope). The live game's RNG and caches are never advanced. A decision is a pure function of (seed, decision index, position) and does not depend on thread scheduling. Seeds come from a per-arm seedSalt and per decision/line. Cheat shuffle is off. Gates check bit-identical traces across hosts and runs. A GameCopier bug where copied tokens kept the live game's targets (a play-out moved a live library card) was found by shadow-vs-null digests and fixed.

### Relevance

**Relevance to our setup**

Closest real-TCG match to the owner's plan. forge-mtgx does what Rocks needs: seeded seat copies with hidden cards redrawn, K worlds with common random numbers, a learned policy as the default and the prior, a value-head leaf, search at only a few decision types (blocks, attacks, counter responses), and leak tests. Things to borrow for counter and block decisions: (1) The paired departZ gate. Keep the PPO policy's choice unless a candidate beats it by more than 1.645 paired standard errors over the same worlds, and add the median > 0 check, so noisy few-world search cannot override a good policy. (2) The counter-defense rule from PR #102 maps directly onto the owner's counter-timing losses. Compare P(the opponent wins by their next turns) with and without spending the counter, spend only if the gap is at least a threshold, and hold if a bigger hit is likely later (spending counters at 4-5 life while short about 2,000 power on the final hit is exactly the 'hold' case). (3) The lethal-witness guard (PR #245). The simulated attacker must be able to find its lethal pump; if the play-out policy cannot, check one-step lethal lines explicitly before letting search refuse a block or counter. (4) Leak tests of the form 'worlds are identical whatever the real hidden cards are' (permute the real deck order and hidden hand, assert identical search output), run in CI. (5) Deck belief. The owner redraws from both decklists, which assumes the opponent's list is known. Against humans that is a leak or a wrong assumption. forge-mtgx shows deck knowledge moved a counter bank from 0.477 (uniform) to 0.595 (prior) and 0.703 (true list). For OPTCG a leader-conditioned meta-deck prior updated by revealed cards (PR #150's autoregressive draw with exact counts, shown cards never redrawn) is the honest analogue. From Cowling 2012, take three things: binary per-card yes/no factoring for subset choices (which counters to commit), more worlds over deeper search, and slightly stochastic play-out policies rather than greedy ones. Caution: forge-mtgx's own combat search alone gave no measurable gain (-0.2 pp), and its strength numbers are unverified and mostly private.

### Not confirmed

- code_engine_availability
- opponent_decklist_assumption
- opponent_observation_in_simulation
- value_net_use
- search_for_training_targets
- training_throughput_vs_search_tradeoff
- compute_per_decision
- training_compute
- strength_gain_from_search
- exploitability_probe

<a id="item-8"></a>
## 8. Choosing when to search

*Selective search*

### Basic Info

**Name**

Choosing when to search: When to Plan (Labiosa & Hanna, RLJ 2026), a learned meta-policy that picks between a fast reactive policy and a depth-capped planner; plus evidence on search triggers (policy uncertainty, top-k margin or instability, game phase and game condition) from Pluribus/Libratus, SPARTA, MCTS time management (Baier & Winands; DS-MCTS), KataGo playout cap randomization and forge-mtgx (Magic)

**Year and authors**

When to Plan: Adam Labiosa and Josiah P. Hanna, University of Wisconsin-Madison. Reinforcement Learning Journal vol. 7 (RLC 2026, Montreal, 15-17 Aug 2026), peer reviewed; arXiv 2607.16421 v2 (6 Oct 2026). Supporting evidence: Brown & Sandholm, Science 2019 (Pluribus, peer reviewed); Lerer et al., AAAI 2020 (SPARTA, peer reviewed); Baier & Winands, IEEE TCIAIG 2016 (peer reviewed); Lan et al., AAAI 2021 (DS-MCTS, peer reviewed); Wu 2019 KataGo (arXiv preprint); forge-mtgx 2026 (single-developer GitHub community work, not peer reviewed).

**Game**

When to Plan: not a game. Five single-agent goal-reaching tasks: Box Push (6x6 Sokoban-like, 3 boxes, irreversible mistakes), MiniGrid DoorKey, Fetch (7-DOF arm with obstacles, image input), Maze (image input, 5 start/goal pairs per layout) and continuous Navigation. Trigger evidence comes from no-limit hold'em (Libratus 2-player, Pluribus 6-player), Hanabi (SPARTA), Go/NoGo and other board games (MCTS time management), and Magic: The Gathering (forge-mtgx).

**Hidden information**

When to Plan: none. The environments are fully observed and the planner gets an exact world model. Out-of-distribution tasks exist only for the reactive policy: 20 tasks, half of them unseen in its behavior-cloning data. Imperfect-information trigger evidence: poker hole cards (Pluribus/Libratus), the player's own hand in Hanabi (SPARTA's belief range is the trigger), and opponent hand and deck in Magic (forge-mtgx).

**Sources**

https://arxiv.org/pdf/2607.16421 (When to Plan, full text read); https://rlj.cs.umass.edu/2026/papers/Paper94.html (RLJ listing; no code linked); https://noambrown.com/papers/19-Science-Superhuman_Supp.pdf (Pluribus supplement, trigger text read); https://arxiv.org/pdf/1912.02318 (SPARTA, read the UCB pruning, deviation threshold and maxRange passages); https://dke.maastrichtuniversity.nl/m.winands/documents/time_management_for_monte_carlo_tree_search.pdf (Baier & Winands, strategy definitions and conclusions read); https://arxiv.org/abs/2012.07910 (DS-MCTS, abstract); https://arxiv.org/pdf/1902.10565 (KataGo, playout cap randomization section read); https://arxiv.org/abs/2509.03581 (Paglieri et al., LLM 'Learning When to Plan', abstract); https://arxiv.org/abs/2607.26946 (Go belief-head uncertainty gating, abstract only); https://github.com/lborthwein/forge-mtgx (RlSearch.java choiceMaxProb comment; PRs #14, #69, #100, #102, #195, #248)

### Search Method

**Search family**

When to Plan: A* planners with a capped search depth, plus a lattice A* over a discretized Euclidean state for Fetch and Navigation. A planning option returns a k-step plan that is executed open-loop. The meta-policy is not a search: it is a PPO policy over options {reactive, plan-short, plan-medium, plan-long}. Supporting systems: CFR subgame solving (Pluribus/Libratus), Monte Carlo rollouts over a belief (SPARTA, forge-mtgx PIMC), and MCTS (time management, DS-MCTS, KataGo).

**Search unit and horizon**

When to Plan: horizons of 15%, 30% and 50% of the task horizon (short, medium, long). The plan is executed to completion, with no interruption, before the next meta-decision. A reactive option is one environment step. The meta-decision recurs after every option ends. Leaves are not scored: A* reaches a goal or the depth cap.

**Hidden card sampling**

Not applicable to When to Plan. Selective-search evidence that depends on beliefs: SPARTA's retrospective multi-agent search runs only when the set of the other agent's possible action-observation histories ('range') is at most maxRange; with maxRange=10,000, search is possible on 86.0% of two-player Hanabi timesteps (worst case about 10 million). forge-mtgx adds more belief worlds (deckWorlds=N) only when the opponent holds a hidden hand card and an untapped mana source, and otherwise uses the default K.

**Opponent decklist assumption**

Not applicable (single-agent tasks). For card games, see the forge-mtgx item: the trigger and deck belief interact, because uniform deck worlds never contain the threat, so a counter decision looks safe and would not be flagged by a value-gap trigger.

**Strategy fusion and fixes**

Not applicable to When to Plan (fully observed, single agent, exact model). One related point: plans are executed open-loop, so the meta-policy pays for commitment. Under action noise it moved away from long plans (long planning fell from about 20% to 5% of options as noise went from 0 to 0.1), the planning analogue of over-committing to a sampled future.

**Pimc property measurements**: Not applicable; none measured in any of these sources.

**Opponent model in search**

Not applicable to When to Plan. In the supporting systems: Pluribus uses blueprint continuation strategies at depth-limited leaves; SPARTA uses the fixed blueprint for all other agents; forge-mtgx uses Forge's rule-based AI as the opponent in play-outs.

**Opponent observation in simulation**: Not applicable to When to Plan (single agent).

**Chance nodes**

When to Plan: transitions are deterministic for A* planning. Experiments with action noise (epsilon 0.1-0.3) change the real environment, but the planner still plans as if deterministic.

**Depth and leaf evaluation**

When to Plan: depth is the decision variable. Planning cost is c_p(k) = -alpha*k with alpha = 0.5 per depth step by default, and each executed action costs -1. The meta-policy learned WHEN to plan but not HOW LONG: as alpha rose (0.1 to 5), it cut planning frequency evenly and kept the short/medium/long mix roughly constant. In Box Push, short plans were far worse than medium (-306.1 vs -44.7), because short search cannot find the long sequences required.

**Action factoring for multiselect**

Not applicable to When to Plan. For card games, a trigger can be defined per decision type (forge-mtgx searches block declarations, attack declarations and counter responses through separate switches).

**Sample sharing and variance reduction**

Not applicable to When to Plan. Related trigger-like budget savers: SPARTA's UCB-style pruning stops rollouts for an action whose mean is more than 2 SD below the best after at least 100 rollouts. Combined with the deviation threshold, this cut rollouts per timestep by 10x. Baier & Winands' STOP ends a search once the second-most-visited move cannot catch up in the expected remaining simulations.

**Search regularization to blueprint**

When to Plan has no regularization; the reactive action is simply one option. Gates that keep search from overriding the policy, which also serve as triggers: SPARTA plays the blueprint unless the searched action's value beats it by more than 0.05. forge-mtgx departs from the policy's choice only past a paired z of 1.645 over the K worlds. Pluribus plays the blueprint on the first betting round unless off-tree action forces search.

### Net Integration

**Policy prior use**

When to Plan: the reactive policy is an ensemble of M=4 networks pretrained by behavior cloning on planner trajectories from in-distribution tasks. It supplies the reactive action and the uncertainty score that the meta-policy observes. The planner does not use it as a prior.

**Value net use**

When to Plan: none in the planner. The meta-policy's own PPO critic is trained on the time-to-goal return (option costs). No value net judges whether to plan. The trigger signal is ensemble disagreement: summed per-dimension variance of action means for continuous control, entropy of the averaged distribution for discrete actions.

**Search for training targets**

When to Plan joint training: every state-action pair produced by a planning option goes into a replay buffer, and all ensemble members are re-trained by behavior cloning on it after each meta-rollout (an expert-iteration-like loop, restricted to Box Push, DoorKey and Maze because of compute). This creates a curriculum: planning is called in out-of-distribution states, which yields both the best immediate return and the reactive policy's training data. Uncertainty then falls, and the meta-policy converges to fully reactive control. KataGo's playout cap randomization is the training-time analogue: on a random 25% of turns a full search (cap 600 nodes, annealed to 1000) runs and only those turns are recorded as policy targets; other turns use a fast search (100, later 200) to generate more games for value training. The run without it reached 1242 Elo after about 2 days of self-play, and an estimated 1.37x more training time to reach the main run's Elo.

**Cheap search tricks**

When to Plan: a cheap trigger (one ensemble forward pass gives the action and the uncertainty, so the meta-observation needs no search); a 4-step observation history; three fixed horizons. Supporting tricks: STOP early termination, DS-MCTS learned early stopping (about 2.5x speedup in NoGo at a similar win rate), SPARTA UCB pruning (10x fewer rollouts), and KataGo playout caps.

**Training throughput vs search tradeoff**

When to Plan optimizes this trade-off directly at play time, with plan time priced as alpha x depth against time to goal. As alpha grows the meta-policy plans less, and in some cases reactive control with suboptimal out-of-distribution actions beat planning because it saved time. KataGo's training-time evidence: mixing a few full searches with many fast ones beat every fixed playout count tested (100, 150, 200, 250, 600), so most turns should not get full search when training throughput matters.

### Cost and Scale

**Laptop feasibility**

Yes, for the trigger itself. An uncertainty trigger needs only the policy's own output (entropy, top-2 margin or ensemble variance) and a few scalars. For the owner's setup that is zero extra net calls for entropy or margin from the existing PPO head, or M extra calls (about 0.63 ms each) for a small ensemble. A learned meta-policy is a tiny PPO problem on top. Search then runs only at the gated counter and block decisions, so the Rust world copies (about 7 us) and the net calls inside play-outs are spent where they matter.

### Results

**Results vs humans or baselines**

When to Plan: baselines were fixed always-react and always-plan (short, medium, long) strategies only, with no comparison to hand-built threshold rules on the uncertainty score. Pluribus, which uses the phase and off-tree trigger, beat elite human professionals in 6-player no-limit hold'em. Baier & Winands' STOP with EXP-STONES raised Orego's win rate against GNU Go from 35.3% (ERICA-BASELINE) to 39.1% at 30 s sudden death in 13x13 Go.

**Evaluation protocol and power**

When to Plan: 30 independent seeds, 300 deterministic evaluation episodes per seed, 95% bootstrap CIs, fixed hyperparameters across ablations. The intervals are tight (often ±0.1-4) because the tasks are deterministic or low-noise. forge-mtgx triggered-search reads were often underpowered (e.g. ±3.4 pp intervals; n=12 do-no-harm runs).

**Deck specificity**

Not applicable to When to Plan. The meta-policy is trained per environment (one per task suite) and must be retrained or re-adapted when the reactive policy changes, though joint training shows it tracks an improving policy. The authors leave a worsening policy (e.g. catastrophic forgetting) as an open question.

**Known failures**

(1) The meta-policy learns when but not how long to plan: the horizon mix stays fixed as plan cost changes. (2) It needs a good uncertainty signal. Without it, Box Push return fell from -24.3 to -73.9 and Fetch from -12.2 to -16.1. In three tasks history plus distance acted as a weaker stand-in. (3) It assumes a perfect world model, single-agent static settings, open-loop plans that cannot be interrupted, and hand-designed meta-features. (4) Only an improving reactive policy was tested, not a worsening one. (5) In games, confidence gating misses confidently wrong policy choices (forge-mtgx: prior 1.0 on the wrong pick), and value-gap triggers miss threats the belief does not contain (uniform deck worlds never hold the combo piece). (6) A trigger tied to a decision type can fire too rarely to matter (forge-mtgx combat search: less than 1 departure per game, no measurable gain). (7) Triggered search inherits the play-out opponent's blind spots (forge-mtgx block search at 8 life missed a lethal pump the human could afford).

### Fair Play

**Hidden info leak safeguards**

Not applicable to When to Plan. Leak note for card games: the trigger itself must use only the seat's own observation. A trigger computed from the true state (e.g. 'opponent actually holds a counter') would leak hidden information even if the search is honest. forge-mtgx's deckWorlds trigger uses only public facts (a hidden hand card exists, an untapped source exists).

**Rng and seed isolation**

Not applicable to When to Plan (exact simulator, no hidden state). For the owner's setup, the random draws behind a gated search must come from the seat-copy seed, not the live game's stream. Otherwise deciding whether to search, which changes how many random draws happen, would shift the live RNG and the real deck order (forge-mtgx avoids this with per-thread search streams that never advance the live RNG).

### Relevance

**Relevance to our setup**

This directly answers when Rocks should search. The owner's losses are at a narrow decision type (counter commitment when hit at 4-5 life, short about 2,000 power on the final hit), and search costs Rust world copies plus about 0.63 ms net calls. So gate search the way forge-mtgx gates its counter defense and attack search, by game condition and decision type, rather than with a learned meta-policy at first. Trigger: the opponent declares an attack, Rocks can counter or block, and life is at or below about 5, or the attack is potentially lethal under a public upper bound. Add a margin trigger from the PPO head (top-2 probability gap or entropy over counter-subset choices) for the remaining cases. Do not rely on policy confidence alone (forge-mtgx's prior-1.0 mistakes). Inside the gate, keep the policy's choice unless the searched alternative wins by a paired z above about 1.645 over common-random-number worlds (forge-mtgx departZ, SPARTA's 0.05 threshold), and stop rollouts early for clearly worse candidates (SPARTA pruning, Baier & Winands STOP). The one thing to copy from When to Plan: log, for every gated decision, the policy's uncertainty together with whether search departed and whether the departure helped. With that data, a small meta-policy or a tuned threshold can later learn when search pays. Its joint-training result (behavior cloning on planner outputs makes the policy confident and the planner unneeded) predicts that distilling searched counter and block decisions into the PPO policy should shrink how often the trigger fires over time. For training-time search, KataGo's 25% full / 75% fast split is the evidence that only a fraction of decisions should get full search when games per hour are scarce (about 2,000 per hour on the Unity sim).

### Not confirmed

- code_engine_availability
- compute_per_decision
- training_compute
- which_decisions_and_trigger
- strength_gain_from_search
- exploitability_probe

<a id="item-9"></a>
## 9. Gumbel AlphaZero and cheap-search tools

*Cheap search*

### Basic Info

**Name**

Gumbel AlphaZero / Gumbel MuZero (Danihelka et al., 'Policy improvement by planning with Gumbel', ICLR 2022) and the cheap-search toolset around it: MCTS as regularized policy optimization (Grill et al., ICML 2020), Stochastic MuZero for chance nodes (Antonoglou et al., ICLR 2022), the mctx (DeepMind, JAX) and LightZero (OpenDILab, PyTorch + C++) libraries, MiniZero's low-simulation comparison (IEEE ToG), Hamrick et al. 2021 on how deep search must be; plus the systems that combine Gumbel search with sampled hidden worlds: Gumbel IS-MCTS (Li & Wellman, IJCAI 2024), MAPLE (Li, Guei, Wu & Wu 2026) and the 5th-place Kaggle Pokemon TCG 2026 entry Petit Canard

**Year and authors**

Gumbel: Ivo Danihelka, Arthur Guez, Julian Schrittwieser, David Silver (DeepMind), ICLR 2022 poster/spotlight, peer reviewed (OpenReview bERaNdoegnO; no arXiv version). Grill: Jean-Bastien Grill, Florent Altche, Yunhao Tang, Thomas Hubert, Michal Valko, Ioannis Antonoglou, Remi Munos (DeepMind), ICML 2020, peer reviewed (arXiv 2007.12509). Stochastic MuZero: Ioannis Antonoglou, Julian Schrittwieser, Sherjil Ozair, Thomas Hubert, David Silver, ICLR 2022 spotlight, peer reviewed. mctx: DeepMind open-source library (cited as the DeepMind JAX Ecosystem, 2020), latest tag v0.0.71 on 15 Jun 2026. LightZero: Niu et al., OpenDILab / Shanghai AI Lab, NeurIPS 2023 Datasets and Benchmarks spotlight (arXiv 2310.08348); repo tag v0.2.0 (9 Apr 2025), still pushed Nov 2026. MiniZero: Ti-Rong Wu et al., Academia Sinica / NYCU, IEEE Transactions on Games, peer reviewed (arXiv 2310.11305). Hamrick et al. (DeepMind), ICLR 2021, peer reviewed. Gumbel IS-MCTS: Zun Li (Google DeepMind) and Michael P. Wellman (U. Michigan), IJCAI 2024 main track pp. 148-156, peer reviewed (arXiv 2405.00243). MAPLE: Qian-Rong Li, Hung Guei, I-Chen Wu, Ti-Rong Wu, arXiv 2605.24139 (IEEE CoG 2026 per the project outline). Petit Canard: community Kaggle write-up, not peer reviewed.

**Game**

Gumbel: Go 9x9 and 19x19, chess (Gumbel AlphaZero), Atari (ms_pacman, beam_rider in the main text). Grill: Atari (Ms Pacman plus four other games) and DeepMind Control Cheetah Run with discretized actions. Stochastic MuZero: 2048, backgammon (single games, no doubling cube), Go 9x9 and 19x19. MiniZero: Go 9x9, Othello 8x8, 57 Atari games. Gumbel IS-MCTS: Deal-or-No-Deal alternating-offer bargaining, Barg(10,0,1) and Barg(30,0.125,0.935). MAPLE: 9x9 Phantom Go and 11x11 Dark Hex. Petit Canard: Pokemon TCG (Kaggle cabt engine).

**Sources**

https://object.cloud.sdsc.edu/v1/AUTH_da4962d3368042ac8337e2dfdd3e7bf3/ml-papers-txt/ICLR/2022/policy_improvement_by_planning_with_gumbel__15d5fc26.txt (Gumbel paper full text; OpenReview PDF https://openreview.net/pdf?id=bERaNdoegnO blocked by a browser check); https://arxiv.org/pdf/2007.12509 (Grill et al., full text read); https://object.cloud.sdsc.edu/v1/AUTH_da4962d3368042ac8337e2dfdd3e7bf3/ml-papers-txt/ICLR/2022/planning_in_stochastic_environments_with_a_learned_model__e7378725.txt (Stochastic MuZero full text); https://github.com/google-deepmind/mctx (README plus mctx/__init__.py, _src/policies.py, _src/qtransforms.py, _src/search.py read via the GitHub API); https://github.com/opendilab/LightZero (README, lzero/policy/gumbel_alphazero.py, lzero/mcts/ptree/ptree_az.py); https://arxiv.org/html/2310.11305v3 and https://github.com/rlglab/minizero (MiniZero); https://object.cloud.sdsc.edu/v1/AUTH_da4962d3368042ac8337e2dfdd3e7bf3/ml-papers-txt/ICLR/2021/on_the_role_of_planning_in_modelbased_deep_reinforcement_learning__cf9a6602.txt (Hamrick et al.); https://arxiv.org/pdf/2405.00243 and https://www.ijcai.org/proceedings/2024/17 (Gumbel IS-MCTS, full text incl. appendix tables); https://arxiv.org/pdf/2605.24139 (MAPLE, full text); https://arxiv.org/abs/2104.06303 (Sampled MuZero abstract); https://arxiv.org/abs/2104.06159 (Muesli abstract); https://github.com/WillWroble/MageZero/issues/4 (MTG AlphaZero-style project: search-semantics checklist before trying Gumbel); https://github.com/fmssn/mtg-ml/pull/10 (seen only as a search-result title 'Own-turn search (Gumbel AlphaZero) to crack multi-step combos'; now HTTP 404); Petit Canard details come from the sibling result file Kaggle_Pokemon_TCG_AI_Battle_Challenge_2026.json (writeup https://www.kaggle.com/competitions/pokemon-tcg-ai-battle-challenge-strategy/writeups/new-writeup-1787069823045, which did not render for me)

### Search Method

**Search unit and horizon**

One decision at the root; the tree grows as deep as the simulation budget allows. Leaves are scored by the value head (AlphaZero) or by the learned model's value (MuZero), never by full rollouts. With n = 2 the search is effectively a one-ply look at two prior-sampled actions scored by the value net, and Gumbel still improves the policy at that budget. Hamrick et al.: tree depth 2 recovered reasonable performance even in Sokoban and 9x9 Go. Exploration with pUCT below the root (D_UCT > 1) mattered only in Go (and in Hex per Anthony et al.). In card-game ports (Gumbel IS-MCTS, Petit Canard) the horizon is likewise one action plus whatever depth n reaches, with opponent nodes inside the tree.

**Pimc property measurements**: None measured in any of these sources.

**Chance nodes**

Stochastic MuZero factors each step into a deterministic afterstate (state + action) and a chance transition to one of M = 32 learned codes (a VQ-VAE-like encoder with a fixed one-hot codebook). Chance nodes are expanded with the predicted code distribution and an afterstate Q head. In selection a code is picked quasi-randomly (argmax over Pr(c|as) divided by visits, following Ozair et al.). Decision nodes use pUCT. In backgammon the learned codes concentrated on 21 outcomes, the number of distinct two-dice rolls. In Go the codes collapsed to one. An AlphaZero comparator with the true chance distribution needed a learned Q value at chance nodes to perform well. mctx stochastic_muzero_policy implements this with a separate chance_recurrent_fn and pads the action dimension with chance outcomes. It uses PUCT, not Gumbel. Gumbel IS-MCTS simply samples chance along each simulation. With an exact seeded engine, no learned chance model is needed: draws are resolved inside each sampled world.

**Depth and leaf evaluation**

Value net at leaves throughout. Gumbel: MuZero failed to learn 9x9 Go with 16 or fewer simulations and ms_pacman with 4 or fewer, while Gumbel MuZero learned with n = 2. At n = 400 Gumbel matched MuZero on 19x19 Go; Gumbel AlphaZero is shown on chess with no numeric gap given. Grill: at Nsim = 5 their ALL variant clearly beat MuZero on Ms Pacman (8 seeds), and the two converged at Nsim >= 24. Cheetah Run showed the same pattern at 4, 12 and 50 simulations. Hamrick: depth 2 is often enough. Too many simulations at evaluation hurt by a median 4.7 points (compounding learned-model error). Search at evaluation added 7.4 points on average and mattered strongly only in Acrobot and Go. Stochastic MuZero in 2048 gained up to roughly 3-ply-equivalent search, then saw diminishing returns from model error. In backgammon it beat GNUbg Grandmaster above about 10^3 simulations.

**Action factoring for multiselect**

Gumbel considers only the top m = min(n, 16) actions of a flat action set (18 in Atari). On 9x9 Go m = 4 learned more slowly than larger m. mctx defaults to 16 considered actions, LightZero's Gumbel AlphaZero to 6. For large or combinatorial spaces DeepMind uses Sampled MuZero (Hubert et al., ICML 2021): plan and improve the policy over K actions sampled from the policy. Stochastic MuZero's backgammon runs used it, with each move given as concatenated one-hot micro-actions. MageZero's issue shows the failure mode of not factoring: actions hashed into a fixed 128-way policy space collide (abs(name.hashCode()) % 127 + 1), so two legal actions can share one prior logit. It proposes scoring each legal candidate from state plus candidate features. No source factors subset choices such as counter commitments.

**Sample sharing and variance reduction**

Gumbel: the same Gumbel vector g is used to choose the m candidates and to pick the final argmax. This is what makes the improvement proof work and gives low-variance, non-deterministic root choices. Completed Q-values fill unvisited actions with v_mix, a value-net estimate interpolated with the prior-weighted mean of visited Q. Sequential Halving gives every surviving candidate the same number of visits per phase (n = 16, m = 4: 2 visits each to 4 actions, then 4 each to 2). That makes it natural to evaluate all candidates on the same set of sampled worlds per phase, but no source does so. Grill: pi_bar is a continuous function of Q, so it avoids the discretization noise of visit-count ratios at low budgets. MAPLE shares its k worlds across every action in the tree, an implicit common-random-numbers design. Gains flattened from k = 5 to 10. Gumbel IS-MCTS draws an independent world per simulation (no sharing). mctx caveat (from its code): qtransform_completed_by_mix_value min-max rescales sibling Q-values to [0,1] by default. Two candidates whose sampled values differ only by noise are stretched to the full range and pushed (maxvisit_init + max N) x value_scale, about 5-6 logits, apart. With noisy world sampling, turn rescale_values off or use fixed value bounds.

**Search regularization to blueprint**

This family is built around staying close to the prior. Grill: AlphaZero's selection approximately solves argmax_y q.y - lambda_N KL(pi_theta, y), with lambda_N = c sqrt(sum N) / (|A| + sum N). The prior's weight shrinks as visits grow. The exact solution pi_bar = lambda_N pi_theta / (alpha - q) is found by a dichotomic search over alpha. Gumbel: pi' = softmax(logits + sigma(completedQ)) with sigma(q) = (c_visit + max_b N(b)) c_scale q, c_visit = 50, c_scale = 1.0 for Go/chess and 0.1 for Atari (Q min-max normalized). c_scale is the knob: large c_scale on beam_rider over-weighted noisy Q and ignored the logits, which hurt. The paper notes the prior logits help in partially observable settings and when Q is stochastic. Muesli's CMPO (Hessel, Danihelka et al., ICML 2021) applies the same prior-times-exp(clipped advantage) idea without deep search and matched MuZero on Atari. No explicit deviation threshold appears in any of these.

### Net Integration

**Policy prior use**

Gumbel: the logits choose which m actions are searched at all (pruning), break ties in the final score g + logits + sigma(q), and anchor the improved policy pi'. Non-root nodes follow pi' deterministically. Grill: the prior is the KL anchor of the regularized problem. Gumbel IS-MCTS and MAPLE: the policy net plays the same roles inside their information-set trees. In MAPLE, Gumbel samples 16 actions in Phantom Go and 8 in Dark Hex. Stochastic MuZero: standard pUCT prior with Dirichlet noise (alpha = 1/legal moves in backgammon).

**Value net use**

Leaf values come from the value head. Gumbel's completed Q needs v_pi, the value of the current policy, for unvisited actions; it mixes it with visited Q in v_mix. In Gumbel IS-MCTS the value net is either trained with the search (G-Search) or taken from PPO with GAE targets (G-Search-IDPPO), MAPPO or R-NaD. Search on top of a PPO critic still lowered NE-regret (IDPPO 0.766 -> 0.480 and 0.749 -> 0.450 in the two games), so a PPO value head works as the leaf evaluator in a hidden-information Gumbel search. Stochastic MuZero adds an afterstate Q head trained toward the value target. No source checks whether the value head is calibrated on states the search reaches.

**Search for training targets**

Gumbel: trains the policy toward pi' with a KL(pi', pi) loss over all actions (not just the chosen one). The paper found this target important for improvement. With it, 2 simulations per move were enough to learn 9x9 Go and ms_pacman where MuZero failed. Grill: at Nsim = 5 most of the gain came from LEARN (pi_bar as the training target), and at Nsim = 50 from SEARCH. Visit counts are a poor target at low budgets but fine at high budgets. Hamrick (MuZero, 8 tasks, normalized so full MuZero = 100%): One-Step 46.7%, search only for learning targets 68.5%, search only for acting/data 66.7%, both 90.3%, plus search at evaluation 100%. Search in training is the main driver. Gumbel IS-MCTS (imperfect information, about 1e6 trajectories for every method; NE-regret, lower is better; Barg(10,0,1) / Barg(30,...)): G-Search (Gumbel search in training and at test) 0.010 / 0.005; G-Search-PN (trained with search, played as the bare policy) 0.575 / 0.294; IDPPO 0.766 / 0.749; G-Search-IDPPO (PPO nets plus test-time Gumbel search) 0.480 / 0.450. Vanilla PUCT search: VA-Search 0.092 / 0.075, VA-Search-PN 0.843 / 0.412. So training with Gumbel search beat PPO even when the search was removed at play time. Test-time search alone on PPO nets recovered only part of that. MAPLE and AlphaZe** use Gumbel-searched moves as AlphaZero targets (16 simulations x 5 worlds = 80 net calls per move).

**Cheap search tricks**

Few simulations with guaranteed improvement: Gumbel-Top-k plus Sequential Halving, n = 2-50, with m = min(n, 16) candidates. Speedup per training step versus MuZero at n = 200 on 9x9 Go: 5.9x at n = 32, 11.3x at n = 16, 16.2x at n = 8, 24.3x at n = 4. Batching: mctx vmaps the whole search over a batch of roots and JIT-compiles it; Sequential Halving phases visit all remaining candidates equally, so each phase's leaf evaluations can go to the net as one batch. Continuous targets: Grill's pi_bar and Gumbel's completed-Q pi' instead of visit counts. Shallow trees: depth 2 was often enough (Hamrick). MiniZero progressive simulation (2 -> 200 in board games) ended stronger but trailed before about 54k steps, and was worse on Atari (359.97% vs 395.87%). MAPLE: Gumbel with 16 simulations in training, 100 at evaluation. Evaluation noise: the mctx docstring says gumbel_scale = 0 is fine for evaluation on perfect-information games; keeping noise on gives randomized play.

**Training throughput vs search tradeoff**

MiniZero gives the direct test. With equal training steps, AlphaZero/MuZero at 200 simulations beat all Gumbel variants at 2 or 16 in 9x9 Go and Othello. With equal training time in Othello, Gumbel AlphaZero at 2 simulations roughly matched AlphaZero at 200, and 16 was slightly worse. Othello iteration time: 378.5 s (200 sims), 40.6 s (16), 23.3 s (2). On 57 Atari games: MuZero 50 sims 485.20% mean human-normalized, Gumbel MuZero 18 sims 395.87%, 2 sims 341.29%. The authors' advice: with limited compute, use Gumbel with fewer simulations. Gumbel IS-MCTS matched trajectories (about 1e6), not compute. Its 200-simulation searches cost far more per game than PPO, so its win over IDPPO is per game, not per FLOP. Hamrick: removing search from training (One-Step) cost about half the performance in MuZero.

### Results

**Evaluation protocol and power**

Gumbel: Elo curves anchored to Pachi 10k at 1,000; game counts and CIs are not stated in the text. Grill: 3-8 seeds, medians. Hamrick: 10 seeds (Go 5), Bonferroni-corrected tests. MiniZero: Elo curves, no final CIs. Gumbel IS-MCTS: 10 seeds per method, 2 x 10^4 simulated games per payoff entry, 10^6 bootstrapped meta-games, 95% CIs (for example G-Search 0.010 +/- 0.046). MAPLE: 250 games per opponent x 6 opponents, seats alternated, 1,500 games per checkpoint, about +/- 2% CIs. Gains of 2-3 points are detectable at 1,500 games. Petit Canard's +6.4 has no reported sample size.

**Exploitability probe**

No best-response attack on a Gumbel searcher. Gumbel IS-MCTS reports NE-regret inside the empirical game of 17 algorithms, a restricted best response, not full exploitability. Gumbel noise makes root choices random (sampling without replacement from the improved policy), which matters for hidden-information play but was not tested against an exploiter.

**Known failures**

(1) AlphaZero/MuZero with few simulations stop improving the policy: unvisited actions never get a better target and visit-count ratios are coarse. MuZero failed with 16 or fewer simulations on 9x9 Go and 4 or fewer on ms_pacman. Fix: Gumbel root plus completed-Q target, or Grill's pi_bar. (2) Over-trusting noisy Q: large c_scale hurt on beam_rider. Fix: smaller c_scale and normalized Q. With sampled worlds the same risk applies, and mctx's default sibling min-max rescaling magnifies it. (3) Few simulations are not free: per training step, Gumbel at 2-16 simulations stayed below AlphaZero/MuZero at 200 (MiniZero). Gumbel MuZero at n = 2 was the weakest Go model because its learned dynamics did not train. Progressive budgets were not reliably better. (4) Learned-model error: Stochastic MuZero in 2048 and MuZero in Hamrick's evaluation got worse with very large searches. This does not apply to an exact engine. (5) Determinization: Gumbel's guarantee assumes correct Q. Searching over sampled worlds brings strategy fusion. MAPLE's PIMC baseline lost 136-291 Elo to pooled-world search, and random world selection lost to PIMC in Dark Hex. (6) Hidden-information leaks in practice: MageZero's search starts from the authoritative game copy (createSimulationForAI copies hidden state; shuffleUnknowns exists but is not called), its config had see_opponent_hand: true, and StateEncoder defaults perfectInfo = true. Fix proposed: equivalent-information-state tests before any search upgrade. (7) Tooling: mctx needs a JAX model; LightZero's Gumbel AlphaZero ctree has a hard-coded build path and no hidden-information support.

### Fair Play

**Rng and seed isolation**

mctx consumes an explicit rng_key per search and splits it for Gumbel noise, Dirichlet noise and the search. No source discusses isolation from a live game's seed. For the owner: draw Gumbel noise and world redraws from a search-only stream (for example hash(decision id, search salt)), never from the live game RNG. Otherwise the act of searching shifts live draws, or the redraws reproduce the real deck order.

### Relevance

**Relevance to our setup**

This is the right search shape for Rocks's counter and block decisions on a laptop. The candidate set is small (4-8 counter subsets or block choices), the budget must be tiny, and a PPO policy/value pair already exists to serve as prior and leaf. Recipe: at a gated decision, score the legal counter subsets with the PPO policy and draw Gumbel noise from a search-only seed. Keep the top m = 4-8 by g + logit. Run Sequential Halving with n = 16-32 simulations. Each visit takes a fresh Rust seat copy (unknown cards redrawn from both deck lists minus seen cards), applies the candidate, resolves the attack (or the rest of the opponent's turn with the policy acting from its own seat view), and scores the result with the PPO value head. In each phase, give every surviving candidate the same worlds (common random numbers), a step none of the sources took. Play argmax g + logit + sigma(q) with c_scale small and Q in fixed win-probability units, not min-max rescaled. The PPO prior then still dominates when sampled-world Q differences are noise. That gives the KL-style regularization Grill describes, with no deviation threshold. Gumbel IS-MCTS is the direct evidence. Gumbel search on top of PPO-trained nets cut NE-regret by about 40% in a hidden-information game. Training with the search (KL(pi', pi) distillation) did better still, even when the search was removed at play time. Cost is about 10-20 ms per searched decision with leaf-only evaluation, so it fits play time and gated training data. Write it as a small custom loop rather than adopting mctx (JAX-only model); LightZero's simulate_env interface is a reference. The one thing to copy: the Gumbel root (top-m sampling without replacement, Sequential Halving, completed-Q improved policy pi' = softmax(logits + sigma(completedQ))). It is the only search that guarantees improvement over the PPO policy at a 16-simulation budget, and its pi' doubles as the distillation target if search is later used for training.

### Not confirmed

- hidden_information
- code_engine_availability
- search_family
- hidden_card_sampling
- opponent_decklist_assumption
- strategy_fusion_and_fixes
- opponent_model_in_search
- opponent_observation_in_simulation
- compute_per_decision
- training_compute
- laptop_feasibility
- which_decisions_and_trigger
- strength_gain_from_search
- results_vs_humans_or_baselines
- deck_specificity
- hidden_info_leak_safeguards

<a id="item-10"></a>
## 10. AlphaZero and Expert Iteration

*Search for training targets*

### Basic Info

**Name**

AlphaZero (Silver et al., Science 2018) and Expert Iteration / ExIt (Anthony, Tian & Barber, NIPS 2017): self-play where tree-search outputs become the policy and value training targets. Also covered: the AlphaGo Zero raw-net vs search numbers, Hamrick et al. 2021's ablation of where search helps, value-target variants, and imperfect-information ExIt variants (ExIt-OOS 2018; Gumbel IS-MCTS 'G-Search', IJCAI 2024)

**Year and authors**

AlphaZero: David Silver, Thomas Hubert, Julian Schrittwieser, Ioannis Antonoglou, Matthew Lai, Arthur Guez, Marc Lanctot, Laurent Sifre, Dharshan Kumaran, Thore Graepel, Timothy Lillicrap, Karen Simonyan, Demis Hassabis (DeepMind). arXiv 1712.01815 preprint (Dec 2017); Science 362(6419):1140-1144 (Dec 2018), peer reviewed. ExIt: Thomas Anthony, Zheng Tian, David Barber (UCL, Alan Turing Institute), NIPS 2017 (arXiv 1705.08439), peer reviewed. The authors note it was developed independently of AlphaGo Zero. Supporting work: AlphaGo Zero (Silver et al., Nature 2017); Hamrick et al., ICLR 2021 (DeepMind); Grill et al., ICML 2020; Kitchen & Benedetti, ExIt-OOS, arXiv 2018 preprint; Li & Wellman, IJCAI 2024; Willemsen, Baier & Kaisers, Neural Computing and Applications 2021 (value targets); Wang et al., ICML 2023 (adversarial policies against KataGo).

**Game**

AlphaZero: chess, shogi, 19x19 Go. ExIt: 9x9 Hex. ExIt-OOS: Leduc poker, imperfect-information Goofspiel with 6 and 13 cards, Liar's Dice with 1 or 2 dice. G-Search: Deal-or-No-Deal bargaining. Hamrick: MuZero on Atari, Control Suite, Sokoban, Minipacman, 9x9 Go.

**Hidden information**

AlphaZero and ExIt: none (deterministic, perfect information). ExIt-OOS: private cards (Leduc), hidden bids (II Goofspiel), hidden dice (Liar's Dice). G-Search: private valuations of three goods.

**Sources**

https://arxiv.org/pdf/1712.01815 (AlphaZero preprint, full text incl. Table S3); https://storage.googleapis.com/deepmind-media/DeepMind.com/Blog/alphazero-shedding-new-light-on-chess-shogi-and-go/alphazero_preprint.pdf (Science-version preprint, full text); https://deepmind.google/blog/alphazero-shedding-new-light-on-chess-shogi-and-go/ (match results); https://www.science.org/doi/10.1126/science.aar6404 (Science record, not read); https://arxiv.org/pdf/1705.08439 (ExIt, full text incl. appendices); https://object.cloud.sdsc.edu/v1/AUTH_da4962d3368042ac8337e2dfdd3e7bf3/ml-papers-txt/ICLR/2021/on_the_role_of_planning_in_modelbased_deep_reinforcement_learning__cf9a6602.txt (Hamrick et al.); https://arxiv.org/pdf/2007.12509 (Grill et al.); https://arxiv.org/pdf/1808.10120 (ExIt-OOS, full text); https://arxiv.org/pdf/2405.00243 (Gumbel IS-MCTS / G-Search tables); https://arxiv.org/html/2310.11305v3 (MiniZero equal-time comparison); AlphaGo Zero raw-network Elo via secondary sources https://arxiv.org/pdf/2610.17391 and https://go.mail-archive.com/computer-go@computer-go.org/msg16764.html; https://link.springer.com/content/pdf/10.1007/s00521-021-05928-5.pdf and https://medium.com/oracledevs/lessons-from-alphazero-part-4-improving-the-training-target-6efba2e71628 (value-target variants, abstract or summary level only); https://arxiv.org/abs/2211.00241v4 (adversarial policies vs KataGo, abstract); https://github.com/WillWroble/MageZero/issues/4 (MTG AlphaZero-style project search contract)

### Search Method

**Search family**

AlphaZero: pUCT MCTS guided by a policy prior, leaves valued by the value head (no rollouts). ExIt: N-MCTS, which is UCT with RAVE and uniform random rollouts plus a policy bonus w_a pi_hat(a|s)/(n(s,a)+1) with w_a = 100 (about the average visits per root action at 10,000 iterations). Later the leaf value is a weighted average of the value net and the rollout. ExIt-OOS: Online Outcome Sampling (an online regret-matching search for imperfect information) as the expert. G-Search: Gumbel information-set MCTS.

**Search unit and horizon**

One move per search. AlphaZero: 800 simulations in training (about 40 / 80 / 200 ms for chess / shogi / Go on 4 TPUs); 1 minute per move in the preprint matches, 3 h + 15 s per game in the Science matches. ExIt: 10,000 iterations per move; the first dataset used 1,000 to save time and widen the position spread. Leaves: the value head (AlphaZero), or rollouts to game end mixed with the value head (ExIt).

**Hidden card sampling**

Not applicable to AlphaZero or ExIt. ExIt-OOS samples hidden states inside outcome sampling. The authors warn that ISMCTS, which draws hidden states uniformly from the information set, can yield highly exploitable strategies. G-Search draws one world per simulation from the exact posterior given the opponent's observed actions under the policy net.

**Opponent decklist assumption**

Not applicable (perfect-information board games; in ExIt-OOS and G-Search the hidden-state distributions are known by the rules).

**Pimc property measurements**: None measured.

**Opponent model in search**

The same network plays both sides (self-play; minimax via the two-player backup). ExIt credits this for stability: separating search from generalization keeps plans from overfitting to the current opponent, because the search considers several replies to each recommended move. AlphaZero dropped AlphaGo Zero's evaluation gate, where a new net had to beat the best one by 55%, and uses the latest net continuously. ExIt also used no gate.

**Opponent observation in simulation**

Not applicable (perfect information). In G-Search the opponent's in-tree choices are made from its own infostate.

**Chance nodes**

None in chess, shogi, Go or Hex. When AlphaZero was run on stochastic games as a baseline in the Stochastic MuZero paper (2048, backgammon), it was given the true chance distribution and a learned Q value at chance nodes. That 'significantly improved' it.

**Depth and leaf evaluation**

AlphaZero: value net only, 800 simulations, no depth limit. ExIt: rollouts at first, then the value net. Training a value net on expert games 'without severe overfitting' needs more than 10^5 independent samples, which was beyond their budget, so they trained it on Monte Carlo outcomes of the apprentice (raw policy) instead. Value-and-policy ExIt 'significantly outperforms' policy-only ExIt for equal time. Hamrick: tree depth 2 was enough to learn a strong prior in most domains, even Sokoban and Go.

**Action factoring for multiselect**

Flat action heads with illegal moves masked and renormalized. Chess uses 8x8x73 = 4,672 move planes, shogi 9x9x139 = 11,259, Go 362; Hex 81 cells. No subset factoring. AlphaZero tried a flat move distribution for chess and shogi, with almost identical results and slightly slower training. MageZero's MTG port shows the cost of hashing many legal actions into a fixed 128-way head: colliding actions share one prior.

**Sample sharing and variance reduction**

No world sampling. Throughput tricks instead: AlphaZero batches positions across parallel self-play games for the net. ExIt (Appendix B) runs searches on many positions at once. Each CPU thread advances one search until it needs a net evaluation, parks it, and moves to another position. GPU batches fill without the stale-prior problem of asynchronous virtual-loss MCTS, and the CPU never idles. ExIt picks one position per self-play game so dataset samples are uncorrelated.

**Search regularization to blueprint**

The pUCT prior term acts as the regularizer. Grill et al. showed it approximates a reverse-KL-regularized policy optimization whose prior weight lambda_N = c sqrt(N)/(|A|+N) fades as visits grow. Exploration noise: Dirichlet alpha = 0.3 / 0.15 / 0.03 (chess / shogi / Go) at the root, scaled inversely to typical legal-move counts. ExIt instead relies on a UCT exploration term that tries every root move at least once, so 'the apprentice policy will never completely disregard a move'. No deviation threshold.

### Net Integration

**Policy prior use**

AlphaZero: pUCT prior. ExIt: an additive UCT bonus. N-MCTS with the policy net won 97% against vanilla MCTS at a 2x slowdown, whereas doubling vanilla MCTS iterations won only 56%. Target choice matters: tree-policy targets (TPT, the full root visit distribution) and chosen-action targets (CAT) had the same move-prediction error (top-1 47.7% vs 47.0%), but the TPT net was 50 +/- 13 Elo stronger. A DAgger-style extra 3 x 100k moves added 120 Elo.

**Search for training targets**

This is the core of both papers. AlphaZero: every self-play move is chosen by an 800-simulation search, and moves are sampled in proportion to root visits. The stored targets are the visit distribution pi and the game result z. The net is updated continuously and fresh games use the latest weights. ExIt: an imitation step (apprentice learns the expert's moves) alternates with an improvement step (the expert uses the new apprentice). Measured differences: (a) ExIt vs REINFORCE on the same warm-started network, plotted against neural-net evaluations (compute-matched), 5 runs, 90% CIs: ExIt learned stronger policies faster and without instability. (b) Online ExIt, which aggregates all past expert data (DAgger-like), 'substantially outperforms' batch ExIt (3 x 243,000 moves, retrained from scratch). Keeping all data with 10% growth per iteration was slightly better than a 243k buffer. (c) Later apprentices beat earlier experts, so the net and search improve each other. (d) Hamrick (MuZero): search only for targets 68.5%, only for acting 66.7%, both 90.3%, versus 46.7% for one-step. (e) Grill: visit-count targets are noisy below about 24 simulations; a continuous target fixes this. (f) Imperfect information: G-Search's search-trained policy without search (G-Search-PN) beat PPO (NE-regret 0.575 vs 0.766, 0.294 vs 0.749) at about equal trajectories. ExIt-OOS apprentices plateaued below their OOS(10k) teacher in Goofspiel(6) (25-34% head-to-head) and slightly passed it in Goofspiel(13) and Liar's Dice(2).

**Cheap search tricks**

ExIt: synchronous multi-position search to fill GPU batches; warm starts (vanilla MCTS expert, then policy net, then policy + value) that 'save substantially on computation early in training'; dataset aggregation, so fewer expert calls are needed per iteration; one sampled position per game; cheap apprentice-rollout value targets. AlphaZero: batching across parallel games; a modest 800 simulations in training versus minutes per move at evaluation. Later fixes for low budgets: Gumbel (2-16 simulations) and Grill's pi_bar.

**Training throughput vs search tradeoff**

ExIt is the cleanest compute-matched result: on the x-axis of network evaluations, ExIt beat REINFORCE, a policy-gradient method like PPO without the trust region. Hamrick: removing search from training (One-Step) left 46.7% of full MuZero performance. MiniZero: with equal training time in Othello, Gumbel AlphaZero at 2 simulations about matched AlphaZero at 200, so fewer simulations and more games broke even there. G-Search matched trajectories (about 1e6), not compute. Counterpoint: ByteRL's authors found that training-time search lost to generating more games (see the No-search counterpoints item). AlphaZero itself made no such comparison.

### Selective Search

**Which decisions and trigger**

AlphaZero searches every move in training and play. ExIt is selective for data: games are played by an exploration policy (MCTS at 1,000 iterations at first, then the apprentice), and the expert runs only at one sampled position per game. This is both cheaper and closer to the apprentice's own test-time state distribution. No condition-based trigger appears in either paper.

### Results

**Evaluation protocol and power**

AlphaZero preprint: 100-game matches at 1 min/move, both colors. Science: 1,000 games against Stockfish at 3 h + 15 s, resignation enabled, with Elo from internal tournaments. ExIt: BayesElo, 5 training runs, 90% CIs; CAT-vs-TPT difference 50 +/- 13 Elo. G-Search: 10 seeds, 2 x 10^4 games per payoff cell, 95% bootstrap CIs. Small gains are visible at ExIt/AlphaZero scales; ExIt-OOS reported win rates with small standard errors (about +/- 2.5 points).

**Exploitability probe**

AlphaZero and ExIt: none. On the same AlphaZero-style architecture, Wang et al. (ICML 2023) trained adversarial policies that beat KataGo more than 97% of the time at superhuman search settings and more than 99% with no search, while losing to amateurs. Search reduces but does not remove exploitable blind spots in the net. ExIt-OOS tracked Leduc exploitability during training and found it depended strongly on the number of search simulations.

**Deck specificity**

Not applicable. One net per game, with the same hyperparameters across chess, shogi and Go except Dirichlet alpha. For the owner, distilled search targets would make Rocks-specific weights more Rocks-specific.

### Fair Play

**Hidden info leak safeguards**

Not applicable to AlphaZero/ExIt. For a hidden-information ExIt, the targets must come from a search that sees only the seat's view; otherwise the policy is trained to imitate a cheater. MageZero proposes equivalent-information-state tests: two states differing only in hidden cards must give identical network inputs, candidates, transitions and root scores. G-Search samples worlds only from the infostate posterior.

**Rng and seed isolation**

Not discussed in AlphaZero or ExIt (deterministic games; Dirichlet noise only). For training-time search on seat copies, the search and redraw RNG must be separate from the self-play game's seed. Otherwise searching changes the game's later draws, and replaying a logged game would not reproduce it.

### Relevance

**Relevance to our setup**

This item answers whether search should also produce training targets for the Rocks PPO policy. The evidence says yes, but only in ExIt's cheap form. Full AlphaZero, searching every move, would cut games per hour about 30x on a laptop. ExIt's own results show you do not need it. A fast apprentice can generate the games, and the expensive expert can label only selected positions: ExIt used one per game, chosen for uncorrelated data close to the apprentice's own state distribution. Tree-policy targets (the full improved distribution) were worth about 50 Elo over chosen-action targets, and online aggregation of all expert labels beat batch retraining. Plan: keep PPO on the Unity sim (or Rust engine) for game generation. Gate counter/block decisions at low life or lethal-range attacks. At those decisions, run a 16-32 simulation Gumbel search over Rust seat copies (PPO value head at leaves) and store pi' = softmax(logits + sigma(completedQ)). Add a KL(pi' || pi_theta) distillation term on those states to the PPO loss, keeping the data in an aggregated buffer, while PPO's clipped objective still uses the actions actually played. Keep the value target as the PPO critic: ExIt trained its value on apprentice outcomes because expert games were too costly. Expected payoff: Hamrick's 46.7% -> 68.5% ('search for learning targets' alone) and G-Search-PN beating PPO in a hidden-information game. Counter-evidence (ByteRL) says verify against simply running more PPO games for the same wall-clock. The one thing to copy: ExIt's split. The fast policy plays every move, the search labels only a few chosen positions with its full improved distribution, and those labels accumulate in an online dataset distilled into the policy, so net and search improve each other at a fraction of AlphaZero's cost.

### Not confirmed

- code_engine_availability
- strategy_fusion_and_fixes
- value_net_use
- compute_per_decision
- training_compute
- laptop_feasibility
- strength_gain_from_search
- results_vs_humans_or_baselines
- known_failures

<a id="item-11"></a>
## 11. KataGo training tricks and MuZero Reanalyse

*Search for training targets*

### Basic Info

**Name**

KataGo training tricks and MuZero Reanalyse. KataGo (Wu 2019/2020, 'Accelerating Self-Play Learning in Go'): playout cap randomization, forced playouts with policy target pruning, auxiliary opponent-reply, ownership and score targets, global pooling, soft resignation; plus later KataGoMethods.md additions such as policy surprise weighting and short-term value targets. MuZero Reanalyse: MuZero Reanalyze (Schrittwieser et al. 2020, Appendix H) and the Reanalyse algorithm / MuZero Unplugged (Schrittwieser, Hubert et al. 2021), which re-run search with the newest net on stored states to make fresh policy and value targets.

**Year and authors**

KataGo: David J. Wu (Jane Street Group). arXiv 1902.10565, v1 Feb 2019, v5 9 Nov 2020. Presented at the AAAI-20 workshop on reinforcement learning in games (workshop paper, not an archival journal). KataGoMethods.md in the GitHub repo is a living document by the same author, not peer reviewed. MuZero Reanalyze: Schrittwieser, Antonoglou, Hubert, ... Silver (DeepMind), Nature 588:604-609 (2020), peer reviewed; arXiv 1911.08265. Reanalyse / MuZero Unplugged: Julian Schrittwieser, Thomas Hubert (equal contribution), Amol Mandhane, Mohammadamin Barekatain, Ioannis Antonoglou, David Silver (DeepMind), 'Online and Offline Reinforcement Learning by Planning with a Learned Model', arXiv 2104.06294 (Apr 2021), NeurIPS 2021, peer reviewed.

**Game**

KataGo: Go, mostly 19x19, but training randomizes board size (9x9 to 19x19 in the paper, 7x7 to 19x19 in later runs), ko and suicide rules, komi and handicap, so one net covers all of them. MuZero Reanalyze: 57 Atari games at 200M frames. MuZero (no Reanalyze) also covers Go, chess and shogi. Reanalyse / MuZero Unplugged: Atari (57 games online; 46 games from the RL Unplugged offline dataset), DM Control Suite (9 continuous-control tasks, 1 to 21 action dimensions), and Ms. Pac-Man data-budget scaling.

**Hidden information**

None in either. Go is perfect information. Atari and DM Control are single-agent environments; partial observability comes only from frames, and the Unplugged data adds sticky actions (25% chance to repeat the previous action). No hands, deck order or deck lists are hidden. Neither line of work addresses imperfect-information games; a 2026 preprint (SkyNet, arXiv 2603.27751) states that MuZero Reanalyse and its variants do not address hidden information.

**Sources**

https://arxiv.org/pdf/1902.10565 (KataGo paper v5, full text read: sections 2-5 and Appendices C-F); https://github.com/lightvector/KataGo/blob/master/docs/KataGoMethods.md (later methods: policy surprise weighting, short-term value targets, optimistic policy, etc.); https://raw.githubusercontent.com/lightvector/KataGo/master/cpp/configs/training/selfplay1.cfg (cheapSearchProb, cheapSearchVisits, reduceVisits, surprise weights, batching settings); https://raw.githubusercontent.com/lightvector/KataGo/master/LICENSE; https://arxiv.org/pdf/1911.08265 (MuZero, Table 1, Figure 3, Appendices G-H on Reanalyze and hardware); https://arxiv.org/pdf/2104.06294 (Reanalyse / MuZero Unplugged, full text read: Algorithm 1, Tables 1-8); https://arxiv.org/abs/2211.00241 and https://proceedings.mlr.press/v202/wang23g.html (Wang et al., adversarial policies vs KataGo, abstract-level); https://arxiv.org/pdf/2111.00210 (EfficientZero, off-policy correction ablation, search-result level); https://arxiv.org/abs/2404.16364 (ReZero, faster reanalyse, abstract-level); https://github.com/werner-duvaud/muzero-general (reanalyse config fields read); https://github.com/opendilab/LightZero and https://github.com/google-deepmind/mctx (license checked).

### Search Method

**Search family**

AlphaZero-style PUCT MCTS guided by a policy/value net in both. KataGo searches the real Go rules engine. MuZero searches inside a learned latent dynamics model; Sampled MuZero (Hubert et al. 2021) searches over K actions sampled from the policy, used in Unplugged for continuous control. Reanalyse is not a search method. It is a way to use any 'policy and value improvement operator' (Unplugged footnote: other model-based algorithms can be used) on stored states to make new training targets. For a card game the operator could be a determinized (PIMC) search on engine copies.

**Search unit and horizon**

One move at a time. KataGo: a tree capped at N nodes (full search, 600 annealed to 1000) or n nodes (fast search, 100 annealed to 200); match evaluation used 1600 visits. Leaves are scored by the value net plus a score utility; there are no rollouts and no fixed depth. MuZero: 800 simulations per move in board games (about 0.1 s), 50 in Atari. Training unrolls the learned model K = 5 steps. Reanalyse re-runs that same per-move search on a stored state t, and on each of the next k unrolled states, to produce the targets.

**Hidden card sampling**

Not applicable (no hidden cards). Adapting Reanalyse to a card game means each stored decision must be re-searched from the acting seat's information state at that moment: own hand, public zones and seen cards, with unknown cards redrawn from both decklists minus seen cards. It must never be re-searched from the logged true state. No paper found does this (see SkyNet 2026 note above).

**Opponent decklist assumption**

Not applicable. In an adaptation, reanalysing stored human or self-play games is where a deck-list prior would enter (exact list in self-play; a leader-conditioned prior for human logs). Neither source measures this.

**Strategy fusion and fixes**

Not applicable (perfect information). Relevant caution for adaptation: Reanalyse and expert iteration distill whatever the search outputs into the policy. If the improvement operator is a determinized search, its strategy-fusion bias (acting as if hidden cards will be known later) is distilled too. Neither source measures this. The policy target pruning idea (below) is a general tool for keeping search artifacts out of the policy target.

**Pimc property measurements**: Not applicable; none measured.

**Opponent model in search**

KataGo: one net plays both sides in the tree (negamax over the same policy/value). Auxiliary opponent-reply head: the policy head also predicts the opponent's next-turn policy target (weight w_opp = 0.15). It is used only as a training regularizer, never in play. Later KataGo adds an 'optimistic policy' head used for both sides during search but not during self-play (+40 to +90 Elo per KataGoMethods.md). MuZero: same net for both sides in board games; no opponent in Atari or DM Control.

**Opponent observation in simulation**: Not applicable (perfect information).

**Chance nodes**

None. Go is deterministic. MuZero's latent model is deterministic; Unplugged's Atari data includes sticky actions, which the authors report did not affect performance. Stochastic MuZero (afterstates and chance codes) is a separate later paper covered under the Gumbel/cheap-search item. Unplugged warns that its 'exploitation of good episodes' reanalyse variant can bias value estimates in stochastic environments.

**Depth and leaf evaluation**

Value net at every leaf, no rollouts. KataGo's leaf utility is win/loss value plus a saturating score utility (c_score 0.5, then 0.4 after 2 days; arctan shape, centred on the root's predicted score). Later versions weight playouts by predicted uncertainty and scale cPUCT by observed utility variance. MuZero: Go keeps scaling up to 10 s per move, about 100x the 0.1 s training search. Atari performance plateaus at about 100 simulations, and with a single simulation (policy only) the fully trained net still plays well, which suggests the policy has absorbed the benefit of search.

**Action factoring for multiselect**

Not addressed; Go moves are a single choice among 362, and Atari actions are atomic. The relevant tool is sample-based search (Sampled MuZero, used in Unplugged): search only K actions sampled from the policy and update the policy only at those actions. When reanalysing data from another policy, Unplugged always adds the action that was actually taken in the stored trajectory to the root sample, with prior 25% (the Dirichlet mass). Otherwise the search can never learn about actions the current policy does not sample. For counter subsets this maps to: sample candidate subsets from the policy and always include the subset that was actually played.

**Sample sharing and variance reduction**

Not applicable in the common-random-numbers sense. KataGo reduces training noise differently: auxiliary ownership and score targets give dense per-point credit assignment instead of one noisy win/loss bit per game, and it uses a neural-net cache and tree reuse (in gating games). Reanalyse reuses each stored state several times: Reanalyze draws 2.0 samples per state instead of 0.1, and Unplugged combines Reanalyse with ordinary replay.

**Search regularization to blueprint**

No explicit KL to a fixed blueprint. KataGo: PUCT keeps visits roughly proportional to the prior when values are flat, and the paper notes informally that this matters for the convergence of P. A root softmax temperature (1.03 in the paper; 1.25 decaying to 1.1 later) counters PUCT's sharpening of the prior. Policy target pruning separates exploration from the training target: exploratory forced playouts are subtracted before the visit distribution becomes the target. MuZero: plain visit-count targets. The general view of MCTS as regularized policy optimization is Grill et al. 2020 (separate item).

### Net Integration

**Policy prior use**

KataGo: PUCT prior from the policy head. At the root: 25% Dirichlet noise (alpha = 0.03 x 361 / number of legal moves); later 'shaped' noise puts half the alpha on moves with high logits. First-play urgency reduction c_FPU = 0.2. Forced playouts: every root child that has been visited gets at least sqrt(k x P(c) x total playouts) visits, with k = 2. The first r moves of each game are sampled directly from the raw policy for opening variety. MuZero: PUCT prior; Sampled MuZero samples the candidate actions from the policy.

**Value net use**

KataGo value targets: the game outcome (one-hot win/loss, weight c_g = 1.5), plus auxiliary ownership (per point, weight 1.5/b^2) and score distribution (pdf and cdf losses, 0.02 each). Later versions add short-term value and score heads trained on exponentially weighted averages of future MCTS values (TD(lambda)-like, horizons of about 6, 16 and 50 turns), plus a predicted squared error of those heads used to weight playouts. MuZero Reanalyze: value target is an n-step TD return bootstrapped from a target network (n = 5 instead of 10), down-weighted to 0.25 against 1.0 for policy and reward. Unplugged Table 8: at 99.5% reanalyse (20M frames), the 5-step TD target scored 126.6% median vs 115.3% when regressing directly on the search value (0-step TD), so bootstrapping along the real trajectory beat the search's own value.

**Search for training targets**

Both are full expert iteration: search outputs are the policy targets, with no play-time-only variant. (1) KataGo playout cap randomization (PCR) decides which turns produce targets. On a random p = 25% of turns a full search runs (cap N = 600, annealed to 1000 after 2 days); the other 75% use a fast search (n = 100, annealed to 200) with Dirichlet noise and other exploration off, to maximize strength. Only full-search turns are recorded as training samples. The point is that policy targets need large searches (the search barely moves away from the prior otherwise), while the value target gets one noisy bit per game and benefits most from more games. PCR yields more games per unit compute at little cost in good policy samples. Measured over about 2-day ablation runs (Elo at 2.5G equivalent 20b x 256c queries): main run 1329 Elo; without PCR (fixed cap) 1242 Elo, an estimated 1.37x more training time to reach the same Elo. PCR beat every fixed cap tested (N = 100, 150, 200, 250, 600). The N = 600 fixed run needed a doubled replay window because it overfitted from lack of data. In the current self-play config: cheapSearchProb = 0.75, cheapSearchVisits = 100, cheapSearchTargetWeight = 0.0, maxVisits = 600. (2) Policy target pruning: subtract the forced playouts from non-best children, as long as that does not make them look better than the best child, then prune children left with one playout. Removing forced playouts plus pruning cost 1.25x (1276 Elo). (3) Policy surprise weighting (later): among full-search samples, half the weight is uniform and half is proportional to KL(target || prior). Fast-search turns enter only if their KL exceeds a threshold. Samples are duplicated by weight, not importance-scaled. (4) Reanalyse: re-run MCTS with the latest parameters on stored states and use the fresh visit distribution as the policy target. MuZero Reanalyze uses fresh targets for 80% of policy updates, draws 2.0 samples per state instead of 0.1, and reaches 731.1% median human-normalized score at 200M frames (vs 192-431% for IMPALA, Rainbow and LASER). Unplugged holds compute fixed (learner updates plus actor searches) and varies the reanalyse fraction: 50% -> 1331.7% median at 2000M frames; 95% -> 1006.4% at 200M; 99.5% -> 126.6% at 20M. Unplugged Table 4 separates training-time from play-time search (median score, 46 RL Unplugged Atari games). Acting with the raw policy, the policy target from behavior cloning scored 54.0, CRR 155.6 and Reanalyse 203.2. Acting with MCTS raised these to 169.7, 172.5 and 265.3. So search used only for training targets gave more (54 -> 203) than search used only at play time (54 -> 170), and the two add up. The policy target is per-state (the search at that state), so it has no off-policy problem. Only the n-step value target depends on the stored trajectory.

**Cheap search tricks**

KataGo: (a) PCR, with 75% of turns at 100 visits and no exploration noise. (b) Soft resignation instead of resignation: once the losing side's MCTS winrate has been under 5% for 5 turns, visits shrink toward n and samples are kept with probability 0.1 + 0.9 lambda. The current config instead reduces visits after a 0.9 winrate for 3 turns, with a minimum of 100 visits and minimum weight 0.1. (c) Many self-play games run in parallel, one search thread each, with net calls batched across games (nnMaxBatchSize = 128) and a large NN cache. (d) Small nets first, growing b6c96 -> b10c128 -> b15c192 -> b20c256, each trained concurrently on the same data. (e) Gating needs only 100 of 200 wins at 300-400 visits. (f) Side positions: in 2.5% of positions (2% in the current config) branch into a policy-sampled alternative move and record a full search, so the net learns to refute moves full search would not play. MuZero: 50 simulations in Atari vs 800 in board games, and Ms. Pac-Man still learned with 6 simulations per move, fewer than its 8 actions. Reanalyse runs on the actors with no learner changes, so it can use idle compute. Follow-ups: ReZero (2024) reuses root values when reanalysing a trajectory backwards and reanalyses the whole buffer periodically, to cut MCTS calls. EfficientZero's off-policy correction shortens the value bootstrap horizon for older data; in Asterix, removing it dropped the score from 6218.8 to 2706.3.

**Training throughput vs search tradeoff**

This is the central result of both lines of work. KataGo: holding compute fixed, every fixed search size was worse than mixing a few big searches (for policy targets) with many small ones (for more games and value labels). Small fixed caps starve the policy target, and big fixed caps starve the value target and overfit. Reanalyse is the other side of the trade: when new environment data are expensive, spending compute on re-searching old data replaces most new data. Unplugged reached strong Atari scores with 95-99.5% of targets reanalysed. MuZero Reanalyze at 200M frames reached 731% median, vs 2041% for plain MuZero at 20B frames (100x the frames), both 12 hours and 1M training steps. Neither source tests 'search targets vs more search-free PPO games' directly. ByteRL (separate item) is the card-game counterpoint: its training-time search acted in self-play and slowed data generation. Reanalyse and KataGo-style shadow targets avoid that cost by keeping game generation fast and spending search compute on labels.

### Cost and Scale

**Compute per decision**

KataGo self-play: 600-1000 nodes on full-search turns, 100-200 on fast turns; evaluation 1600 visits. Against ELF on one V100: 9.0 s per move (16 threads, batch 16) or 7.5 s per move. MuZero: 800 simulations per move in board games (about 0.1 s on TPU), 50 in Atari. Reanalyse costs one full search per refreshed target, run on actor hardware.

**Training compute**

KataGo main run: 19 days, at most 28 V100 GPUs (averaging 26-27): 16 for self-play for the first 2 days and 24 after, 2 for gating, and 1-2 for training. 4.2M games, 241M training samples, about 1.4 GPU-years, vs about 74 GPU-years for ELF OpenGo (about 50x less compute to surpass ELF's final model). Each ablation ran about 2 days. MuZero board games: 16 TPUs for training and 1000 for self-play. Atari: 8 TPUs for training and 32 for self-play per game. MuZero Reanalyze Atari: 12 hours, 1M training steps, 200M frames per game.

### Selective Search

**Which decisions and trigger**

KataGo: which turns get full search is random (p = 0.25 per turn), not condition-based. Search effort and sample weight drop in decided games (soft resignation and reduceVisits). Policy surprise weighting then concentrates training on turns where search disagreed with the prior, and a fast-search turn whose KL is above a threshold is kept anyway. Side positions add training on refuting off-policy moves. Reanalyse: Unplugged samples states to refresh uniformly from the N most recent interactions. It also describes ordering by episode reward to learn quickly from rare good episodes, but warns this biases values in stochastic environments. ReZero periodically reanalyses the entire buffer.

### Results

**Results vs humans or baselines**

KataGo vs ELF OpenGo: 239/400 wins at 1600 playouts with no batching (+69 +/- 36 Elo), 246/400 at 9 s per move (+81 +/- 36), 254/400 at 7.5 s per move (+96 +/- 37). It surpassed ELF's final model after 19 days, outperformed ELF's learning efficiency by about 50x and Leela Zero's by about 10x. KataGo later became a standard superhuman Go engine. MuZero: matched AlphaZero in Go, chess and shogi; 2041% median on 57 Atari games at 20B frames; Reanalyze 731% at 200M frames. Unplugged: new state of the art on RL Unplugged Atari (265.3% median vs CRR 155.6% and BCQ 107.5%) and DM Control (mean 601.9 vs RABM 486.8), and on online Atari at 200M frames. It matched or beat the DQN data-generating policy on 44 of 46 games.

**Exploitability probe**

Not in either paper. Later work, Wang et al. ICML 2023 'Adversarial Policies Beat Superhuman Go AIs', trained adversarial policies against frozen KataGo. They won over 99% against KataGo without search and over 97% at superhuman search settings (77% in an earlier version). A cyclic attack beat KataGo at up to 10^7 visits, used under 14% of KataGo's training compute, could be learned by a human, and persisted after adversarial training. Lesson: search reduces exploitability but does not remove blind spots learned through self-play. For MuZero / Reanalyse: none.

**Deck specificity**

Not applicable. The analogue: KataGo trains one net over randomized board sizes, rules, komi and handicaps, plus random openings, side-branch positions and occasional asymmetric-visit games. Its author says these randomizations had limited effect on strength and mainly broadened coverage. For a card game the analogue is randomizing opponent decks and start conditions rather than training on one matchup.

**Known failures**

KataGo: (1) Fixed search sizes force a trade-off: small caps give weak policy targets, and large caps give too few games, overfitting and early poor convergence (N = 600 needed a doubled window and still showed a jump when the net size grew). Fix: PCR. (2) Raw visit distributions with exploration noise train the policy to predict bad noise moves. Fix: forced playouts with policy target pruning. (3) Good moves with a bad first evaluation went undiscovered under Dirichlet noise. Fix: forced playouts. (4) Self-play blind spots exploitable by adversaries (cyclic groups) even with heavy search; adversarial training did not fully fix it. (5) PUCT variants that improved match strength could disrupt training unless the targets were pruned (informal). Reanalyse: (1) n-step value targets become off-policy as the reanalysing policy drifts from the data policy. Empirically TD-5 still beat pure search value. EfficientZero found an off-policy correction (shorter horizon for old data) critical in some games. (2) Sample-based search cannot learn dataset actions the policy never samples. Fix: inject the logged action at 25% prior. (3) Small datasets overfit (cartpole); the best checkpoint was much better than the final one. (4) Data pipeline mismatches (action spaces, compression) cost the authors much time; they advise reproducing the baselines first. (5) Reanalysing by episode reward biases values in stochastic environments.

### Fair Play

**Hidden info leak safeguards**

Not applicable (perfect information). For any adaptation: stored game logs usually hold the full state. Reanalyse must rebuild only the acting seat's view at each stored decision and redraw unknown cards from it. Using the logged true hidden cards would turn every refreshed target into a peeked target and teach the policy to act on information it will not have at play time.

**Rng and seed isolation**

Not reported or applicable. In an adaptation, each reanalysis world should use a fresh RNG stream independent of the logged game's seed, so stored deck order cannot leak into refreshed targets.

### Not confirmed

- code_engine_availability
- laptop_feasibility
- strength_gain_from_search
- evaluation_protocol_and_power
- relevance_to_our_setup

<a id="item-12"></a>
## 12. No-search counterpoints (ByteRL, DeepNash)

*Search vs more games*

### Basic Info

**Name**

No-search counterpoints. ByteRL: end-to-end policy plus Optimistic Smooth Fictitious Play, no search, Legends of Code and Magic (Xi et al. 2023), with its Hearthstone follow-up (Xiao et al. 2023). Learning to Beat ByteRL: a best-response attack on a search-free card-game policy (Haluska and Schmid 2024, plus Haluska's 2024 master's thesis). DeepNash: R-NaD, model-free, no search in learning, Stratego (Perolat et al. 2022).

**Year and authors**

ByteRL (LoCM): Wei Xi, Yongxin Zhang, Changnan Xiao, Xuefeng Huang, Shihong Deng, Haowei Liang, Jie Chen, Peng Sun (ByteDance). arXiv 2303.04096, 7 Mar 2023; preprint with no peer-reviewed venue found. Its COG 2022 competition wins are organizer-verified. ByteRL (Hearthstone): Changnan Xiao, Yongxin Zhang, Xuefeng Huang, Qinhan Huang, Jie Chen, Peng Sun (ByteDance), IEEE Conference on Games 2023 (DOI 10.1109/COG57401.2023.10333220), peer reviewed; arXiv 2303.05197. Learning to Beat ByteRL: Radovan Haluska and Martin Schmid (Charles University; EquiLibre Technologies), Adaptive and Learning Agents Workshop (ALA 2024, at AAMAS), a workshop paper explicitly labelled preliminary; arXiv 2404.16689. Fuller results are in Haluska's master's thesis 'Analyzing the state-of-the-art AI in the game Hearthstone' (Charles University, supervisor Martin Schmid, defended 10 Sep 2024). DeepNash: Julien Perolat, Bart de Vylder, ... Karl Tuyls (DeepMind), Science 378 (2022), 990-996, peer reviewed; arXiv 2206.15378 (30 Jun 2022).

**Game**

ByteRL: Legends of Code and Magic (LoCM) 1.5, the official COG 2022 track (draft 30 cards from a procedurally generated pool of 120, then battle), and LoCM 1.2 (fixed 160-card pool, arena draft). Also a reimplemented Hearthstone with roughly 2015 Blackrock Mountain rules (hero pick, deck building, battle). Haluska and Schmid: the LoCM 1.5 battle stage only; ByteRL drafts both decks. DeepNash: Stratego Classic (10x10 board, 40 pieces per side, a private deployment phase followed by play; game tree of about 10^535 nodes).

**Hidden information**

LoCM: the opponent's hand, both deck orders, and the opponent's secretly drafted 30-card deck. In 1.5 the deck is drawn from a 120-card pool both players see, with at most 2 copies per card. The opponent's draft observations and actions are hidden. Card effects are deterministic, so the only randomness is the deck shuffle. Hearthstone: the opponent's hand, deck list and deck order. Stratego: the identity of every opponent piece at the start (about 10^66 possible deployments), revealed bit by bit through battles and movement (bombs and flags never move, a long move shows a Scout); no chance events.

**Sources**

https://arxiv.org/pdf/2303.04096 (ByteRL LoCM, full text read: Sec. 2.4, 4.1-4.5 with MCTS Tables 4-5, Appendix D MCTS algorithm, hyperparameter tables); https://arxiv.org/pdf/2303.05197 (ByteRL Hearthstone: no-search statement, cheat-on-deck variant, human match, compute); https://github.com/acatai/Strategy-Card-Game-AI-Competition/tree/master/contest-2022-08-COG/ByteRL (submitted inference code, weights and README; repo license MIT); https://arxiv.org/pdf/2404.16689 (Learning to Beat ByteRL, full text read); https://dspace.cuni.cz/handle/20.500.11956/193622 and its PDF (Haluska thesis: curriculum, LSTM and full-game results, conclusion read); https://arxiv.org/pdf/2206.15378 (DeepNash, full text read including the supplement on R-NaD parameters, infrastructure and test-time improvements); https://arxiv.org/pdf/2511.07312 (Ataraxos, section 'Contextualization vis-a-vis DeepNash': 2023 World Championship record, compute and sample cost); https://github.com/google-deepmind/open_spiel commit e165bbdd (R-NaD code removed 27 May 2025); cross-reference: Rubin 2026, arXiv 2609.06816 (search vs ByteRL and the replicated exploitability attack, from this project's Rubin item).

### Search Method

**Search family**

None at play time for ByteRL, the Hearthstone agent or the attacker policies. ByteRL's training-time experiment was what it calls IS-MCTS. In practice it is perfect-state PUCT MCTS: it searches the ground-truth world state instead of sampling worlds, with policy-net priors and value-net leaves, and samples the action from the visit counts. DeepNash: no search in learning (model-free R-NaD self-play). At test time it adds a 'value bounds' heuristic, a 2-ply worst-case lookahead over public information that vetoes clear mistakes, plus rule-based policy post-processing. The Haluska and Schmid framing: search methods that enumerate states consistent with beliefs are intractable in collectible card games, so the state of the art uses search-free policies.

**Search unit and horizon**

ByteRL MCTS: n expansions (40-400) per searched information state. Selection walks the tree; expanding a node steps the true environment, and if the opponent is to act, the opponent's whole turn is played out by sampling its policy before the next own node. Because the policy is end-to-end, the tree can start in the draft and continue into battle. Leaves are scored by the value net on player 1's information state. Once triggered, search runs on m consecutive states (1 to 40). DeepNash value bounds: one own action plus one opponent 'safe' reply (2 plies), with the value net at the leaf.

**Hidden card sampling**

ByteRL MCTS: none. It skips determinization and expands only the ground-truth world state (the opponent's real hand, deck and deck order); the authors called sampling consistent worlds (Cowling et al. 2012) too complex and expensive. DeepNash value bounds: no sampling either. It takes the best case over all private information consistent with the public information (max over histories h in the information set) and the worst case over the opponent's safe replies. Enumeration is avoided because at most two unknown opponent pieces matter (the one attacked and the one that could attack back). Haluska and Schmid: no search, so no sampling.

**Opponent decklist assumption**

ByteRL's MCTS assumed the exact true deck (ground truth), the largest possible leak, used only inside training. ByteRL's policy gets no opponent deck information. Measured value of partial deck knowledge: the Hearthstone 'cheat-5' variant lets the policy see the first n ~ Uniform{0..30} of the opponent's 30 deck picks. Training is asymmetric (the learner sees n1, its opponent sees min(n1, n2)), and n is sampled again at evaluation. It added 5.5 points: 55% for c5 vs b4 at 2 days, and 80.2% vs 73.6% against the LoCM-algorithm baseline. Against the human, the 16-day cheat model did worse (3-1, 3-2) than the 23-day honest model (3-0, 3-0) and made an obvious blunder. DeepNash: not applicable (both armies have the same 40 pieces; only the deployment is hidden).

**Pimc property measurements**: None measured in any of these sources.

**Opponent model in search**

ByteRL MCTS: the opponent's turn is sampled step by step from the same end-to-end policy on the opponent's own information state, until that turn ends. Opponent nodes do not branch in the tree. DeepNash value bound: minimax restricted to the opponent's 'safe' actions (worst case). Haluska and Schmid treat ByteRL as a fixed part of the environment and learn a best response to it.

**Opponent observation in simulation**

ByteRL MCTS: the simulated opponent acts on its own information state s2(h) of the true world, so the opponent model is not omniscient. The searching player is: transitions use the true state, while its prior and leaf value read its own information state s1(h). DeepNash: not applicable.

**Depth and leaf evaluation**

ByteRL MCTS: value-net leaves, no rollouts and no depth cap; 40-400 expansions per searched state; PUCT c = 5.0. The best configuration searched deep and contiguously: p = 0.00025, n = 400, m = 40. DeepNash: a 2-ply bound with value-net leaves and margin epsilon_vb = 0.05.

**Action factoring for multiselect**

ByteRL battle: one categorical head over 145 actions (LoCM 1.5) with an action mask, several actions per turn, ended by a pass. Draft: 30 sequential single picks from 120 cards, masked to at most 2 copies. Haluska and Schmid: pass actions are about 25% of imitation data, since the referee appends a pass automatically. Filtering them raised behavior-cloning win rate vs ByteRL from 31.6% to 37.3%. In later LSTM fine-tuning the policy collapsed into overusing pass. DeepNash: a two-step action (pick a piece on the 10x10 grid, then a destination); deployment is 40 sequential placements in a fixed piece order. Relevance: committing counters is the same 'sequence of single picks ended by STOP' structure, and STOP-heavy data can dominate imitation.

**Sample sharing and variance reduction**

No common random numbers or world sharing. ByteRL's MCTS ablation is a careful equal-compute design: all five (p, n, m) settings have the same expected 4 expansions per state (p x n x m = 4) and the same hardware and wall time, so the comparison isolates how the search budget is spent.

**Search regularization to blueprint**

ByteRL MCTS: prior = 0.75 x softmax(log pi / tau) with tau = 10 (a heavily flattened policy) plus 0.25 x Dirichlet(0.03), and the action is sampled from the visit counts. With no KL anchor, search largely overrides the policy. DeepNash: regularization is the core of R-NaD. The reward is transformed with -eta log(pi / pi_reg) terms (eta = 0.2), the dynamics converge to a fixed point, and that fixed point becomes the next pi_reg (every 10k, 100k or 35k steps by phase), converging to an approximate Nash equilibrium instead of cycling. Fine-tuning and test time keep the policy rather than override it: drop actions below 0.03 and renormalize (unless nothing is left); round probabilities to multiples of 1/32 (deployment) or 1/16 (play); and the value bound removes an action only if its upper bound plus 0.05 is below the current state value. These rules veto bad actions rather than replace the policy's choice.

### Net Integration

**Policy prior use**

ByteRL MCTS: the flattened policy prior above, plus the policy as the opponent's move generator. ByteRL at play: argmax of the policy (temperature to 0), which won 53% against sampling at temperature 1. DeepNash: the post-processed policy is the player.

**Value net use**

ByteRL: a value head on the shared trunk and LSTM, trained by V-trace on the +1/-1 game outcome (discount 0.99; Hearthstone used 1.0, worth +7% together with randomized draft openings). It is the MCTS leaf evaluator. Its calibration on searched states was not measured. DeepNash: a value head trained with v-trace on R-NaD's transformed rewards, used by the value-bound veto. Haluska and Schmid: a separate PPO value net trained from scratch; they planned to pretrain it with behavior cloning.

**Cheap search tricks**

ByteRL: at a fixed expected budget, rare, deep, contiguous searches beat frequent shallow ones (36% -> 56%). Inference is a small numpy net on CPU, and argmax play beat sampling by 3 points. DeepNash: the value bound needs no enumeration (at most two unknown pieces) and changed under 1.5% of moves. The actor loop is C++ with fibers on OpenSpiel.

### Cost and Scale

**Training compute**

ByteRL LoCM 1.5 submission: 24 'Units' (1 Unit = 1 V100 GPU + 600 CPU cores, so 24 GPUs and 14,400 cores) for about 72 h at about 500K observations per second, about 1.3e11 observations in total. LoCM 1.2: 1 Unit for 3 days, then 8 Units for 6 days. Batch size 4e4 per GPU; 8e8 samples per fictitious-play learning period. MCTS ablation: 1 GPU, 40-144 h. Hearthstone b4: 24 V100s + 5,856 CPU cores for 23 days; ablations on 8 GPUs, compared after 2 days. DeepNash: 768 TPU nodes for learners + 256 for actors; 7.21M steps x 768 full games per step, about 5.5B games (5-10 trillion training examples per the Ataraxos authors). The DeepNash author recalled about 2-3 months on TPU v3, roughly $3-4.5M at 2025 prices. Haluska and Schmid: 125k ByteRL self-play matches for imitation; RLlib PPO up to 1000 iterations (2000 for curriculum), 5 seeds, on the Czech e-INFRA cluster.

### Selective Search

**Which decisions and trigger**

ByteRL MCTS: a random trigger with probability p per timestep, then the next m consecutive states are searched; no game-condition or uncertainty trigger. The winning setting searched whole stretches of a game, rarely. DeepNash: the value bound is checked at play decisions and intervened on under 1.5% of DeepNash's Gravon turns. The anti-repetition rule fires after three back-and-forth threats, and the memory heuristic tracks specific attack-or-not patterns.

### Results

**Strength gain from search**

ByteRL training-time MCTS vs the no-search baseline at equal compute: -14 to +6 points at 40 h, +2 at 80 h, +1 at 144 h, so essentially nothing at the end. DeepNash: the value-bound and memory heuristics 'do not significantly improve the winrate' against DeepNash without them (no number given); they only removed mistakes seen against humans. Contrasting play-time search evidence from other items: Rubin 2026 in LoCM, 26.8% -> 51.35% vs ByteRL with the same net; Ataraxos in Barrage vs the world number 1, the network alone 26-21-3 and with search 31-14-5.

**Results vs humans or baselines**

ByteRL: won both LoCM tracks at COG 2022, with organizer average win rates of 84.41% (1.5) and 94.56% (1.2). Internal 2,500-game head-to-heads on 1.5: 63.0% vs NeteaseOPD, 70.9% vs Inspirai, 88.2-99.7% vs the rest; on 1.2: 83.8% vs DrainPower and 84.6-100% vs the rest. End-to-end training beat alternating training (65.5% vs Evo-AT on 1.5, 81% vs DrainPower on 1.2). Hearthstone: 73.6% vs the LoCM-algorithm baseline (80.2% for the deck-peeking variant). It won all four Bo5 tournaments against a streamer whose best rank was top 10 in China (12 wins, 3 losses). Haluska and Schmid: behavior cloning reached 42.4% vs ByteRL with no memory; PPO fine-tuning beat ByteRL on fixed deck pools (below). On the full game no attacker beat ByteRL (RL from scratch peaked about 20%; a random agent is under 1%). DeepNash: 97.1-100% vs eight Stratego bots (Probe, Master of the Flag, Demon of Ignorance, Asmodeus, Celsius, Celsius1.1, PeternLewis, Vixen). On Gravon, 42 of 50 ranked games (84%), rating 1799 (2022) and 1778 (all-time), both 3rd. At the 2023 World Championship demo it went 19-9, losing to most of the top-ranked players it faced, including Pim Niemeijer.

**Exploitability probe**

ByteRL: yes, this is Haluska and Schmid's contribution. They used a PPO best response initialized by behavior cloning of ByteRL, with ByteRL drafting both decks, on fixed pools of N deck pairs. Final attacker win rate with imitation initialization (5 seeds): 90.4% (32 decks), 82.2% (64), 80.3% (128), 80.1% (256), 73.4% (512), 54.2% (1024). From scratch: 81.2, 78.0, 81.2, 72.0, 53.3, 41.8%. Curriculum stalled at 120-288 decks, and the thesis concludes ByteRL was not beaten on the full game. So the search-free policy is badly exploitable when decks repeat, much less so over the full deck space. Rubin 2026 replicated 90.1% (converged) / 97.0% (peak) vs ByteRL on 32 decks; search defenders held the attacker to 61.9-69.3%. DeepNash: no best-response run (the authors call exploitability computation intractable and claim robustness by design). Informally, the 2023 World Championship record (19-9, losses to most top players) and the Ataraxos authors' point that Gravon opponents never knew they could exploit a fixed strategy across games both suggest weak spots.

**Deck specificity**

ByteRL: one end-to-end net drafts and plays, and LoCM 1.5 generates a new 120-card pool every game, so it is not tied to one deck. In Hearthstone, a separate policy per hero added 6.5% (heroes were sampled uniformly). Haluska and Schmid: exploitability depends heavily on deck variety; the attacker's edge falls from 90.4% to 54.2% as the pool grows from 32 to 1024 decks. A fixed, small deck set is where a search-free policy is weakest. DeepNash: not applicable (one army). The deployment is learned, with billions of distinct deployments, to avoid predictable setups.

**Known failures**

ByteRL training-time search: (1) it slowed data generation, so frequent shallow search lost badly (36%); (2) the deep-search edge faded with training; (3) ground-truth search is unsound and peeks; (4) visit counts were used only as a behavior policy. The submission dropped search. ByteRL's policy: highly exploitable when decks are fixed. A one-turn-kill rule added nothing, which suggests the net had learned exact lethal arithmetic. The deck-peeking Hearthstone model blundered against the human (Antique Healbot at full health). Haluska and Schmid: imitation plateaued below ByteRL (42.4%); bigger nets overfit; RL alone was weak on the full game; LSTM fine-tuning collapsed into passing; curriculum stalled. DeepNash: (1) softmax left small probabilities on blunders, which an opponent could exploit by stalling. Fix: fine-tuning with thresholding and discretization, plus the 0.03 test-time threshold. (2) Repetitive two-square chasing gave draws in won positions. Fix: a pointless-threat restriction and 'eagerness' (alpha = 2). (3) The observation history was too short. Fix: an assumption-based memory heuristic. (4) Occasional obvious mistakes still had policy support. Fix: the value-bound veto. (5) It lost to most top humans at the 2023 World Championship; it needed huge compute; its code no longer runs.

### Fair Play

**Hidden info leak safeguards**

ByteRL: the policy and value see only the agent's own information state, and opponent draft observations and actions are hidden. But the training-time MCTS used the true world state, a leak limited to training and not used in the submitted agent. Hearthstone 'cheat-5' leaks part of the opponent's deck list into the observation on purpose, in training and at play, and two of the four tournaments against the human used it (he did not know which model he faced). DeepNash: the network input holds only public information and the agent's own pieces. The value bound defines safety 'based only on public information of both players' and assumes the best case for the opponent's hidden pieces. The memory heuristic edits public-information input planes using behavioral assumptions, not hidden information. Haluska and Schmid: imitation and RL on ByteRL's own observation vectors, with no opponent hidden state.

### Relevance

**Relevance to our setup**

These are the cautions to weigh before spending laptop time on search instead of more PPO games for Rocks. (1) ByteRL's equal-compute result warns against putting search inside the Unity PPO loop as the acting policy. On a sim that produces about 2,000 games per hour, every searched move directly cuts games; in ByteRL, frequent search lost 14 points and the best setting's +6 faded to +1 by 144 h. (2) It does not test what Rocks needs. Their search cheated (true state), was never a distillation target, and never ran at play time. Play-time search on a fixed policy (Rubin 2026 in LoCM; Ataraxos in Stratego) and search labels made off the main loop (see the Reanalyse item) are still open. So keep any training-time search off the game-generation path. (3) Exploitability: Haluska and Schmid show a search-free self-play policy is most exploitable when the deck set is small and fixed (attacker 90% on 32 deck pools). OPTCG constructed play, Rocks against a few meta decks, is exactly that case, so a pure PPO Rocks is likely exploitable by a human who learns its counter habits, for example baiting counters at 4-5 life. Run their protocol on the Rust engine: imitate the frozen Rocks policy, fine-tune a PPO attacker on fixed decks, and report the attacker's win rate with and without counter search (Rubin found search cut it by 21-28 points). (4) DeepNash's no-search route needs about 5.5B games, roughly 314 years at 2,000 games per hour, so it is not an option. Its cheap test-time fixes are, though: drop actions below about 0.03 probability, and add a public-information 2-ply value-bound veto that only removes clearly losing actions (it touched under 1.5% of turns). For Rocks: at counter and block decisions, compute the worst-case attack power from public information (board power, DON, the attacker's possible boosts, the opponent's hand size). Veto 'no counter' when the hit is potentially lethal and a counter keeps the bound positive. This peeks at nothing and costs a few engine calls. (5) Hearthstone's cheat-on-deck variant puts opponent deck knowledge at about +5 points, which matters for redrawing from 'both decklists minus seen cards'. Against a human, use the opponent's exact list only when it is genuinely public or declared; otherwise use a meta prior conditioned on the leader and revealed cards. The one thing to copy is ByteRL's measurement design: hold the expected search cost fixed, compare against plain PPO at equal laptop wall-clock and at several training lengths (their 40/80/144 h), use at least about 2,500 seat-alternated games per comparison, and expect early search gains to shrink.

### Not confirmed

- code_engine_availability
- strategy_fusion_and_fixes
- chance_nodes
- search_for_training_targets
- training_throughput_vs_search_tradeoff
- compute_per_decision
- laptop_feasibility
- evaluation_protocol_and_power
- rng_and_seed_isolation

<a id="item-13"></a>
## 13. PerfectDou and Suphx

*Value and critic*

### Basic Info

**Name**

PerfectDou (perfect information distillation: PPO whose critic sees every hand during training only), Suphx (oracle guiding, global reward prediction and parametric Monte-Carlo policy adaptation, pMCPA), and Bertram, Fuernkranz & Mueller 2024 (how many sampled information-set states to average per value target). Grouped as the 'value and critic' item: how to get sharper value estimates for leaves of a determinized search.

**Game**

PerfectDou: Dou Dizhu, card-play phase only (3 players: one Landlord against two cooperating Peasants; bidding is skipped in all evaluations). Suphx: 4-player Japanese Riichi Mahjong on Tenhou.net. Bertram et al.: no playing agent; supervised value learning for heads-up Texas Hold'em pre-flop hand strength (a proof of concept) and for Reconnaissance Blind Chess (RBC) positions.

**Hidden information**

Dou Dizhu: the other two players' hands (17 or 20 cards each at the start of play). The 54-card deck is fixed and known, the 3 bottom cards are public, and there are 27,472 possible card combinations. Mahjong: the three opponents' private tiles (up to 13 each), 14 dead-wall tiles and 70 live-wall tiles. The paper estimates more than 10^48 indistinguishable hidden states per information set on average. RBC: the opponent's piece placement (information sets can hold thousands of boards). Poker test: the opponent's hole cards and the 5 community cards. No game here has a hidden deck list.

**Sources**

https://arxiv.org/abs/2203.16406 and the v7 PDF (full text and appendices read: Table 1 features, Section 4.4 oracle reward, Tables 2-4 and 7-11, Appendix E action abstraction); https://github.com/Netease-Games-AI-Lab-Guangzhou/PerfectDou (README and perfectdou/evaluation/perfectdou_agent.py read); https://arxiv.org/abs/2003.13590 and the v2 PDF (full text read, Figure 8 read from the rendered page); https://arxiv.org/abs/2407.05876 and its PDF (full text read, Figures 5 and 7 read from the rendered pages); https://arxiv.org/abs/2105.11674 (Baisero & Amato, AAMAS 2022, unbiased asymmetric actor-critic; abstract and search summary only); the companion Ataraxos item (arXiv 2511.07312) for the later Dou Dizhu search result, not re-read here.

**Code engine availability**

PerfectDou: github.com/Netease-Games-AI-Lab-Guangzhou/PerfectDou, Apache-2.0, about 242 stars, last push May 2024. It ships only the pretrained 2.5e9-step policy networks as ONNX files (landlord, landlord_up, landlord_down) plus DouZero-derived evaluation code and a DouZero checkpoint. The feature encoder and the 'left hands' calculator are closed .so binaries (Linux, Python 3.7). Training code and the perfect-information value network are not released: the agent calls only the 'action_logit' output and plays the argmax. There is an online demo. Suphx: no code, weights or engine released; it played only on Tenhou. Bertram et al.: no code link in the paper.

### Search Method

**Search family**

None of the three is a tree search, which is why they belong to the value side of this survey. PerfectDou: no search, one network forward pass per move. Suphx pMCPA: decision-time policy fine-tuning from Monte-Carlo rollouts, close to RL-search/RLSearch. At the start of a round it redraws the hidden tiles at random, rolls the whole round out with four copies of the policy, fine-tunes the policy by policy gradient on those trajectories, and plays the round with the adapted policy. Bertram et al.: a PIMC-style information-set evaluation (averaging perfect-information evaluations of sampled states) used only to make supervised value targets.

**Hidden card sampling**

PerfectDou: no sampling at play time. In training the critic gets the true hidden hands from the self-play deal itself, so nothing is sampled. Suphx pMCPA: in the paper's words, it will 'randomly sample private tiles for the three opponents and wall tiles from the pool of tiles excluding our own private tiles'. That is a uniform redraw of all unseen tiles, conditioned only on the agent's own hand. It runs at the start of the round, before any discards, so no likelihood weighting by observed actions is possible or used. The offline test simulated 100K trajectories per fixed initial hand and tested on a separate 10K deals. Future work proposes re-adapting after every discard, which would need conditioning on public discards; this was not implemented. Bertram et al.: uniform over the information set, P(h|x) = 1/|I(x)|. A fixed budget N = n*k of perfect-information evaluations is split into n training positions with k sampled states each, for k in {1,2,3,5,10,25,50,100,1000}. The budget is 100M evaluations for poker and 1M sampled boards for RBC. Result, with values read from Fig. 7 (approximate): RBC best error vs k was about 0.133 at k=1, 0.073 at k=2, 0.075 at 3, 0.079 at 5, 0.084 at 10, 0.091 at 25, 0.100 at 50, 0.105 at 100 and 0.118 at 1000. Poker (Fig. 5) was about 0.0052 at k=1, about 0.0045-0.0049 for k=2-10, and 0.0084 at k=1000. The abstract says 'roughly 3' samples per position is best, while the conclusion says two gave the best results in both domains. The paper notes that the uniform weighting is wrong for RBC and that learned weights could replace it (the authors' CoG 2023 Siamese-network information-set weighting).

**Opponent decklist assumption**

Not applicable: the 54-card Dou Dizhu deck, the 136-tile Mahjong set and the chess army are fixed and known. Suphx's 'all tiles minus own hand' redraw is the exact analogue of 'both decklists minus seen cards' with a known composition. No effect was measured.

**Strategy fusion and fixes**

PerfectDou: only the critic sees hidden cards; the actor acts on the imperfect features, so the deployed policy cannot rely on knowledge it will not have, and there is no search to fuse strategies. The relevant risk is critic bias instead. A critic of the full state alone, V(s), is generally ill-defined or biased for a history-based policy (Baisero & Amato, AAMAS 2022), while a history-state critic V(h,s) is unbiased. PerfectDou's value net concatenates the shared imperfect-feature encoding (history) with the perfect features, so it has the safe V(h,s) form; that mapping is mine, not the paper's. Because V(h,s) estimates the return of the imperfect-information policies continuing from the true state, averaging it over sampled worlds does not assume future clairvoyance the way a perfect-information solve does. Suphx: the oracle agent's policy uses perfect information. The fix is to drop the perfect features out gradually (Bernoulli mask with keep probability gamma_t decayed from 1 to 0), then keep training the normal agent with the learning rate cut to one tenth and with state-action pairs rejected when their importance weight exceeds a threshold. Plain knowledge distillation from the oracle 'does not work well'. pMCPA rollouts use the normal policy in all four seats, and the adapted policy is one network over observations, so it cannot tailor play to each sampled world. Bertram et al.: averaging perfect-information evaluations is PIMC at the leaf. The paper concedes it is 'trivial to construct counterexamples where this fails' but studies no fix.

**Pimc property measurements**

None. Leaf correlation, bias and disambiguation were not measured for Dou Dizhu, Mahjong, poker or RBC. Bertram et al.'s error-vs-k curves (Figs. 3 and 6) measure within-information-set value variance, which is related but is not Long et al.'s properties.

**Opponent model in search**

PerfectDou: no search. In training it keeps three separate models (Landlord, Landlord-up and Landlord-down), each updated only on its own data against the latest opponent models (max model lag 1). Suphx pMCPA: four copies of the same offline-trained agent (RL-2) play out the round, i.e. a same-policy self-play opponent model. Bertram et al.: none; Stockfish scores the sampled boards with perfect-information engine search.

**Chance nodes**

Suphx: future wall draws are fixed once per trajectory by the uniform redraw of wall tiles; no afterstates or bucketing. Dou Dizhu has no chance after the deal. Bertram's poker test samples the board cards together with the opponent hand.

**Depth and leaf evaluation**

PerfectDou: nothing at play time. The critic is trained with PPO and GAE (gamma 1.0, lambda 0.95, 24-step GAE with 8 steps per player). Its reward is ADP (score difference) plus an oracle-shaped node reward from perfect information: r_t = -1.0*(Adv_t - Adv_{t-1})*l for the Landlord and +0.5*(Adv_t - Adv_{t-1})*l for Peasants, where Adv_t = N_Landlord - min(N_Peasant1, N_Peasant2), N is the minimum number of plays needed to empty a hand (computed by dynamic programming) and the scale is l = 50. The shaped reward is removed in a final ADP-only fine-tuning stage. Suphx: pMCPA rolls out to the end of the round with no learned leaf value. RL uses a global reward predictor (2-layer GRU plus 2 FC layers, trained on top-human Tenhou logs) that turns the end-of-game placement reward into per-round rewards Phi(x_k) - Phi(x_{k-1}). Bertram et al.: the learned g(x) is meant to be a fast leaf evaluator that replaces thousands of engine calls.

**Action factoring for multiselect**

PerfectDou: the 27,472 combinations are collapsed into 621 abstract actions (main-card patterns, with kickers as wildcards), and a rule decodes the kickers (Algorithm 2: choose the kicker k minimizing 1.0*N + 0.1*rank_k, where N counts legal actions that contain k). The policy scores each legal abstract action by concatenating the state encoding with that action's encoding (target attention, softmax over legal actions). Suphx: five decision-type models (34-way discard; binary Riichi, Chow, Pong and Kong, with the candidate tiles as extra input) plus a rule-based win/no-win model; the decision flow takes the highest-confidence proposal. For a counter subset, the analogous split is a learned 'how much and which tier' choice plus a rule that picks the cheapest cards, or scoring each legal subset's embedding.

**Sample sharing and variance reduction**

PerfectDou evaluation uses duplicate deals: each random deal is played twice with roles swapped, and in Appendix D.6 also with the Landlord hand cycled (6 battles per deal). Suphx offline evaluation uses one fixed set of 1M games, each agent against 3 SL-weak agents, with stable rank bootstrapped from 800K-of-1M resamples 1,000 times. pMCPA was tested with a fixed own hand, 100K adaptation trajectories and a separate 10K test set. Bertram et al.'s main finding: with a fixed budget, about 2-3 states per position on many positions beats precise targets, and beyond about 50 states the approximation error barely improves. Common random numbers across candidate actions are not studied in any of the three.

### Net Integration

**Policy prior use**

Suphx pMCPA: the offline policy is both the rollout policy for all four seats and the starting point of the fine-tune. PerfectDou and Bertram et al.: none, since they have no search.

**Value net use**

PerfectDou: a critic trained on the true hidden hands. Its inputs add, to the actor's imperfect features, both other players' hand cards and their minimum play-out steps; its targets are PPO/GAE returns of ADP plus the oracle-shaped reward. It is used only in training and is not released, and calibration on search-reached states was not studied. Ablation at 1e9 steps over 100k decks (WP/ADP), PerfectDou with the perfect critic vs ImperfectDou with an imperfect-feature critic: against DouZero at about 1e9 steps 0.732/1.270 vs 0.717/1.180; against DouZero at about 1e10 steps 0.524/0.014 vs 0.486/-0.057; against ImperfectDouZero 0.731/1.350 vs 0.723/1.320. Vanilla PPO (imperfect critic, no oracle reward) scored 0.509/-0.307 against DouZero(1e9). The perfect critic adds a modest +0.07 to +0.09 ADP; the oracle reward matters more for score (RewardlessDou against DouZero(1e10): 0.540/-0.201). Suphx: the critic is not described beyond the advantage term. An 'oracle critic' giving state-level feedback from perfect information is proposed as future work, which is exactly what PerfectDou did. Bertram et al.: the value target is the mean of k perfect-information evaluations of sampled states, and the network learns the information-set value from those noisy targets.

**Cheap search tricks**

PerfectDou: about 6 ms per decision on one Xeon Gold 6130 core, of which about 4 ms is model inference (single-threaded ONNX Runtime), against 2 ms (1.9 ms model) for DouZero; MCTS-based DeltaDou and RHCP are much slower. Suphx: pMCPA was 'time consuming' and was left out of the Tenhou version because of per-action time limits. The authors suggest amortizing adaptation across the round, with few rollouts after each discard. Bertram et al.: the learned g(x) replaces averaging many engine evaluations at play time.

**Training throughput vs search tradeoff**

Not tested as search vs more games. PerfectDou claims about 10x better sample efficiency than DouZero: at 1e9 steps it beats DouZero(1e9) by 0.732/1.270 and roughly ties DouZero(1e10) on ADP (0.524/0.014); at 2.5e9 steps it beats DouZero(1e10) by 0.541/0.130 over 100k decks, and it beats DouZero on WP from about 1.5e9 steps. Suphx: pMCPA reached a 66% win rate against the non-adapted policy, but its cost kept it out of deployment; it was not compared with more training games. Bertram et al.: under a fixed evaluation budget, more distinct training positions beat more accurate targets once k is above 2-3.

### Selective Search

**Which decisions and trigger**

PerfectDou: no search. Suphx: pMCPA runs once at the start of every round, when the hand is dealt, and the win/no-win call is rule-based. The paper says the gain shows mostly in the last 1-2 rounds of a game, where placement is at stake (Fig. 10 example), which suggests a game-condition trigger, but none was implemented. Bertram et al.: not applicable.

### Results

**Results vs humans or baselines**

PerfectDou, 10k decks with roles swapped (WP/ADP): vs DouZero (public) 0.543/0.143; vs DeltaDou 0.584/0.420; vs RHCP-v2 0.543/0.506; vs CQN 0.862/2.090; vs Random 0.994/3.146. Over 100k decks with Landlord hands cycled, vs DouZero: 0.544/0.150. Against skilled humans (1,260 episodes; one human seat with two AI seats): WP 0.625, ADP 0.590. Suphx on Tenhou's expert room: 5,760 games, record rank 10 dan, stable rank 8.74. Comparisons: Bakuuchi 6.59 (30,516 games), NAGA 6.64 (9,649 games), top humans with 10-dan records as one macro player 7.46 (8,031 games). Rank rates 29.3/27.5/24.4/18.7%, deal-in rate 10.06%, rated above 99.99% of ranked players. Bertram et al.: none.

**Evaluation protocol and power**

PerfectDou: 10,000 random decks per pair, each played twice with roles swapped; 100k decks for the efficiency and ablation tables; no CIs reported. The authors note winners in online human play usually have WP 0.52-0.55, so small differences matter and need many decks. Suphx: 1M fixed offline games vs 3 SL-weak opponents, bootstrapped (800K of 1M, 1,000 times); online stable rank from K=2,000 games resampled N=5,000 times. pMCPA was tested on only hundreds of rounds, which is weak power. Bertram et al.: 10 training runs per setting, best average error reported with error bars.

**Exploitability probe**: None in any of the three; no best response or exploiter was trained.

**Deck specificity**

No deck choices. PerfectDou trains separate role-specific networks (Landlord, Landlord-up, Landlord-down) and Suphx separate decision-type networks; this role specificity is the closest analogue to deck specificity.

**Known failures**

(1) Suphx: plain distillation from a perfect-information oracle into a normal agent did not work, because the normal agent cannot imitate an agent that sees more. Fix: gradual dropout of the perfect features. (2) Suphx: continued training after dropout was unstable. Fix: cut the learning rate to one tenth and reject state-action pairs with large importance weights. (3) Suphx: RL was sensitive to policy entropy (too low converges early, too high is unstable). Fix: adaptive entropy coefficient toward a target. (4) Suphx pMCPA was too slow for Tenhou's per-action time limit, so it was never deployed, and its 66% result rests on only hundreds of rounds. (5) PerfectDou: without the oracle node reward, WP held but ADP dropped (RewardlessDou vs DouZero(1e10): 0.540/-0.201). The agent wins small and loses big, the 'reckless' high-WP, negative-ADP pattern. Fix: the shaped reward, then an ADP-only fine-tune. (6) PerfectDou: vanilla PPO with an imperfect critic and no oracle reward failed (0.509/-0.307 vs DouZero(1e9)). (7) PerfectDou's features did not transfer: DouZero with them (ImperfectDouZero) was worse than DouZero. (8) A state-only critic V(s) can bias the policy gradient (Baisero & Amato 2022). Conditioning on history plus hidden state avoids this; PerfectDou's critic does so by concatenation. (9) Bertram et al.: single-sample targets (k=1) are poor, very large k leaves too few positions, and uniform P(h|x) is wrong for RBC; the abstract and conclusion disagree on 3 vs 2 samples. (10) Leak risk: a perfect-information critic must never be evaluated on the live game's real hidden state at play time. PerfectDou's released artifact exposes only the policy.

### Fair Play

**Hidden info leak safeguards**

PerfectDou: by construction. The policy's input is the imperfect feature set (Table 1), the critic is dropped at deployment, and the released ONNX takes only imperfect features plus legal actions and returns action logits. Footnote 4 notes that DouZero cannot use perfect features because it 'will play in a cheating style'. Suphx: the perfect features are dropped out entirely (gamma_t = 0) before the normal agent is trained further and deployed, and pMCPA redraws opponents' tiles from the pool minus the agent's own hand, never the real ones. Neither paper reports a leak test.

### Not confirmed

- year_and_authors
- search_unit_and_horizon
- opponent_observation_in_simulation
- search_regularization_to_blueprint
- search_for_training_targets
- compute_per_decision
- training_compute
- laptop_feasibility
- strength_gain_from_search
- rng_and_seed_isolation
- relevance_to_our_setup

<a id="item-14"></a>
## 14. Bridge PIMC (GIB, Ben) and why PIMC works

*Determinization*

### Basic Info

**Name**

Bridge PIMC: GIB (Ginsberg's Monte Carlo double-dummy bridge program); Long, Sturtevant, Buro & Furtak 2010, 'Understanding the Success of Perfect Information Monte Carlo Sampling in Game Tree Search' (leaf correlation, bias, disambiguation); and BEN, Lorand Dali's open-source neural-network bridge engine whose card play is neural-net-filtered sampling plus a double-dummy solver and a PIMC library

**Year and authors**

GIB: Matthew L. Ginsberg (CIRL, University of Oregon), 'GIB: Imperfect Information in a Computationally Challenging Game', JAIR 14 (2001) 303-358, peer reviewed (submitted 10/2000, published 6/2001; reposted as arXiv 1106.0669). GIB was introduced in 1998 and sold commercially by Just Write, Inc. Long et al.: Jeffrey Long, Nathan R. Sturtevant, Michael Buro, Timothy Furtak (University of Alberta), AAAI-10, pp. 134-140, peer reviewed. BEN: Lorand Dali, open-sourced June 2022 (Bridge Winners announcement 2 June 2022; cited as a GitHub misc entry, Dali 2022). It is a community project with heavy later development by contributors (release notes through 0.9.0.3, Nov 2026); no paper and not peer reviewed. Dali joined BBO in 2023. BBO's closed derivatives are 'Ben'/ACBL-Ben (v1.0 on 2024-01-08) and GIBBO (all BBO robots by May 2026).

**Game**

Contract bridge: 4 players in 2 partnerships, an auction, then 13 tricks of card play, scored in IMPs (teams) or matchpoints. Long et al. use synthetic game trees and measurements on Skat, Hearts and Kuhn poker; bridge itself is cited but not measured.

**Hidden information**

Bridge: each player sees their own 13 cards and, after the opening lead, dummy's 13. During play the hidden part is how the remaining unseen cards split between the two other hands (26 at the start of play, 39 for the opening leader). There are C(52,13), about 6.35e11, possible hands per player. Every card played reveals information and the auction gives partial shape and strength information. The deck is a standard 52-card deck, so there is no hidden deck list. Long et al.'s Skat example: 32 cards, 10 each plus a 2-card skat, about 42.7M possible opponent-hand configurations at the start of play.

**Sources**

https://arxiv.org/abs/1106.0669 (GIB JAIR paper, full PDF read: Sections 3-8, Bridge Master and par-contest tables, championship results); https://cdn.aaai.org/ojs/7562/7562-13-11092-1-2-20201228.pdf (Long et al. AAAI-10, full text read); https://github.com/lorserker/ben (README, README-speed.MD, src/config/default.conf, src/sample.py, src/botcardplayer.py, src/pimc/PIMC.py, src/alphamju/alphamju.py, src/util.py, install/release-notes-0.9.0.0 to 0.9.0.3, scripts/training/playing/README.MD, scripts/training/README.md, scripts/TODO.md read via the GitHub API); https://bridgewinners.com/article/view/free-and-open-source-bridge-ai-engine-released/ (June 2022 announcement); https://news.bridgebase.com/?p=30111 (Ben on BBO, changelog 2024); https://news.bridgebase.com/?p=87069 (Lorand Dali on GIBBO, May 2026); https://news.bridgebase.com/?p=28455 (BBO robot tournament results incl. ACBL-Ben, Jan 2024).

**Code engine availability**

GIB: closed commercial program (Just Write, Inc.). The squeaky wheel optimization patent was licensed exclusively to Just Write for bridge. Long et al.: no code. BEN: GPL-3.0, github.com/lorserker/ben (about 78 stars, 55 forks, pushed Nov 2026). It ships trained Keras models (and ONNX versions of the play and lead models), the open-source DDS 3.x double-dummy solver via the dds3 extension, the native BGADLL PIMC library, EPBot/BBA (rule-based bidding engine, bundled library), and optional ACE (MCTS with DDS evaluation) and alpha-mu executables. Training data is on the GitHub 'training-data' release, and there is a Docker image at ghcr.io/lorserker/ben. BBO's Ben and GIBBO are closed.

### Search Method

**Search family**

PIMC/determinization with an exact perfect-information solver at the leaves: each sampled deal is solved double dummy for every candidate card. No tree is built over information sets. GIB: Monte Carlo card selection (Algorithm 3.0.1) for defense. For declarer, GIB later uses 'achievable sets' plus squeaky wheel optimization (SWO) over the Monte Carlo sample, a single-dummy approximation that finds one plan winning in as many sampled worlds as possible; it rests on alpha-beta search over distributive lattices. Bidding uses 'Borel simulation': sample deals consistent with the auction, project the rest of the auction with the rule database, and score the final contract double dummy. BEN: PIMC with the DDS solver over samples filtered by neural nets, optionally merged with the BGADLL PIMC engine (deals generated from constraints). ACE (MCTS with DDS evaluation) and alpha-mu (Cazenave & Ventos) are available but off by default. Bidding search: neural-net candidates plus rollouts of sampled hands to a final contract, scored double dummy. Long et al.: analysis of PIMC against a CFR Nash-equilibrium player.

**Search unit and horizon**

One card at the root. Every legal card is evaluated in every sampled world by a full double-dummy solve to the end of the hand (all 13 tricks), so leaves are exact trick counts under perfect-information minimax play by all four seats. Scores are averaged tricks or converted to expected IMP/matchpoint score or P(make). GIB/BEN bidding: one bid at the root, horizon to the final contract (auction projected by GIB's rule database, or by BEN's bidding net or EPBot), then double-dummy play of that contract.

**Hidden card sampling**

GIB, deals consistent with the auction and the play: (1) simplify the observed auction into constraints on each hand; (2) deal unbiased hands under suit-length restrictions; (3) filter out deals that violate the remaining constraints; (4) pass each survivor to GIB's own bidding module and keep it only if the observed bids would have been made (this assumes GIB understands the opponents' methods). Steps (1)-(4) take 1-2 s. For card play, re-testing each hypothetical play recursively against the card-play module is impractical. GIB instead estimates the probability of key holdings by Bayes' rule from plays: if West, holding the king, would play it 80% of the time, not playing it gives 4:1 odds he lacks it. It adjusts these for defensive signals and then weights each deal, choosing the move maximizing sum_d w_d s(m,d). Sample size is fixed at 50 deals in most cases ('a good compromise'), 100 in extended tests, and 500 at the 1998 par contest; a new sample is drawn at every decision. BEN (default.conf, Nov 2026), per play decision: generate up to 5,000 candidate deals (fewer as cards fall) and keep up to 200 (minimum 20, or 12 if quality is bad). Generation is guided by a 'bidding-info' net that predicts each hidden hand's HCP and suit lengths from the auction, with HCP and shape budgets reduced as cards are placed and aces and kings placed separately. When 14 or fewer cards are unknown it enumerates every combination instead of sampling. Filters and weights applied to the samples: (a) bidding consistency: the bidding net scores each sample's auction (minimum over bids); keep samples above 0.40, relaxing toward 0.01 if too few survive. (b) Opening lead check with the lead net (threshold 0.10). (c) Play consistency: for each hidden player, the seat-specific card-play imitation net gives the probability of every card that player actually played in that sample; the sample's score is the minimum over those cards. Samples are kept above a threshold (code default for opponents 0.03; partner and declarer 0.1), lowered by 0.01 until at least 10 remain. (d) Logic checks: discards, and from trick 5, cards that 'should have been played earlier'. (e) Survivors are weighted by bidding probability when DD results are averaged (use_probability), with weighted random selection when there are too many. The BGADLL PIMC path instead generates all deals matching HCP and suit-length constraints taken from BEN's samples, with margins of +/-1 card per suit and +/-3 HCP (+/-2 and +/-5 when samples are poor), up to 200 playouts or 3 s.

**Strategy fusion and fixes**

Yes, the textbook case. GIB's own example has four declarer lines: A works if West has the queen, B if East has it, C defers the guess, and D works regardless. Monte Carlo rates A and B at 50% but C and D at 100%, so it picks randomly between C and D, while the right play is D. More generally, PIMC never makes information-gathering plays and tends to defer critical guesses. Fix for declarer: achievable sets plus SWO, which forces one plan across a set of sampled worlds. Gains: about +0.1 IMP/deal in self-play matches (noisy, but the author calls it significant) and large gains on problem sets, e.g. Bridge Master level 3: 12/36 with Monte Carlo vs 34/36 with SWO. Defense stays plain Monte Carlo, because declarer's hand is usually well enough known that 'the double-dummy assumption [is] reasonably valid'. A recursive defense, viewing each sample from the other players' viewpoints, cost about 0.05 IMP/deal because the sample had to shrink. Long et al.: strategy fusion only causes an error when there are anti-correlated values deeper in the tree and a guaranteed better move elsewhere. Low leaf correlation is the main predictor of PIMC loss: PIMC 'always believes that the critical decisions are going to come later'. Non-locality (the opponent's ability to infer the world from our play) is the second error source. BEN's mitigations: SuitC, a single-suit combination solver, overrides DD because 'DD always finds the queen' (force_suitc=True); alpha-mu (2-4 decisions deep, at most 100 worlds) and pimc_use_fusion_strategy exist but are off by default; claim checks. BBO's route: Ben v1.0 (2024) replaced DD with a neural card-play engine trained on 100M human hands, and GIBBO (2026) uses neural rollouts after each candidate card instead of DD, to 'avoid assuming perfect information and perfect play'; old GIB 'assumed perfect opposition play'. BEN's TODO cites a 6S hand where DD bots take a needless finesse because they assume they will 'pick up the clubs no problem later'. No IMP cost of fusion is measured for BEN.

**Pimc property measurements**

Long et al. measured them in real games. Skat: 10,000 human-bid games per game type, 1,000 measurements near the leaves each. Leaf correlation was 0.8 to nearly 1.0, bias varied widely, and disambiguation clustered tightly at about 0.6. Hearts (3,000 games, 500 points each) looked similar. Kuhn poker: correlation 0.5, bias 0.5, disambiguation 0. On synthetic trees (depth 8, 8 worlds per player, 10,000 trees x 2 seat-swapped games per setting), the Skat region implies PIMC loses about 0.1 points/game to Nash and gains about 0.4 over random (payoffs +/-1). Skat endgames with 3 tricks left (about 15% of games unresolved): PIMC loses 0.42 tournament points per unresolved deal to CFR, about 0.063 per deal overall, or 11.3 over a 180-deal tournament against a standard deviation of 778. Bridge was not measured. Properties form a cloud per hand, not one point per game; no per-decision-type breakdown.

**Opponent model in search**

Inside the search it is double-dummy minimax: opponents, partner and self are all assumed to play perfectly with full knowledge of all four hands. For filtering and weighting samples: GIB uses its bidding database as a model of opponents' bids, plus Bayes odds from 'would they have played this card'. BEN uses imitation nets as opponent-likelihood models: a bidding net, a lead net, and per-seat card-play nets trained on recorded expert and robot play (WBC expert data and 'Jack' robot data; BBO's Ben used 100M ACBL human hands). GIBBO's rollouts use the neural net for all seats (per the interview; details unpublished).

**Chance nodes**

No chance events after the deal; all uncertainty is the initial deal. It is handled by sampling deals (GIB 50, BEN up to 200) or, in BEN, by enumerating every deal when 14 or fewer cards are unknown. Long et al.'s synthetic model puts all chance in one root node with W^2 worlds.

**Depth and leaf evaluation**

Full depth: an exact double-dummy solve to the end of the hand, with no value net. GIB's partition search solves full 52-card deals in about 18,000 node expansions on average, about 1 s of late-1990s CPU; its transposition-table entries cover sets of positions. The exact single-dummy lattice search solves 32-card endings in about a minute but grows about 100x per extra card, so production declarer play uses the achievable-set approximation (about 1 CPU minute per deal). BEN: DDS (dds3, DDS 3.1.0) solves each sample for all legal cards. BGADLL PIMC runs up to 12 threads, capped at 200 playouts or 3 s. BEN also has neural trick estimators as cheaper leaves for bidding (a single-dummy estimator and an 'RPDD' estimator; the original Ben used a net trained on 'Jack' data, which was fast but poor for high-level contracts, then one trained on 10M Pavlicek deals). The default config now uses real DD in bidding too. Dali's PyData 2018 talk presented a deep net predicting double-dummy results as an approximate sampling evaluator. GIBBO replaces DD with neural rollouts, because DD is costly early in the hand.

**Action factoring for multiselect**

Not needed: an action is one card (at most 13 legal) and all are enumerated; DD-equivalent cards tie. BEN's card-play net breaks ties among DD-equal cards and adds small adjustments (trump-draw reward 0.1, an IMP bonus when the net's score exceeds 0.8, a suit preference in notrump). Its IMP sort key is expected IMP score, then expected tricks, then net score. GIB greedily prunes moves that can be shown to be dominated over the sample and uses iterative broadening.

**Sample sharing and variance reduction**

Common worlds by construction: every candidate card is scored on the same sampled deals ('for each move m and each deal d'), i.e. common random numbers. GIB also prunes a move m once sum_d s(m,d) <= sum_d s(m',d) can be shown, and partition search lets different moves share transposition entries. Where more worlds stop helping: in GIB, going from 50 to 100 deals, together with more time and hand-written explanations of opponents' bids, solved 16 more Bridge Master problems (64.4% vs 55.6%), with the three factors contributing about equally. At the 1998 par contest GIB used 500 deals, and pre-event tests showed 'little or no improvement' with more time. BEN uses 200 samples, which its docs call fine for bidding. Long et al. needed only 10 disambiguation rollouts per world because the ratios clustered at 0.6.

**Search regularization to blueprint**

GIB bidding: Borel simulation exploited gaps and bugs in GIB's own rule database (e.g. bidding a rare 7D often because the database mis-continues). Fixes: repair the database, flag likely gaps when simulated opponents do far worse than double dummy says they should, and restrict GIB to bids 'close' to the database's suggestion. BEN, bidding: search runs only when at least 2 neural-net candidates exceed search_threshold (0.10, then 0.07, 0.06, 0.05, 0.04, 0.03 as the auction lengthens). The net's score is added to the simulated expected score (adjust_NN 60; 200 when the auction is undisturbed; 100 with few samples), and BEN falls back to the net when sample quality is bad. BEN, opening lead: a net threshold of 0.20 with at least 4 leads considered, and the net's lead is accepted directly above 0.999. BEN, card play: DD chooses and the net only breaks ties and gives small bonuses; a PIMC-trusts-NN filter exists but is set to 0.

### Net Integration

**Policy prior use**

GIB: the rule database proposes candidate bids and continues the auction in simulations; there is no learned card-play policy. BEN: the nets propose bid candidates and continue auctions in rollouts for all seats (or EPBot does), the lead net proposes lead candidates, and the card-play nets act as (1) tie-breakers among DD-equal cards, (2) likelihood models for filtering samples, and (3) the whole player in play_nn_only mode. GIBBO uses the net as the rollout policy.

**Value net use**

No value net in GIB or BEN card play: the leaf is an exact DD trick count, converted to IMPs or matchpoints (use_real_imp_or_mp). BEN's optional bidding trick estimators were trained on DD results (10M Pavlicek deals), and the default now uses real DD instead. Calibration on search-reached states was not studied.

**Search for training targets**

GIB: none; it does not learn (hand-built bidding database of about 3,000 rules plus search). BEN: search is play-time only. The nets are trained by supervised imitation of recorded games: card play on WBC expert play (play data in 'Jack' format, about 1.2M deals) with an LSTM, and since 0.9.0.0 a dense-plus-LSTM hybrid; bidding on about 1.25M deals bid by EPBot 8742/8744. No expert iteration or reanalyse. The only search-derived labels are the DD trick counts used to train the neural trick estimators. Measured (0.9.0.0 release notes, matches on the same 500 deals, new vs old play models): with PIMC plus DD choosing cards, +33 IMPs (not significant); with DD over samples, +16 IMPs (not significant); with the nets alone (play_nn_only), +735 IMPs, +1.47 IMP/board. The notes say the two versions are 'equal within what 1000 boards can show' once DD decides. So a much better policy net added nothing measurable once exact DD search picked the cards: the search dominated and the net only broke ties or filtered samples.

**Cheap search tricks**

GIB: partition search (transposition entries for sets of positions), iterative broadening so a low-width answer exists if time runs out, greedy pruning of dominated moves, and a fixed 50-deal sample. BEN: generate many cheap candidate deals and filter them with batched net calls; enumerate when 14 or fewer cards are unknown; autoplay singletons; a claim engine; PIMC capped at 3 s and 200 playouts; multithreaded DDS (auto thread count) and PIMC (12 threads); play-model predictions shared across the three sample checks; net batches padded to a few fixed sizes (memory); ONNX models; no sample generation when a bid is chosen without search. Release 0.9.0.0 made card play about 2x faster (36-37% less total thinking time), and DDS 3.1.0 is 22% faster. Selective use of the heavier engines: PIMC runs only within a trick window (default tricks 1-8, originally from trick 4 as declarer and trick 8 as defender).

### Cost and Scale

**Compute per decision**

GIB, on late-1990s hardware: 50 deals per decision. In the Bridge Master test on a 200 MHz Pentium Pro, GIB had 90 s for a whole deal (Bridge Baron had 10 s per card). Production SWO declarer play takes about 1 CPU minute per deal. At the par contest GIB used 500 deals and about 10 min per deal (humans had 90 min). A full-deal DD solve was about 18,000 nodes, about 1 s, and deal generation 1-2 s. BEN (README-speed and current config), card play: 200 samples from up to 5,000 generated per card; most cards under 0.1 s and about 30 s of play per board before PIMC; PIMC adds up to 3 s per card, about 10-20 s per board. BEN, bidding: about 1-2 s per bid with 200-sample search, about 0.1 s per bid without, 10-15 s per board. BEN, opening lead: about 1 s fast or 10-20 s for quality. The default config takes about 1.5 minutes per board in all, and sampling costs about 4 ms per sample (config comment). It runs on ordinary PCs and Macs (Windows 10/11, Mac M1/M2, Linux). One fix took declarer PIMC from 71 s to about 3 s per request on a 2-CPU server.

**Training compute**

GIB: no learning. BEN: supervised GPU training only. Play models: an epoch over about 1.2M deals takes about 20 s on a GPU ('well under a minute' on an RTX 4090). Bidding nets take 'several hours' (GPUs help little). Data: 1.25-1.26M EPBot-bid deals and a 588,735-deal tutorial bidding set; BBO's Ben used 100M ACBL hands. No self-play RL.

### Selective Search

**Which decisions and trigger**

GIB: every card is searched; declarer uses SWO/achievable sets and defense plain Monte Carlo. BEN: bidding search only when at least 2 candidate bids exceed a threshold that drops as the auction lengthens (0.10 down to 0.03), and no search when one bid is confident. Rescue bids need at least 15 samples and an expected gain of at least 500 points. Opening lead: the net's lead is taken outright above 0.999. Card play: DD for every non-forced card (singletons are autoplayed), PIMC only in a trick window (default 1-8), and SuitC for single-suit combinations. BBO Ben 1.2 (Nov 2024) used DD only 'when enough is known about the opponents' hands': late in the play, after a show-out, or after a very descriptive auction. That is a trigger based on how well the hidden information is determined.

### Results

**Strength gain from search**

GIB on Bridge Master's 180 declarer problems: Bridge Baron 6 solved 33 (18.3%), GIB with plain Monte Carlo 100 (55.6%), and 116 (64.4%) with 100 samples, more time and hand-made bid explanations. With the strategy-fusion fix (SWO plus achievable sets), per level 1-5: 36, 34, 34, 31, 28 of 36 vs Monte Carlo's 31, 23, 12, 21, 13. Par contests: 1998, 11/12 vs 5/12; 1990, 14/18 vs 8/18 (Bridge Baron 0 in both). In play, SWO beat Monte Carlo GIB by about +0.1 IMP/deal. Forrester reported GIB solving 68% of a similar problem set at 20 s per play and 74% at 30 s. GIB has no no-search baseline, since it has no policy. BEN: no published match of search vs net alone was found in the docs I read; the docs say the play net 'is not good enough to stand alone'. In bidding, a larger net gave +0.15 IMP/board over 500 boards (within noise). Long et al., synthetic trees in the Skat region: PIMC is about 0.4 points/game better than random against Nash. Kuhn poker vs Nash: PIMC -0.056 as P1 and +0.056 as P2 (equal to the Nash values), random -0.161 and -0.130.

**Evaluation protocol and power**

GIB: one deal's standard deviation is about 5.5 IMPs. An expert is about 1.5 IMP/deal better than an average club player, and the world's best about 0.5 better still. Seeing 0.1 IMP/deal at 2 SE therefore needs about 12,000 deals (my arithmetic). Problem sets (Bridge Master 180, par contests of 12 and 18) were used for their higher signal-to-noise; knockout matches were 48-64 deals (1.0-2.6 SD). BEN: version matches on the same 500 deals, and 96-board matches vs WBridge5 through the Blue Chip table-manager protocol; +16/+33 IMPs over 500 deals reported as not significant. Long et al.: 10,000 synthetic trees x 2 seat-swapped games per parameter triple.

**Exploitability probe**

Long et al., Kuhn poker best response: PIMC gets -0.083 as P1 and -0.166 as P2 (Nash values -0.056 and +0.056), so as P2 it is exploitable by about 0.22 bets/game; random gets -0.417 and -0.500. They name exploitability in larger games an open issue. GIB and BEN: no probe. (GIB's Borel bidding exploiting its own database gaps is self-exploitation, the reverse problem.)

**Deck specificity**

No decks. The analogue is system specificity. BEN's bidding nets are tied to a bidding system (GIB-BBO 2/1, SAYC, 21GF, Moscito, Precision and others), each retrained on EPBot auctions. Card play uses 8 nets: lefty, dummy, righty and declarer, each in notrump and suit versions. GIB's ~3,000-rule database was being moved from Standard American to Moscito Byte. The search part is system-agnostic.

**Known failures**

(1) Strategy fusion and deferred guesses: GIB's four-line example; PIMC makes no information-gathering plays. Fix: achievable sets plus SWO for declarer (+0.1 IMP/deal); defense was left as Monte Carlo. (2) Opponent omniscience and non-locality: double dummy assumes every seat sees all cards. BEN's TODO cites old GIB defenders switching suits after declarer discards dummy's ace, because they cannot reason 'declarer would never do that with that hand', and DD declarers taking needless finesses. Deceptive play that makes defence hard is not rewarded. BBO's later fix: neural play and rollouts. (3) Borel bidding instability: GIB over-exploited bugs and gaps in its own rule database, and partners over-compensated for a conservative database. Fix: repair, gap detection, and a bid-closeness restriction. (4) Recursive viewpoint modeling cost 0.05 IMP/deal because samples had to shrink. (5) Sample starvation in long or competitive auctions and after preempts. BEN relaxes thresholds, trusts the net or PIMC more (PIMC weight 0.75 after a preempt), and skips the last bidding round when sampling. (6) BEN bugs that silently cost IMPs: Keras input-order changes made lead models near-random (52.9% to 9.6% on training leads); a lead chosen on 20 samples instead of 200 led the 10 from A10985 and let 4S make; a trump-draw tie went to a side suit and 11 tricks became 10; rollouts had vulnerability swapped and fourth seat never opening; Linux PIMC scored every card as 0 tricks from 0.8.8.0 to 0.8.8.7; memory grew with every new batch size. (7) BEN cannot use or read defensive signals or bid explanations. (8) DD 'always finds the queen': SuitC overrides. (9) Long et al.: PIMC is poor when leaf correlation and disambiguation are low (poker-like), and exploitable (Kuhn). (10) Computer championships trusted programs not to peek, with no technical enforcement.

### Fair Play

**Hidden info leak safeguards**

GIB era: at the 1998 and 2000 World Computer Bridge Championships each machine played two hands and 'the competitors [were] trusted not to cheat by peeking'. From 2001 each computer played one seat, still with no technical prevention of networked leaks. GIB builds deals only from constraints on what it has seen. BEN (from code reading, not documented as a safeguard): each bot object is built with only its own hand and the public dummy hand. Samplers draw only the unseen cards (52 minus own, dummy and played cards). The Blue Chip table-manager protocol sends each seat only its cards, and the API rejects impossible deals. No leak tests are documented.

### Not confirmed

- opponent_decklist_assumption
- opponent_observation_in_simulation
- training_throughput_vs_search_tradeoff
- laptop_feasibility
- results_vs_humans_or_baselines
- rng_and_seed_isolation
- relevance_to_our_setup

<a id="item-15"></a>
## 15. PIMC fixes (alpha-mu, EPIMC, mixed beliefs)

*Determinization*

### Basic Info

**Name**

PIMC fixes from the Paris-Dauphine (LAMSADE) group: alpha-mu (αμ; Cazenave & Ventos 2019/2020, plus 'Optimizing αμ', Cazenave, Legras & Ventos 2021), Extended PIMC / EPIMC, 'PIMC with Postponing Reasoning' (Arjonilla, Saffidine & Cazenave, IEEE CoG 2024), and the mixture of public and private belief distributions (Arjonilla, Saffidine & Cazenave, IEEE CoG 2023, arXiv 2405.14346)

**Game**

αμ: Contract Bridge card play, with αμ as declarer only. The contract is fixed at 3NT (1NT-pass-3NT auction) in the first paper and at 3NT and 7NT in 'Optimizing αμ'. Full 52-card deals and reduced 36- or 32-card deals. Defense is PIMC, WBridge5 (2016-2018 World Computer Bridge champion) or a double-dummy solver. EPIMC: five OpenSpiel games. (1) A small two-player trick-taking 'Card Game': 22 of 52 cards public, 6 hidden, 8 dealt to each player, follow suit, win with at least half the tricks. (2) Battleship 3x3 with two ships. (3) Dark Chess 4x4. (4) Phantom Tic-Tac-Toe. (5) Dark Hex 4x4, or 3x3 for the costly ablations. The abstract names Bridge and Skat as motivation, but neither was tested. Mixture: Liar's Dice (2, 3 or 5 dice), Leduc Poker and a small trick-taking Card Game with 10 or 20 cards, all in OpenSpiel.

**Hidden information**

Bridge declarer: how the defenders' 26 cards are split between the two 13-card hands. Declarer sees its own hand and dummy. Possible worlds must fit the auction (contract) and the defenders' observed discards (sluffs and voids). EPIMC games split into two groups. Games whose observations are mostly public (the trick game, where 6 cards stay hidden and the opponent holds 8; Battleship ship placement) and games with private observations (Dark Chess, Phantom TTT and Dark Hex, where the opponent's pieces and moves are unseen and information sets are huge). Mixture: the opponent's dice in Liar's Dice, one private card each in Leduc, and the opponent's hand plus 2 to 6 hidden cards in the card game.

**Sources**

- https://arxiv.org/pdf/1911.07960 (Cazenave & Ventos, 'The αμ Search Algorithm for the Game of Bridge'; full text read: algorithm, Tables 1-2, conclusion)
- https://ar5iv.labs.arxiv.org/html/2101.12639 (Cazenave, Legras & Ventos, 'Optimizing αμ'; read: optimizations, timing tables, 7NT matches vs WBridge5 and PIMC, leaf parallelization)
- https://www.lamsade.dauphine.fr/~cazenave/papers/OptimizingAlphaMuCoG2021.pdf (author copy; filename indicates CoG 2021; not opened)
- https://arxiv.org/pdf/2408.02380 (Arjonilla, Saffidine & Cazenave, 'Perfect Information Monte Carlo with Postponing Reasoning' (EPIMC); full text including appendix read)
- https://api.crossref.org/works/10.1109%2FCOG60054.2024.10645574 (Crossref record confirming EPIMC at IEEE CoG 2024)
- https://arxiv.org/pdf/2405.14346 (Arjonilla, Saffidine & Cazenave, 'Mixture of Public and Private Distributions in Imperfect Information Games'; full text read, including Tables I-II)
- GitHub search via gh for EPIMC, alpha-mu and the authors' repositories: no official code found

### Search Method

**Search family**

All three are PIMC/determinization methods. αμ: determinized minimax over a fixed set of sampled worlds. Max (declarer) must play the same move in every world still valid at its node, which is vector minimaxing in the style of Frank & Basin. Min (defense) is assumed to have perfect information and picks its best move separately in each world. Node values are Pareto fronts of 0/1 win vectors indexed by world, which handles non-locality. Search runs M Max moves deep; αμ with M=1 is exactly PIMC. EPIMC: PIMC whose perfect-information leaf evaluation is postponed to depth d. Each sample draws one world and one random action path of length d through both players' moves, scores the leaf with a perfect-information evaluator (random rollout or alpha-beta), and accumulates the result into an explicit infostate-level subgame U. After the budget, U is solved with an algorithm that does not fuse strategies: Information Set Search (minimax over infostates, the default) or CFR+ (1,000 iterations). d=1 is PIMC. Mixture: not a new search. It changes the belief distribution from which PIMC (alpha-beta leaves) and IS-MCTS (random rollouts) draw worlds.

**Search unit and horizon**

αμ: one card per decision. The search looks ahead M Max (declarer) moves; Min moves do not use up depth, because searching one Min move deeper gives the same result as the double-dummy value. At depth M each world's leaf is solved exactly to the end of the hand by DDS and scored 1/0 for making or failing the contract. Only the probability of making the contract is maximized; overtricks are ignored. Iterative deepening over M with a transposition table. M=1-3 tested in the first paper and 1-4 in 'Optimizing αμ'. EPIMC: one action per decision; the subgame spans d plies (1-3 tested, default 3) through both players' moves, and leaves are random rollouts (default) or alpha-beta minimax to the terminal state. Mixture: standard PIMC (each root action, then alpha-beta to the end) and IS-MCTS (UCB tree, random rollouts to the end).

**Opponent decklist assumption**

Not applicable. All tested games use a fixed, fully known card set or dice. The only analogue is αμ restricting worlds to deals consistent with the auction (contract), a hard filter rather than a learned or meta prior. No experiment varies what is assumed about the opponent's card pool.

**Strategy fusion and fixes**

This is the core topic of the αμ and EPIMC papers. αμ example: with ♠KJ107 opposite ♠A986, PIMC 'knows' the queen finesse always works and counts 4 spade tricks, which are really about 50%. αμ forces the declarer to play one move across all valid worlds for M moves, removing declarer strategy fusion within the horizon. Pareto fronts fix non-locality (a locally best move at one node can block the global optimum). It is exact only when searched to terminal over all worlds; otherwise it is a heuristic. Fusion beyond depth M remains because the leaves are double-dummy. Measured: αμ changed PIMC's move in only 169-388 of 13,000 decisions (1.3-3.0%), for gains of +0.8 to +2.8 points in contract-making rate (details under strength_gain_from_search). EPIMC: defines SF(π) as the number of infostates in which a policy differs across indistinguishable histories. Proves that raising depth d never increases SF, that some deeper d strictly reduces it whenever SF > 0, and that full depth removes it in finite games. Empirically, depth helped only in private-observation games. Depth also need not change the final move (Dark Hex at 1,000 s: d=2 and d=1 perform the same). Fusion can even be helpful: in Dark Chess against IS-MCTS, d=2 scored below d=1. Mixture: targets a different PIMC flaw. Sampling only worlds consistent with your own private information means PIMC never bluffs (a lie always fails in every sampled world), its actions reveal its hand, and it ignores worlds the opponent still considers possible. Mixing in the public belief fixes this at some cost in decision relevance.

**Pimc property measurements**

Leaf correlation, bias and disambiguation (Long et al. 2010) are not measured in any of the three papers. Proxies: (1) EPIMC classifies games by whether observations are public or private and shows that depth matters only for private ones. (2) αμ's rate of disagreement with PIMC is 1.3-3.0% of declarer decisions in balanced 3NT deals. (3) The mixture paper measures how much PIMC reveals with the True State Sampling Ratio (TSSR, from Solinas et al. 2019). With the private belief (λ=0), an observer is up to 10x more likely than uniform to guess the true state in Liar's Dice with 2 dice, and up to about 2x in Leduc and the card game. PIMC leaks more than IS-MCTS (2.2x vs 1.3x in Leduc at λ=0). Not broken down by decision type.

**Opponent model in search**

αμ: the defense is omniscient minimax. At Min nodes each world takes the minimum over Min's moves separately, so the defense effectively sees the declarer's cards in every world. The experiments' real opponents are PIMC defenders with 20 worlds (also WBridge5 and DDS in 'Optimizing αμ'). EPIMC: within the d-ply subgame, both players are solved at the infostate level by Information Set Search or CFR+. Beyond depth d, random rollouts (both players random) or perfect-information alpha-beta. Mixture: PIMC uses alpha-beta, so the opponent is a perfect-information minimizer; IS-MCTS uses UCB statistics on infostate nodes with random rollouts.

**Opponent observation in simulation**

αμ deliberately assumes opponent omniscience: the defense acts on the full sampled world. The authors call this a conservative simplification and list exploiting the defense's incomplete information as future work. Their hand where PIMC throws away the ♠K because double-dummy play always drops it under the Ace is an example of the cost. EPIMC: inside the subgame the opponent's choice is tied to its own infostate (ISS or CFR+ work on infostates), so up to depth d the simulated opponent acts on its own view. After depth d, play is on the full world (perfect-information rollouts). Mixture: within each sampled world the PIMC opponent acts on the full world; the public-belief component instead models what the opponent can know about the searcher.

**Depth and leaf evaluation**

αμ: exact double-dummy leaves (Haglund's DDS, alpha-beta with partition search). Depth: M=2 and M=3 beat M=1, and M=3 was not always better than M=2 (52 cards, 20 worlds: 63.0% at M=2 vs 62.0% at M=3). 'Optimizing αμ': win rate against WBridge5 plateaus as worlds grow from 20 to 320. PIMC's plateau is lower than αμ's with 2 or more Max moves, and going from 2 to 3 or 4 Max moves gave no further gain. At equal thinking time, 2 Max moves beat PIMC with 320 worlds (read from figures). EPIMC: the default leaf is a random rollout. Compared with alpha-beta minimax leaves, results were mixed: minimax was better in Dark Hex 3x3 (about 70% vs about 50%) and worse in Phantom Tic-Tac-Toe. Depth 3 was best. In Dark Chess at 100 s per move vs a 1 s PIMC, win rates were 80%, 65% and 45% at d=3, 2 and 1. At 1,000 s, d=3 won close to 100% in Dark Hex and Dark Chess. No value networks are used; the EPIMC authors suggest a net could replace rollouts.

**Action factoring for multiselect**

Not addressed: all actions are single cards or single moves. αμ reduces branching by treating equivalent cards (consecutive ranks in one hand) as one move ('equivalent cards and partitions'). EPIMC explores one random action per ply per sample to avoid evaluating |A|^d leaves per world.

**Sample sharing and variance reduction**

αμ: every candidate move is scored on the same fixed world set, and vectors and Pareto fronts compare moves world by world (common random worlds). Experiments use duplicate scoring: all programs play the same 500 deals with the same seed per deal. Deals were kept only if PIMC wins them 30-70% of the time, because always-won or always-lost deals cannot separate programs. Doubling worlds from 20 to 40 moved PIMC from 60.2% to 62.4% but αμ M=3 only from 62.0% to 63.2%, and returns flatten up to 320 worlds. EPIMC: one world and one random path per iteration, so actions are not compared on shared worlds; the subgame's leaves store averaged evaluator scores. Mixture: 1,000 worlds per decision, with repeated runs until the policy changes by less than 1%.

**Search regularization to blueprint**

None; there is no blueprint policy. Closest mechanisms: αμ's root cut stops iterative deepening when a move at depth M ties the best probability from depth M-1, because deeper search can only lower values under strategy fusion. In effect, αμ keeps PIMC's choice unless deeper search finds something strictly better, which happened in only 1.3-3% of decisions. In the mixture paper, λ acts as a regularizer toward the public belief, not toward a policy.

### Net Integration

**Policy prior use**

None; no neural nets or learned policies. αμ orders moves with the transposition table's previous best move plus DDS's internal move ordering. EPIMC chooses subgame actions uniformly at random. IS-MCTS uses UCB with an exploration constant (1.0 in EPIMC, 0.7 in the mixture paper).

**Value net use**

None. Leaves are exact double-dummy results (αμ), random rollouts or alpha-beta (EPIMC, PIMC in the mixture paper). The EPIMC authors name a neural leaf evaluator and an inference system as future work.

**Search for training targets**

Not used. All three are online, play-time-only algorithms. EPIMC stresses that it has no initial cost, unlike methods that need trained nets or abstractions. No expert iteration, distillation or reanalyse is tried, so there is no measured train-time effect.

**Cheap search tricks**

αμ: a transposition table with iterative deepening plus early cuts (a Min node whose front is dominated by the parent Max node's front is pruned) and root cuts. These made M=3 search 15x faster with the same move: 18.678 s to 1.228 s per move, against 0.096 s for M=1 (PIMC). 'Optimizing αμ' adds tracking of useful worlds (worlds already lost are dropped from leaf solves), world cuts (stop at 0 or 1 useful worlds), empty entries, cut on win and a deep α cut, without changing results. Gains were about 2.9-3.4x: 52 cards, 20 worlds, M=3 went from 3.020 to 1.032 s per move; 32 cards from 2.016 to 0.605 s with 20 worlds and from 4.381 to 1.297 s with 40 worlds. Useful-world tracking was the biggest single item (removing it gives 3.230 s). OpenMP parallel double-dummy solves at the leaves gave about 2x on 6 threads (M=2, 80 worlds: 0.333 to 0.152 s). EPIMC: one action per sample, ISS instead of CFR+, and random rollouts instead of minimax, all for speed; single CPU.

**Training throughput vs search tradeoff**: Not applicable: nothing is trained.

### Cost and Scale

**Compute per decision**

αμ (first paper, hardware not stated; 52 cards, 20 worlds): M=1 0.096 s per move; M=2 0.363 s with TT and both cuts (1.306 s without); M=3 1.228 s with them (18.678 s without). 'Optimizing αμ': 52 cards, 20 worlds, M=3 1.032 s. Leaf-parallel on 6 threads: M=1 with 160 worlds 0.078 s; M=2 with 80 worlds 0.152 s. EPIMC: budgets of 0.1-100 s per move (up to 1,000 s for Dark Hex and Dark Chess) on a single Intel Xeon Gold 5218 CPU core; the opponent PIMC got 1 s. Mixture: 1,000 sampled worlds per decision, recomputed until stable (offline analysis, not timed).

**Laptop feasibility**

Play time: all three are CPU-only and single-threaded in their papers, so they fit a laptop structurally. αμ's speed depends on a fast exact leaf solver (DDS solves a world in milliseconds). OPTCG has no double-dummy solver, so each world's leaf would be a Rust rollout to the end of the opponent's turn scored by the PPO value head (~0.63 ms per call). αμ's cost grows roughly as (own options)^M x worlds: about 4x for M=2 and about 13x for M=3 in Bridge, after cuts. A two-decision Rocks plan (2-4 options each, 16-32 worlds) is about 64-512 leaf value calls, roughly 0.04-0.3 s unbatched plus 7 µs Rust copies: feasible for selected counter and block decisions. EPIMC needs many samples to fill a d=2-3 subgame (seconds to minutes even in 4x4 games), so it is only viable for rare decisions. The public or mixed belief needs one PIMC per possible own infostate, which is impossible to enumerate for an OPTCG hand. Only a sampled approximation (sometimes redraw Rocks's own hand in the opponent's view of the world) is feasible. Training: nothing to train.

### Selective Search

**Which decisions and trigger**

Every decision is searched in all three papers; no trigger study. Implicit lessons: (a) αμ deviates from PIMC in only about 1.3-3% of declarer decisions, so deeper fusion-free search pays off only at a few critical decisions, and the root cut makes deeper search cheap when it cannot help. (b) The mixture paper finds the best λ depends on game position: separate λ for the first and second actions beat a single λ. Best schedules were {0.6, 0.2} for PIMC and {0.0, 0.6} for IS-MCTS in Liar's Dice with 2 dice. In Leduc, dropping private information hurts more in round 2 than round 1 (IS-MCTS: 1.17 for {0.0, 1.0} vs 1.88 for {1.0, 0.0}; lower is better).

### Results

**Strength gain from search**

No net is involved, so all gains are measured against PIMC (depth 1) rather than against a policy. αμ vs PIMC, as declarer vs two PIMC defenders, 500 balanced 3NT deals, 13,000 decisions. 52 cards, 20 worlds: M=1 60.2%, M=2 63.0% (+2.8), M=3 62.0% (+1.8). 52 cards, 40 worlds: 62.4%, 62.4%, 63.2% (+0.8). 36 cards, 20 worlds: 46.4%, 47.8%, 48.2% (+1.8). 'Optimizing αμ', 7NT, 10,000 duplicate deals, reported as the share of differing deals won. αμ vs PIMC as declarers: 0.551 (σ 0.018) with PIMC defense, 0.569 with WBridge5 defense, 0.647 with DDS defense. αμ vs WBridge5 as declarers: 0.567 with PIMC defense, 0.697 with DDS defense, 0.428 with WBridge5 defense. EPIMC vs a 1 s PIMC: Dark Chess at 100 s: d=3 80%, d=2 65%, d=1 45%. At 1,000 s, d=3 is close to 100% in Dark Hex and Dark Chess. No gain from depth in the trick-taking Card Game or Battleship. EPIMC at d=3 beat IS-MCTS on all benchmarks, and d=2 matched or beat IS-MCTS in Dark Chess and Phantom TTT (figures only, no tables). Mixture, expected utility of an exact best responder (lower is better), PIMC: Liar's Dice 2 dice 0.300 at λ=0, 0.281 at λ=0.6 (best), 0.382 at λ=1. Liar's Dice 3 dice: 0.313, 0.235 at λ=0.4 (25% less exploitable), 0.458. Leduc: 0.622 at λ=0, 0.616 at λ=0.1, 1.611 at λ=1. IS-MCTS: λ=0 best (Leduc 0.797 vs 2.326 at λ=1). Win rate vs PIMC (1,000 games, ±3.1% 95% CI): λ from 0 to 0.5 ties λ=0 everywhere. λ=1 collapses: PIMC in Liar's Dice 3D from 48.6% to 27.8%; PIMC in Card Game 20C from 53.7% to 23.5%; IS-MCTS in Card Game 20C from 36.5% to 20.8%.

**Results vs humans or baselines**

No games against humans. αμ ('Optimizing αμ') outscored WBridge5, the 2016-2018 World Computer Bridge Championship winner, as 7NT declarer when the defense was PIMC (0.567) or DDS (0.697). It lost (0.428) when WBridge5 defended; the authors guess WBridge5 partly models itself as the defense when declaring. EPIMC was compared with IS-MCTS (exploration 1), Online Outcome Sampling (OOS, information-set targeting), Furtak & Buro's recursive PIMC (IIMC, 5 samples at level 2) and random. EPIMC and IS-MCTS were best, OOS and IIMC poorer, though IIMC came close in Battleship. Mixture: compared only within PIMC and IS-MCTS against a PIMC opponent and an exact best responder.

**Exploitability probe**

Mixture paper: yes. An exact best responder that knows the algorithm's full policy and infers the true infostate was computed for Liar's Dice (2 and 3 dice) and Leduc, for PIMC and IS-MCTS. Findings: private-belief PIMC leaks enough to be exploited in Liar's Dice, where λ around 0.4-0.6 is clearly less exploitable. Where little is revealed (Leduc, IS-MCTS), λ near 0 is best, and the fully public belief is always worst. No best-response probe for αμ or EPIMC.

**Deck specificity**

Not applicable: fixed card sets. Settings are game-specific instead. αμ was tested only on 3NT and 7NT declarer play (not on defense, other contracts or real scores). The best λ in the mixture depends on game and algorithm: about 0.4-0.6 for PIMC in Liar's Dice, about 0-0.1 for Leduc and for IS-MCTS. EPIMC's depth helps only in games with private observations.

**Known failures**

(1) αμ assumes an omniscient defense, so it cannot plan to exploit defenders' ignorance. Cause: Min picks its best move per world. Not fixed; listed as future work. In the WBridge5-defended match αμ lost (0.428). (2) αμ's gains are small and noisy: it changes PIMC's move only 1.3-3% of the time, M=3 was sometimes worse than M=2 (62.0 vs 63.0), and 3-4 Max moves add nothing over 2. Cause: PIMC is already strong as declarer, and fusion remains beyond depth M. (3) αμ optimizes only win/loss, not overtricks or real scores. (4) αμ does not infer from defenders' card choices (Gitelman's 6NT example) and misses rare worlds that are never sampled (the authors' safety-play example). Cause: rejection sampling under hard constraints only. (5) EPIMC brings no gain in public-observation games, including its trick-taking Card Game and Battleship. Trick-taking card games are the domain where PIMC is already near its ceiling. Cause: little strategy fusion when most information becomes public. (6) EPIMC at d=2 lost to d=1 against IS-MCTS in Dark Chess, because the fused strategy happened to do well against IS-MCTS. Lower measured strategy fusion is not monotonically stronger. (7) EPIMC with CFR+ was too slow for Dark Hex 4x4, and larger d needs many more samples to estimate the subgame. (8) Mixture: the fully public belief (λ=1) loses heavily to a non-exploiting opponent (up to -30 points), because decisions stop fitting the actual hand. It also needs one PIMC per possible own infostate, which is intractable in large games, and was tested only on tiny games.

### Relevance

**Relevance to our setup**

Rocks's counter and block choices happen inside the opponent's attack sequence. The decision that matters is usually a short own plan: counter now or hold, then counter or block again on the next one or two attacks this turn, scored at the start of Rocks's next turn. Four lessons map onto the Rust seat-copy setup. (a) αμ is the right shape for Rocks's own later decisions. Flat PIMC over Rust redraws is already fusion-free at the root if every counter option is scored on the same set of worlds (common worlds, as αμ does with world-indexed vectors). Fusion comes back if Rocks's later counters inside a world are chosen by maximizing over that world. αμ's fix: enumerate Rocks's plans (option now x option at the next attack), require the same plan in every world where Rocks's observations are identical (group worlds by what Rocks has seen when its next choice arrives), score each world's leaf with the PPO value head, and pick the plan with the best average. With 2-4 options per step, M=2, and 16-32 worlds this is 64-512 value calls (about 0.04-0.3 s unbatched): fine for selected decisions. Bridge says M=2 captures most of the gain and M=3+ adds nothing. The cheaper alternative, letting the PPO policy make Rocks's later decisions from its own seat view, is also fusion-free but inherits the policy's own mistimed counters. (b) αμ's omniscient defense is the trap to avoid. A minimax or omniscient attacker who sees Rocks's hand and life routes attacks around held counters, so holding counters looks worthless and spending early looks right, the exact observed failure (spent at 4-5 life, 2,000 short on the final hit). The simulated opponent must act through the PPO policy on its own seat view, which EPIMC does at the infostate level inside its subgame. (c) EPIMC says depth only pays where private observations dominate. The value of a held counter is private to Rocks, but the horizon matters more than generic depth: run the lookahead to the end of the opponent's turn, which is also where Long-style correlation is lowest. (d) The mixture paper says beliefs about what the opponent knows matter for not being read. If Rocks's search only samples worlds where the opponent 'knows' Rocks's real hand, Rocks becomes predictable. A small λ (sometimes redraw Rocks's own hand when building the opponent's view of the world) cost nothing for λ up to 0.5 against non-exploiting opponents. It is low priority against the human, but a clean way to stop the search treating the attacker as reading Rocks's counters. The one thing to copy: αμ's 'one move for all indistinguishable worlds' rule applied to a two-step Rocks plan (counter or block now, and at the next attack), evaluated world by world on a shared set of Rust redraws with the opponent acting from its own seat view, instead of re-optimizing Rocks's later choices per sampled world.

### Not confirmed

- year_and_authors
- code_engine_availability
- hidden_card_sampling
- chance_nodes
- training_compute
- evaluation_protocol_and_power
- hidden_info_leak_safeguards
- rng_and_seed_isolation

<a id="item-16"></a>
## 16. Skat (Kermit), learned card inference and GO-MCTS

*Determinization*

### Basic Info

**Name**

The University of Alberta Skat line: Kermit (PIMC cardplay with bid- and declaration-based inference plus a human-data bidding evaluator; Buro, Long, Furtak & Sturtevant, IJCAI 2009); Long et al. 2010's PIMC-property measurements on Skat; learned card-location inference (CLI/BDCI; Solinas, Rebstock & Buro, AAAI 2019) and Policy Based Inference (PI; Rebstock, Solinas, Buro & Sturtevant, IEEE CoG 2019) inside Kermit's PIMC; and GO-MCTS, Generative Observation MCTS (Rebstock, Solinas, Sturtevant & Buro, arXiv 2404.13150, 2024), which plans over the searcher's observation sequences with a GPT-2-style transformer so no hidden states are sampled

**Game**

Skat: 3 players, 32-card deck, 10 cards each plus a 2-card face-down skat. Three phases: bidding; the soloist picks up the skat and discards 2 (66 discard options) or plays 'hand'; declaration (4 suit games, grand, null, plus modifiers); then 10 tricks of cardplay, soloist vs two cooperating defenders. Scoring uses tournament points (Fabian-Seeger: win = game value + 50, loss = -2x value - 50). GO-MCTS was also tested on Hearts (4 players, 52 cards, passing phase, OpenSpiel rules without the J♦ variant) and The Crew: The Quest for Planet Nine (cooperative, 4 players, 40 cards, all 50 missions). Kermit's 2009 paper also covers full games including bidding.

**Hidden information**

The other players' hands: 20 unseen cards for the soloist; for a defender, 20 cards plus the 2-card skat the soloist discarded into. A defender leading the first trick has over 42 million states in its information set (C(22,10)·C(12,10) = 42,678,636). Counting the soloist's pre-pickup hand, a pre-cardplay information set reaches 2.8 billion states. Information is revealed by bids (bid magnitude implies jack multipliers), the declared game, voids shown by not following suit, and every card played. Long et al. measured disambiguation df ≈ 0.6 per own move. Hearts: an information set of over 8 x 10^16 after the deal. The Crew: partners' hands, with limited communication tokens.

**Sources**

- https://cs.du.edu/~sturtevant/papers/skat.pdf (Buro, Long, Furtak, Sturtevant, IJCAI 2009 Kermit paper; full text read: bidding evaluator, PIMC enhancements, inference formulation, Tables 1-2)
- https://ijcai.org/proceedings/2009/236 (IJCAI 2009 proceedings record)
- https://cdn.aaai.org/ojs/7562/7562-13-11092-1-2-20201228.pdf (Long, Sturtevant, Buro, Furtak, AAAI 2010; read: Skat endgame CFR comparison, Skat and Hearts measurements of leaf correlation, bias and disambiguation, Kuhn poker)
- https://arxiv.org/pdf/1903.09604 (Solinas, Rebstock, Buro, AAAI 2019, learned card-location inference; full text read: Eq. 1, features, TSSR, Table 3 tournaments, timing)
- https://arxiv.org/pdf/1905.10911 (Rebstock, Solinas, Buro, Sturtevant, CoG 2019, Policy Based Inference; full text read: Algorithm 1, TSSR estimator, Tables III-V, including the cheating-inference control)
- https://ar5iv.labs.arxiv.org/html/1905.10907 (Rebstock, Solinas, Buro, 'Learning Policies from Human Data for Skat'; read: network sizes, training samples and accuracies, bidding and cardplay results vs Kermit, timing)
- https://arxiv.org/pdf/2404.13150 (Rebstock, Solinas, Sturtevant, Buro, GO-MCTS; full text read, including supplementary model configuration, Algorithm 3 and tournament settings)
- https://arxiv.org/abs/2311.14651 (Solinas et al., NeurIPS 2023 History Filtering; abstract only, cited by GO-MCTS for the intractability of generating consistent states)
- https://era.library.ualberta.ca/items/ea95bd12-3066-4cde-aa69-2e91df75c00f (Rebstock MSc thesis 2019 record; metadata only)
- Furtak 2013 PhD thesis 'Symmetries and Search in Trick-Taking Card Games' (Chapter 9, IIMC in Skat): the UAlberta repository returned HTTP 403, so it was not read

### Search Method

**Search family**

Kermit: PIMC/determinization. Sample worlds (weighted by inference), solve each open-handed with a fast alpha-beta 'double dummy' search, and play the root move most often found best (the 2009 description). Later Kermit versions use IIMC, Furtak & Buro's recursive PIMC, in which move values come from playouts by a PIMC-based player instead of a perfect-information solve. Bidding uses expectimax over a learned 10+2 hand evaluator (no game-tree search of cardplay). Solinas/Rebstock 2019: the same Kermit PIMC with a better sampling distribution (learned inference); the search is unchanged. GO-MCTS: single-agent UCT over the searcher's own observation histories, which are exactly its information sets. All other players and chance are folded into a learned generative model, so the game becomes an MDP whose states are observation sequences. No hidden state is ever drawn, and the result is a best response to the modeled policies rather than an equilibrium.

**Search unit and horizon**

Kermit cardplay: one card per decision, and each sampled world is searched to the end of the hand (at most 10 tricks) by exact alpha-beta. Leaves are the hand's outcome for the soloist; null-game leaves add node depth so losses are delayed and wins hurried. Kermit bidding: a 2-level expectimax tree. Chance over the 231 possible skats, then max over pick-up or hand, 6 game types and 66 discards, with up to 92,862 leaves scored by the learned 10+2 win-probability evaluator in a fraction of a second. GO-MCTS: one action per decision. The tree is built over own decisions; between them, the transformer samples every other player's next observation. On expansion, legal actions with policy probability above the threshold are added and initialized with the transformer's predicted value. A rollout then samples up to Nsteps own moves (Skat 5, Hearts 2, Crew 5) from the transformer before stopping. The leaf is scored by the transformer's outcome head, or by the true outcome if terminal. 100 runs per decision in Skat and Hearts, 50 in The Crew.

**Hidden card sampling**

Kermit Inference (KI). As soloist: sample worlds uniformly without replacement from those consistent with voids and the soloist's own knowledge (about 3,200 configurations). Weight each by P(h1|bid1)·P(h2|bid2), the probability of each opponent's reconstructed 10-card bidding hand given its bid. Hand features (suit lengths, high-card distribution) are treated as independent, with frequencies estimated from generated bidding data. Then normalize and sample worlds for PIMC. As defender: the same, but conditioned on the announced contract via the 10+2 evaluator and over all possible soloist discards. No inference from cardplay. KI saturates at about 160 evaluated worlds per move (Furtak & Buro 2013). Learned card-location inference (CLI/BDCI, Solinas 2019): a fully connected net per game type, trained on 20 million human games, outputs a 32x4 matrix of location probabilities (3 hands or the skat) for every card. Inputs: own hand, skat, played, lead and sloughed cards per player, voids, bid type and magnitude buckets, soloist, trump, current trick and the full 24-step cardplay history. A world's probability is the product of its cards' location probabilities (independence assumption). It is computed for every state in the information set (up to 42 million, about 2 s), with a single net forward pass per information set. Then 80, 160 or 320 worlds are sampled for PIMC, and only tricks 1-8 are modeled. Policy Based Inference (PI, Rebstock 2019): Bayesian reach probability. For each candidate world, multiply the probability of every opponent's and partner's past action under a human-imitation policy net evaluated on that world from the acting player's own view, computed per decision type. Bids are abstracted to maximum bids; when only a pass is seen, the probability of all bids above the pass value is summed. Chance and own actions count as 1. Because information sets reach 2.8 billion states, k = 20,000 (PI20) or 100,000 (PI100) card configurations are sampled first, then reach probabilities are normalized over that subset and Kermit's PIMC samples from it. PIF20 samples full states, including the soloist's pre-pickup hand. GO-MCTS: no hidden-card sampling. The transformer directly samples the next observed token (another player's card or bid) given the searcher's observation history. At terminal histories the program tries to reconstruct a consistent original deal and checks legality. Illegal runs are penalized (µ = 0.01) and not counted as visits, because generating only legal observations is intractable in general (History Filtering, NeurIPS 2023).

**Opponent decklist assumption**

Not applicable: Skat uses one fixed 32-card deck known to everyone. The analogue is hand-composition priors conditioned on public actions: bid- and contract-conditioned priors (KI), learned per-card location nets (CLI) and policy likelihoods (PI). Measured effect of adding that prior to the same PIMC (Kermit 2009 cardplay, 1,600 games, 36-game series averages): Kermit(SD) 996 vs no-inference Kermit(NI) 779. Adding defender inference mattered most (SD 986 vs soloist-only S 801); soloist inference added less (SD 861 vs defender-only D 820).

**Strategy fusion and fixes**

Kermit's PIMC solves each world as if all hands were visible, so it fuses strategies and assumes the other players see everything. The authors flag null games: double-dummy search nearly always predicts a soloist loss because the defenders 'see' the weakness, while humans often win them. Fix in bidding: learn the hand evaluator from 22 million human outcomes instead of DDS values. Cardplay stayed PIMC, and 'take opponent ignorance into account' is listed as future work. Long et al. 2010 sized the cost in Skat: about 15% of games are still undecided with three tricks left. On 3,000 such endgames PIMC lost 0.42 tournament points (TP) per deal against a CFR solution, which is 0.063 TP per deal overall, or 11.3 TP over a 180-deal tournament against a TP standard deviation of 778. Their verdict: fusion hardly matters for Skat results. IIMC (Furtak & Buro 2013) is the in-family fix, and per EPIMC's citation it became Kermit's state-of-the-art cardplay. GO-MCTS avoids strategy fusion and non-locality by construction, since tree nodes are the searcher's own observation histories. It trades them for model error, which can compound, and for generated illegal histories, and it is a best response to fixed modeled policies rather than an equilibrium.

**Pimc property measurements**

Long et al. 2010 measured Skat and Hearts. Skat: 10,000 human-bid games per game type (suit, grand, null), random playouts from the start of cardplay, 1,000 near-leaf ('pre-terminal') samples per game. Hearts: 3,000 games, 500 samples per game. Leaf correlation was very high in both (0.8 to nearly 1.0). Bias varied widely. Disambiguation clustered tightly at df ≈ 0.6, so only 10 rollouts per world were needed. On their synthetic-tree maps, this region predicts PIMC losing about 0.1 points per game (payoffs ±1) against a Nash equilibrium while gaining about 0.4 over random, ±0.05 depending on the hand's bias. Kuhn poker, by contrast, has lc = 0.5, b = 0.5, df = 0: as player 2, PIMC scores -0.166 against a best response where 0.056 is achievable. Results are reported per game type (Fig. 6 density maps), not per decision type. The Solinas and Rebstock papers add TSSR (True State Sampling Ratio) per trick, role and game type as a belief-quality measure: BDCI peaks around tricks 3-5, and PI's TSSR is clearly above CLI and KI throughout.

**Opponent model in search**

Kermit: inside each sampled world, opponents and partner play perfect-information minimax (double dummy). The 3-player game is treated as soloist vs a defender team. Learned opponent models (bid and declaration tables, CLI nets, human-imitation policies) are used only to weight world sampling, never to choose simulated opponent moves. PI's policies are human-imitation nets: one per pre-cardplay decision point, and six cardplay nets (grand, suit, null x soloist/defender), each with 5 fully connected layers and at most about 2.4 million weights, trained on up to 289 million human positions. Cardplay test accuracy is 72-86%. GO-MCTS: the same transformer (final training iteration) generates every other player's moves and the searcher's own rollout moves. It is an imitation of the self-play population, not minimax.

**Opponent observation in simulation**

Kermit: opponent omniscience. In every sampled world all hands are open to all players. This is the source of the null-game misjudgment. PI's opponent model, by contrast, evaluates each past opponent action from that opponent's own view of the sampled world (its hand in that world plus the public history), which is a seat-view likelihood. GO-MCTS: simulated players never see the searcher's hidden cards explicitly. Their moves are sampled from a model conditioned only on the searcher's observation history, i.e. marginal predictions that implicitly average over the opponents' hands. They are neither omniscient nor tied to a specific concrete hand.

**Chance nodes**

Cardplay has no chance after the deal, so the deal is handled by world sampling. Kermit's bidding tree has an explicit chance node over the 231 possible skats. GO-MCTS folds chance into the observation sequence: own dealt cards, position and the Crew mission prefix are tokens at the start, and there are no explicit chance nodes.

**Depth and leaf evaluation**

Kermit: full-depth alpha-beta per world, exact to the end of the hand. Made fast by a transposition table, shallow searches for move sorting, the fastest-cut-first heuristic (about 40% fewer nodes) and card-equivalence move grouping. At the start of a game, Q is grouped with K and 10 with A at a small score cost. No value function in cardplay; the learned GLEM/logistic 10+2 evaluation is used only for bidding, discarding and contract choice. The Learning Policies paper attributes search's edge over the imitation policy to near-perfect late-game play once much is known. GO-MCTS: shallow rollouts (5 own moves in Skat), with leaves scored by the transformer's outcome-distribution head, V(O) = Σ p(o|O)·v(o). Skat has 397 outcome classes, with v = (own TP - average opponent TP)/100. No depth ablation was run.

**Action factoring for multiselect**

Skat's discard is a 2-of-12 subset choice (66 options). Kermit enumerates all 66 discards inside the bidding expectimax. The learned discard net outputs one of 496 card pairs (32 choose 2) as a single flat softmax, with separate nets per game type, at 70-85% test accuracy. Card-equivalence grouping (e.g. 7 and 8 of the same suit are interchangeable) prunes cardplay branching. GO-MCTS uses single-token actions: a vocabulary of 113-119 tokens for Skat (32 cards, 68 bids or replies, pick-up or hand, 7 declarations, 4 modifiers). Policy probability below the threshold (0.05) prunes actions at expansion.

**Sample sharing and variance reduction**

PIMC scores every legal move in each sampled world, so moves share worlds. Saturation: KI stops improving at about 160 worlds per move (Furtak & Buro 2013). BDCI's edge over KI was similar at 80, 160 and 320 worlds (suit +4.0/+3.4/+4.7 TP per game). PI100 (100,000 configurations) beat PI20 in suit and grand but not in null. PIF20 (full states) was weaker than PI20 (card configurations) under the same budget, so collapsing equivalent states helps when samples are scarce. Tournaments are duplicate-style: the same human-bid deals, each player soloist against two copies of the other, roles swapped, all seat permutations (6-way in Skat, 14-way in Hearts for GO-MCTS). Pre-cardplay chance events were fixed across players in the Crew tests.

**Search regularization to blueprint**

None in the KL sense. The closest are hard prior thresholds. GO-MCTS expands only actions with policy probability above 0.05 (0.01 in the Crew). The greedy ArgmaxVal* player picks the highest-value action only among actions whose policy probability is at least λ = 0.05. The Learning Policies paper shows why: its plain max-value bidding player collapsed (-75.59 TP per game vs Kermit, playing about 96% of suit games as hand) through over-optimistic values in rarely seen situations. The legality-probability threshold (0.1) produced the best bidder.

### Net Integration

**Policy prior use**

Kermit: no learned policy; heuristic move ordering inside alpha-beta. PI: the human-imitation policy is the opponent model in Bayesian world weighting (likelihood weighting), not a search prior. GO-MCTS: the transformer's next-token policy prunes expansions, samples all other players' moves, and drives the searcher's own rollout moves. Selection is UCT (C = 0.3 in Skat, 0.4 in Hearts, 0.1 in the Crew).

**Value net use**

Kermit: no value net in cardplay (exact double-dummy values). Its learned 10+2 bidding evaluator is a logistic or generalized-linear model with table features, trained on human game outcomes. Because those outcomes come from real imperfect-information play, it captures opponent ignorance that DDS cannot (e.g. winnable null games). GO-MCTS: a classification head on the transformer predicts the final outcome distribution. It is trained with cross-entropy on self-play outcomes (loss weight 0.1 vs 0.9 for next-observation prediction) and used both to initialize nodes and to score leaves. Calibration on search-reached states is not reported.

**Search for training targets**

Play-time only throughout. GO-MCTS states explicitly that search was not used in the learning phase. The transformer was trained by iterative NFSP-style population self-play: one seat plays the greedy ArgmaxVal* policy from the newest network, the other seats sample from earlier iterations, and only the greedy seat's games are kept. Skat: 4 million bootstrap games from uniform random plus XSkat bots, then 20 iterations, keeping up to 10 old iterations in the pool. Bootstrapping from uniform random collapsed: players learned never to bid. Hearts: 4 million random playouts, then 10 iterations of 500,000 hands. Crew: 10 million random games, then 10 iterations of 2 million. Using GO-MCTS inside learning is listed as future work, so there is no measured difference. Kermit's paper proposed iterated self-play data generation as future work. CLI and PI are supervised from human data.

**Cheap search tricks**

Kermit: alpha-beta engineering (transposition tables, fastest-cut-first ordering with about 40% fewer nodes, sound card-equivalence pruning, rank grouping early in the game), plus table-based features computed by bit operations on 32-bit card sets. CLI needs one net forward pass per information set; its bottleneck is multiplying per-card probabilities over up to 42 million states (about 2 s), which parallelizes. PI samples a 20,000-configuration subset instead of the whole information set, but is still about 5x slower than CLI per move with evaluation. GO-MCTS: only 100 runs, short capped rollouts, policy-threshold pruning and a single thread. The authors say substantial speedups are available from straightforward code optimization.

**Training throughput vs search tradeoff**

Not measured as such. Indirect evidence on search vs policy cost. Learning Policies: the imitation cardplay net takes about 2.5 ms per move vs Kermit's PIMC at about 650 ms per move (multiple seconds on trick 1), and PIMC cardplay was about 2.6 TP per game stronger. GO-MCTS: the greedy transformer policy (72 ms per move) improved by 6.47 TP per game with 42 s-per-move search, but still lost to Kermit's 0.55 s-per-move PIMC by 9.84 TP per game. Here a weak model plus expensive search could not match cheap search with strong inference and an exact evaluator. No comparison of more self-play games against training-time search.

### Cost and Scale

**Compute per decision**

Kermit 2009: 60 CPU seconds per game per program, on 2.5 GHz 8-core Intel Xeon 5420 machines (Java). 2019 measurements: KI (Kermit's inference) 0.093 s per move with 320 evaluated worlds; BDCI 0.286 s (3.1x). Kermit about 0.55 s per turn single-threaded in the GO-MCTS tests, or about 650 ms average with several seconds on trick 1 in the Learning Policies tests. PI20 is about 5x slower than CLI per move. GO-MCTS, single-threaded, hardware not stated: Skat 42 s per turn (100 runs, up to 5 rollout steps) vs 72 ms for ArgmaxVal*. Hearts 25.6 s vs 71 ms; the xinxin PIMC+UCT baseline takes about 2.9 s at 2,000 runs and 50 worlds. Crew 5.9 s vs 41 ms.

**Laptop feasibility**

Kermit-style PIMC ran on 2009 CPUs at 0.1-0.65 s per move, but only because each world's leaf is an exact millisecond-scale alpha-beta solve. OPTCG has no such solver: each world needs a Rust rollout plus PPO value calls (~0.63 ms each). At KI's saturation point of 160 worlds x 2-4 options x 1-3 value calls, that is about 0.2-1.9 s per decision unbatched: acceptable only for selected counter and block decisions. Learned inference costs vary. A CLI-style per-card location net needs one forward pass per decision: trivial. PI needs one policy call per sampled world per past opponent decision. For example, 500 worlds x 10 informative opponent decisions = 5,000 calls ≈ 3.2 s unbatched. That is too slow at every decision, but fine if limited to recent hand-revealing opponent choices, cached incrementally (each world's likelihood updated once per new opponent action), or batched. GO-MCTS is not laptop-practical as a play-time search (42 s per turn single-threaded) and needs millions of training games. That is impossible with the Unity sim at ~2,000 games/h, and plausible only once the Rust engine generates games.

### Selective Search

**Which decisions and trigger**

Kermit searches every cardplay decision; bidding, discarding and declaring use the learned evaluator rather than cardplay search. Inference is applied only to cardplay. CLI is trained for tricks 1-8 only, since late tricks are pinned down by voids. Where gains come from: PI's tournament gain came mostly from defender play (ΔDef consistently larger than ΔSol), and Kermit's biggest inference gain also came from defenders. Search's edge over the imitation policy is attributed to late-game positions, when much is known. GO-MCTS searches every decision. No uncertainty-based or margin-based triggers were studied.

### Results

**Results vs humans or baselines**

Kermit (2009) was the first expert-level Skat program. In cardplay tournaments: Kermit(SD) 1201 vs XSkat 519, and 1012 vs KNNDDSS 710 (Kupferschmid's PIMC with uniform worlds). Full games: 1188 vs XSkat 629 and 1031 vs KNNDDSS 501. On a Skat server: Kermit 876 vs Ron Link 898 over 408 hands, and Kermit 836 vs Eric Luz 739 over 2.3k hands (both members of the Canadian team that won the 2006 and 2008 world championships). A strong German reviewer's 49 games: Kermit 1218 vs his 751. BDCI (2019) and then PI (2019) each became the new state of the art over Kermit's original inference. The learned MLV bidder beat Kermit's bidding by +1.17 TP per game. GO-MCTS in Skat remained far below Kermit (-9.84 TP per game). It set a new state of the art in Hearts against xinxin and was strong in the Crew (no baseline). No human tests of GO-MCTS.

**Evaluation protocol and power**

Kermit 2009: 800 generated hands played twice with roles swapped (1,600 cardplay games) or with all 6 seat permutations (4,800 full games); 36-game-series averages with standard deviations of 21-56. Solinas 2019: 2,500 matches of 2 games per matchup per game type, on held-out human-bid deals; one standard deviation of 1.0, 1.4 and 1.0 TP per game for null, grand and suit. PI 2019: 5,000 matches per game type, paired t-tests at p < 0.05, mirrored seating plus 6-way mixed-defender runs. GO-MCTS: 3,000 matches with all seat permutations (6-way Skat, 14-way Hearts), Wilcoxon signed-rank p < 0.001; Crew 3,000 runs per mission. These sizes resolve differences of about 1-2 TP per game. Grand-game differences were often not significant because human-bid grands are lopsided (soloists win about 92%).

**Exploitability probe**

None run. The PI authors note that inference raises exploitability if the model is wrong or deceived, and list learning a best response to PI as future work. Kermit 2009 checked robustness informally: inference and no-inference Kermit did equally well against the very different XSkat, so the inference did not break against an unfamiliar style. GO-MCTS is by design a best response to the modeled policies, and its exploitability was not tested.

**Deck specificity**

Not applicable: fixed deck. Instead, models are specific to game type and role. Separate inference nets per game type (suit, grand, null); separate policy nets per game type and soloist/defender; separate GO-MCTS transformers per game. Gains depend strongly on game type: large in suit and null, small in grand, because human-bid grands are easy for the soloist.

**Known failures**

(1) Opponent omniscience in PIMC: null games look almost always lost to the soloist under double dummy. Fixed for bidding by an evaluator learned from human outcomes; not fixed in cardplay. (2) Inference blind to cardplay (KI) leaves large gains unused. Fixed by BDCI and PI. (3) CLI's independence assumption cannot represent beliefs like 'either the ♣J or the ♠J but not both'. Fixed by PI's whole-world reach probabilities, at about 5x the compute. (4) Better beliefs did not always mean better play. A cheating Kermit that put all probability on the true world lost to CLI in suit (-3.25) and grand (-8.49 TP per game), though it won in null (+9.82). PI100 had higher TSSR than PI20 but did worse in null. The authors conclude that the role of inference quality inside PIMC needs investigation. A plausible cause, not the authors' claim, is that PIMC's open-hand evaluator assumes the other players know the world too, so a sharper belief amplifies that error. (5) Deterministic opponent models make inference brittle (probabilities of 0 or 1). Kermit 2009 avoided this by learning P(world | move) offline from human data instead of using its own deterministic play. (6) GO-MCTS in Skat: bootstrapping from uniform random collapsed (agents learned never to bid, since all-pass gives reward 0). Needed the XSkat bootstrap; the final transformer stayed weak (-16.31 TP per game greedy), and search only partly closed the gap. The generative model produces illegal histories, and search was drawn toward them because their values are noisy. Fixed by checking legality at the terminal and penalizing illegal runs. Other failures: model error compounds, it is slow (42 s per turn), it responds only to fixed policies, and performance depends on 'seemingly arbitrary' parameters. (7) A naive max-value learned bidder collapsed through over-optimistic values in rarely seen states. Fixed by a policy-probability threshold.

### Relevance

**Relevance to our setup**

This line's clearest result is that, with the search fixed, better sampling of hidden cards was worth more than any search change. Kermit's same PIMC gained about +200 points per 36-game series from bid and contract inference. Learned inference then added +4 to +10 TP per game in suit and null over uniform sampling, with most of the gain on defense. Rocks's Rust seat copy currently redraws unknown cards uniformly from both decklists minus seen cards, which is the 'NI' baseline that every inference variant beat. Map to counter and block decisions: (a) Policy Based Inference fits the existing pieces directly. For each redrawn world, compute the likelihood of the opponent's observed choices so far, e.g. cards played from hand, events or counters used or not used when available, blockers, DON attachments and attack ordering. Each likelihood is the PPO policy's probability of that choice evaluated on the opponent's seat view in that world (exactly PI's π(h, a)). Normalize, then resample or weight the worlds before scoring Rocks's counter options. Cost is one policy call per world per informative opponent decision. Cache per-world likelihoods incrementally (only the newest opponent action needs a call), or keep about 10 recent informative actions: about 0.3-3 s unbatched for 50-500 worlds, less if batched. (b) Two cautions from the papers. First, PI's opponent model was a broad human-imitation policy, whereas ours would be the self-play PPO policy modeling a human. So temper it: mix with uniform or flatten with a temperature, since Kermit 2009 notes that deterministic models make inference brittle. Second, the cheating-inference result shows sharper beliefs can make PIMC play worse. Always A/B against the uniform redraw at the same world count, with all candidate options scored on the same worlds. (c) A cheaper CLI-style variant: train a small head to predict each unknown card's location (opponent hand, deck, life) from the observation, using self-play games where the truth is known. Then sample redraws in proportion to the product of those probabilities, with one forward pass per decision. (d) Long et al. found Skat has high leaf correlation and df ≈ 0.6, which is why PIMC's omniscience costs little there (0.063 TP per deal). OPTCG differs: hidden life cards stay unknown to both players and counters reveal information only when used. So measure lc, bias and df on the Rust engine with random playouts before trusting PIMC's error to be small. (e) Search-vs-policy evidence: Skat PIMC cardplay beat the imitation net by about 2.6 TP per game, with the edge concentrated late, when much is known. That matches searching only the final-hit, low-life counter and block decisions. (f) GO-MCTS, the no-sampling alternative, is not worth it now: it needs millions of games and a transformer, takes 42 s per turn, and in Skat it stayed 9.84 TP per game below Kermit because the learned model was weak. The one thing to copy: Policy Based Inference, i.e. reweight the Rust redraws by how likely the opponent's observed choices are under the PPO policy run on the opponent's seat view of each redrawn world, then score Rocks's counter and block options on those reweighted worlds.

### Not confirmed

- year_and_authors
- code_engine_availability
- training_compute
- strength_gain_from_search
- hidden_info_leak_safeguards
- rng_and_seed_isolation

<a id="item-17"></a>
## 17. DeltaDou

*Net-guided search with hidden information*

### Basic Info

**Name**

DeltaDou: an AlphaZero-style Dou Dizhu agent that combines Fictitious Play MCTS (FPMCTS) with policy-based Bayesian inference of the unseen hands.

**Year and authors**

Qiqi Jiang, Kuangzheng Li, Boyao Du, Hao Chen, Hai Fang (SweetCode Inc, Beijing). 'DeltaDou: Expert-level Doudizhu AI through Self-play', IJCAI 2019 main track, pp. 1265-1271, DOI 10.24963/ijcai.2019/176. Peer reviewed. Industry team; no arXiv version found.

**Game**

Dou Dizhu (Fight the Landlord), 3 players, card-play phase only. The paper does not model bidding: the landlord (C) is assigned, and D and E are the peasants to the landlord's right and left. Each of the three seats has its own network.

**Hidden information**

The two other players' hands. The 54-card deck is fixed and public, and all 3 bottom cards are revealed to everyone when the landlord takes them. Before play starts, the landlord sees its own 20 cards and the 34 unseen cards are split 17/17 between the peasants. A peasant sees its own 17 cards plus the 3 bottom cards and must split the other 34 between the landlord (17 still hidden) and its partner (17). Every played card is public and the hand sizes are public, so the hidden set shrinks quickly. There is no deck order and no draw during play, and there is no deck-list uncertainty.

**Sources**

https://www.ijcai.org/proceedings/2019/176 and the PDF https://www.ijcai.org/proceedings/2019/0176.pdf (full text read: Algorithm 1, Sections 4.1-4.4, Tables 1-3, Figures 1-4); https://arxiv.org/abs/2106.06135 (DouZero, ICML 2021; full text read for its DeltaDou evaluation: Table 1, Table 2, Figure 9 inference time, Section 2); https://www.ijcai.org/proceedings/2021/470 (AP-MCTS, Zhang et al., IJCAI 2021; abstract and DeltaDou comparison only, via a page summary); web searches for code (none found).

**Code engine availability**

No public code, engine or weights. The paper links only to the RHCP baseline (CSDN blog), and XDou is the team's private heuristic program. DouZero's authors used 'the code and the pre-trained model provided by the authors', and their acknowledgements thank Qiqi Jiang for help setting it up, so access was private. No license applies.

### Search Method

**Search family**

AlphaZero-style MCTS on information sets with determinization. The authors call it Fictitious Play MCTS (FPMCTS). Each player grows its own tree whose nodes are its own information sets u_i (close to single-observer ISMCTS). At its own decision nodes it selects by PUCT with a policy-network prior, and leaves are scored by a value network (no rollouts). Opponents are not searched: their moves are sampled from their own policy networks, which is the 'fictitious play' assumption that the others follow fixed strong strategies. The paper cites Ponsen et al. 2010 (poker MCTS with opponent models) as the closest prior work. Each simulation runs in one determinized world s ~ u_i, drawn from a small set of worlds that Bayesian inference picks at the root. The same search is used for self-play training targets (expert iteration) and at play time.

**Opponent decklist assumption**

Not applicable. Dou Dizhu uses one fixed, publicly known 54-card deck, so the card pool is known exactly and only the split of unseen cards between the two other hands is hidden. There is no deck-list prior and no measured effect.

**Strategy fusion and fixes**

Addressed by design, not measured. Tree nodes are the searcher's own information sets, so its future choices cannot depend on cards it will not see, and the paper says this avoids strategy fusion. Non-locality (opponents' past moves carry information about their hands) is handled by the policy-based inference that picks the root worlds. Leaf values come from an information-state value net v_i(u_i), not from perfect-information solves, so they do not assume future clairvoyance either. The paper does not compare against a PIMC/determinized baseline, so how much fusion would have hurt is unknown. The team's own XDou uses a PIMC-based endgame solver, but the two programs differ in too many ways to isolate fusion.

**Pimc property measurements**

None. The paper cites Long et al. 2010 but measures no leaf correlation, bias or disambiguation for Dou Dizhu.

**Opponent model in search**

Both other players, including the peasant partner, are modeled by their current seat-specific policy networks (one network each for C, D and E), and their moves are sampled stochastically at chance nodes (Algorithm 1: a ~ pi_k(I_k(s))). There is no minimax and no best response, and opponents' replies are not searched. Against humans, the same self-play networks model the humans, and only the inference step adds a temperature for different styles. The authors list explicit opponent modeling as future work.

**Opponent observation in simulation**

Seat view. In the sampled world s, each opponent k acts on its own information set I_k(s): its own (sampled) cards, the union of the other players' cards, the recent three actions and the union of played cards. That is the same 15x7 information-state encoding the networks use in real play. Opponents never see the full sampled state, so there is no opponent omniscience. The likelihood terms Pr(a_j | I_rho(s_j)(s_j)) used in inference are also computed from each opponent's own view.

**Chance nodes**

Dou Dizhu has no random events after the deal. The 'chance nodes' in FPMCTS are opponent-move nodes, where both opponents' consecutive moves are sampled from their policies and merged into one node. Uncertainty about the deal is handled by sampling a root determinization for each simulation from the inferred set. There are no afterstates and no bucketing.

**Depth and leaf evaluation**

Leaves use the value head, with no rollouts. Each expansion goes two plies (own move plus the two opponents' replies), and terminal states return the game reward. There is no depth limit beyond what the simulation budget reaches, and no depth ablation. Figure 1 shows a peasant decision (play 3) corrected to the cooperative 44 as the budget rises from 2 to 20 to 200 simulations.

**Action factoring for multiselect**

The kicker (attached cards) is factored out. The policy encodes only the rank and category of a move: its output is a matrix of legal moves grouped into n buckets by hand category. A separate kicker network plus heuristic rules then picks the specific kicker cards (e.g. which single goes with trio 333, as in 3334 vs 3335), which avoids a combinatorial action space. DouZero later criticized this: kicker choice matters and a bad one can break other combinations such as a chain of solos. For subset choices this is a two-stage 'what category/size, then which cards' factorization, with the second stage partly rule-based. The paper gives no numeric action-space size.

**Sample sharing and variance reduction**

The worlds are chosen once at the root and shared by all simulations, and so by all candidate root moves through the shared tree statistics. Each simulation samples one world from that set. No explicit common random numbers, paired comparisons or control variates are described, and the paper does not study how many worlds are enough.

**Search regularization to blueprint**

No explicit KL, magnet regularization or deviation threshold. The only pull toward the policy is the PUCT prior (c_puct = 2 at evaluation), and the expansion step samples the searcher's action from its own policy (Algorithm 1 line 23). The greedy policy alone is weaker than the search (Table 2), so the paper never needed to guard against search overriding a good policy.

### Net Integration

**Policy prior use**

The policy is used in four ways: (1) as the PUCT prior at the searcher's decision nodes; (2) to sample the searcher's action when a node is expanded; (3) as the sampling policy for both opponents at chance nodes; (4) as the likelihood model in Bayesian world weighting, with a temperature. A separate kicker network turns rank-and-category outputs into concrete moves. A separate 6-layer 1D-CNN pre-filters random worlds before weighting.

**Cheap search tricks**

(1) Compact 15x7 information-state input and a rank-plus-category action abstraction that shrinks branching. (2) Two-level expansion so every leaf is the searcher's own decision node, with opponents sampled instead of branched. (3) A cheap learned filter (6-layer 1D-CNN) to discard most random worlds before the expensive policy-likelihood weighting. (4) Inference only once someone has fewer than 15 cards. (5) A 'pretty fast' policy-only mode (greedy network argmax) when search is too slow. The paper reports no batching, Gumbel tricks or playout caps.

**Training throughput vs search tradeoff**

Not tested in the paper. Cross-paper evidence goes against training-time search here, though it is confounded by different algorithms and encodings. DouZero (Deep Monte Carlo, no search at train or test time, one server with 48 cores and 4x1080Ti) surpassed DeltaDou within 10 days. DeltaDou needed 2 months on 68 CPUs. Over 10,000 decks DouZero beat DeltaDou at WP 0.586 and ADP +0.258, with inference 'orders of magnitude faster'. DouZero's authors conclude that model-free RL without search is effective in Dou Dizhu.

### Cost and Scale

**Training compute**

Bootstrap: 200,000 heuristic self-play games for supervised pretraining. RL: 80 episodes x 8,000 games = 640,000 self-play games with 400-playout FPMCTS at every move, which took 2 months on 68 CPUs (Section 5.2; the abstract and introduction say 'days', which conflicts). No GPU is mentioned.

### Selective Search

**Which decisions and trigger**

Every card-play decision is searched, with no selective trigger. Bayesian inference has one trigger: it runs only when any player has fewer than 15 cards. Bidding decisions are out of scope.

### Results

**Strength gain from search**

Same network with and without search (Table 2, 100 deals played from both sides). Against RHCP: greedy policy 58% WP / +0.19 ADP vs full DeltaDou 75% / +0.72, i.e. +17 WP points and +0.53 ADP. Against XDou (the team's strong heuristic with a PIMC endgame solver): policy 49% / -0.08 vs DeltaDou 59% / +0.28, i.e. +10 WP points and +0.36 ADP. The authors describe the pure policy as comparable with XDou and 'left far behind' by search plus inference. Inference alone, head to head against the same agent without inference: 54.5% WP, +0.145 ADP. The 'policy' agent is the greedy argmax of the same network that was trained with search targets.

**Results vs humans or baselines**

Baselines (Table 1): DeltaDou vs RHCP 75% WP / +0.72 ADP (XDou vs RHCP was 79% / +0.88, exploiting the weak opponent more), and DeltaDou vs XDou 59% / +0.28. Humans (Table 3): a team of online-tournament winners, the same 100 deals played on both sides, no time limit, and the humans had to remember played cards. Overall WP 48.5%, ADP -0.07, i.e. 3 fewer wins out of 100, which the authors call comparable. As landlord against DeltaDou peasants: DeltaDou 39% vs humans 36%. As peasants: DeltaDou peasants won 61% vs humans 67%, so it was weaker at peasant cooperation. Later independent results: DouZero (2021, 10,000 decks) ranked DeltaDou second of 8 programs, losing to DouZero 0.414 WP / -0.258 ADP. It beat SL 0.617 / +0.653, RHCP-v2 0.745 / +1.500, CQN 0.784 / +1.534 and RLCard 0.876 / +2.459. With a bidding phase over 100,000 decks the WP was DouZero 0.580, DeltaDou 0.461, SL 0.381. AP-MCTS (IJCAI 2021) reports about 57.9% WP against DeltaDou and +55 Elo.

**Exploitability probe**

None. No best-response or adversarial probe was run. The team says it has started experimenting with opponent modeling to exploit weaknesses.

**Deck specificity**

Not applicable: one fixed 54-card deck. Weights are tied to seat (three separate networks for landlord, right peasant and left peasant) and to the card-play phase with bidding excluded.

**Known failures**

(1) It sometimes misses a straight win that human players find obvious. No cause or fix is given. (2) It 'struggles to play correctly in some rare cases' during self-play. (3) Heavy compute: network calls in both search and inference ('a quite heavy method'), 5-8 s per move, and 2 months of training. Later work shows search-free DMC beats it (DouZero). (4) It depends on a heuristic bootstrap; AP-MCTS could not train it from random initialization, and removing the bootstrap is listed as future work. (5) Kicker abstraction: kickers are chosen by a separate net and rules, and DouZero argues a bad kicker can lose games. (6) Inference relies on opponents playing like the self-play policy. A temperature was added for humans, and AP-MCTS argues the sampled states are 'usually inaccurate' given the large hidden space. (7) It was weaker than humans as a peasant (61% vs 67%), which suggests limits in partner cooperation. Opponent and partner modeling is listed as future work. (8) No bidding.

### Fair Play

**Rng and seed isolation**

Not described in the paper. Dou Dizhu has no draws after the deal, so there is no deck order that could leak through a shared RNG. The hidden deal is resampled by inference rather than copied.

### Not confirmed

- search_unit_and_horizon
- hidden_card_sampling
- value_net_use
- search_for_training_targets
- compute_per_decision
- laptop_feasibility
- evaluation_protocol_and_power
- hidden_info_leak_safeguards
- relevance_to_our_setup

<a id="item-18"></a>
## 18. Hanabi SPARTA, Learned Belief Search and RL Search

*Belief-based search*

### Basic Info

**Name**

Hanabi decision-time search on top of a fixed blueprint policy. Three papers: SPARTA (Search for Partially Observing Teams of Agents: 1-ply Monte Carlo rollouts from exact Bayesian beliefs, with a blueprint deviation threshold), Learned Belief Search (LBS: SPARTA with an autoregressive learned belief model and N-step rollouts bootstrapped by the blueprint's Q-values), and RL Search (decision-time RL fine-tuning of the blueprint Q-network on simulated rollouts from the belief, covering multi-step and joint deviations).

**Game**

Hanabi self-play, mainly 2-player: cooperative, 50 cards (5 colors; three 1s, two each of 2-4, one 5), 8 hint tokens, 3 lives. SPARTA also ran 3-, 4- and 5-player games with SAD and the hat-coding WTFWThat blueprint. LBS added 6- and 7-card-hand variants (the 7-card one with 4 hints). RL Search added a harder 2-hint-token variant, plus Atari Ms. Pac-Man and Space Invaders for PPO fine-tuning vs MCTS.

**Hidden information**

Each player sees the partners' hands but not their own. Deck order is hidden too, but the deck composition is fixed and public. In 2-player Hanabi, your own 5-card hand is constrained by public card counts, hints (which zero out inconsistent hands), and the partner's actions under the known blueprint (counterfactual filtering). SPARTA reports up to nearly 10 million possible action-observation histories (AOHs) per player in 2-player Hanabi, few enough to enumerate. With 6-card hands exact SPARTA is 8x slower, and with 7 cards it exceeds 64 GB of memory. There is no hidden deck list. In OPTCG terms, only 'own hand plus deck order' is hidden.

**Sources**

https://arxiv.org/abs/1912.02318 and its PDF (full text read, including the appendix: Algorithms 1-2, Tables 1-5, the proof, RL and imitation details); https://github.com/facebookresearch/Hanabi_SPARTA (README, LICENSE, csrc/SearchBot.cc and SearchBot.h read for parameters, UCB pruning, seeding and deck resampling); https://arxiv.org/abs/2106.09086 and its PDF (full text read: Tables 1-2, Sections 5-6); https://arxiv.org/abs/2109.15316 and its PDF (full text read: Table 1, Sections 3-4, Atari Tables 2-3); https://github.com/facebookresearch/off-belief-learning (README, pyhanabi/README.md, pyhanabi/rl_search.py, searchcc/rl_search.cc and searchcc/game_sim.h read); https://github.com/facebookresearch/hanabi_SAD/issues/26 (author answers on the belief model); https://github.com/deepmind/hanabi-learning-environment (hanabi_game.cc and hanabi_state.cc, checked for how chance draws use the game RNG).

### Search Method

**Search family**

Belief-based Monte Carlo rollout search, not tree search. SPARTA is a 1-ply 'rollout algorithm' (Bertsekas-style policy improvement). Sample a world from the exact belief, try every legal action, roll every agent out with the blueprint to game end, and pick the best mean unless it fails to beat the blueprint action by a threshold. Multi-agent SPARTA adds common-knowledge range-search so several agents can search soundly. LBS keeps single-agent SPARTA but samples from a learned autoregressive belief and truncates rollouts with a value bootstrap. RL Search replaces the tabular per-action estimate with fine-tuning of the policy network. It runs a few thousand Q-learning (or, in Atari, PPO) gradient steps on rollouts started from states sampled from the belief, which allows multi-step and joint (both-player) deviations.

**Search unit and horizon**

SPARTA: the next action only (1-ply). After it, all agents, including the searcher, follow the blueprint to the end of the game, and leaves are final game scores (0-25). Deeper search or choosing between blueprints is described but not run. LBS: 1-ply, then an N-step rollout under the blueprint, then a bootstrap from the blueprint's centralized Q (eq. 4: rewards to t+N plus the sum over players of Q_BP(a_BP | f_i, public trajectory)). N is 1, 2, 4, 8, 16, 32 or infinity. RL Search single-agent: a fine-tuned policy for the next H = 3 moves (bootstrapped with max_a Q_theta at H), used for H moves if accepted, then searched again. Multi-agent: H = 1 for each player jointly, i.e. a two-move joint deviation, conditioned on the common-knowledge public belief.

**Hidden card sampling**

SPARTA: exact Bayesian belief stored explicitly as a distribution over every possible own hand, initialized from card counts. Updates: (a) reweight by card counts as cards are revealed; (b) set hands inconsistent with hints to zero; (c) counterfactual partner filter. For each candidate hand, re-simulate what the deterministic blueprint partner would have done and zero the hand if it differs from the observed action (eq. 6). Step (c) costs about 2e6 policy evaluations per game. Code options PARTNER_UNIFORM_UNC and PARTNER_BOLTZMANN_UNC soften the filter for robustness. Each rollout draws one hand from the belief CDF and reshuffles the rest of the deck from the remaining composition. Budget: SEARCH_N = 10,000 rollouts per decision by default, split over about 20 legal moves, with UCB pruning. Multi-agent SPARTA uses factorized common-knowledge beliefs and enumerates the acting player's whole AOH range (range-search) when it is at most the max range. LBS: an autoregressive belief model. An encoder LSTM reads the player's AOH into a context, and a decoder LSTM samples the own hand card by card, oldest first, feeding back the previous card (teacher-forced in training, sampled at inference, not argmax). It is trained by maximum likelihood on trajectories from the fixed blueprint through an RL-style replay pipeline, one model per blueprint. At search time, sampled hands inconsistent with the player's card knowledge are rejected, and the agent reverts to the blueprint if too few legal hands remain. Rates were 0.1% of games for LBS-infinity and 0.0083% for LBS-k. 10K rollouts per step. Belief quality (Figure 4, 1,000 games): per-card cross-entropy is considerably lower than a 'grounded' belief (remaining card counts consistent with hints), with a gap to the exact belief that widens late in the game. RL Search code: exact belief by default; with a belief model it draws num_samples = 50,000 hands and falls back to the blueprint if the acceptance rate is below 5%.

**Opponent decklist assumption**

Not applicable. Hanabi's deck composition is fixed and public, so nothing like a deck list is uncertain. What is assumed exactly known is the partner's policy (the common-knowledge blueprint). SPARTA notes this 'assumes perfect knowledge of other agents' policies' and leaves imperfect partner models to future work. The nearest analog to our decklist-minus-seen redraw is LBS's 'grounded belief' baseline, which the learned belief beat on cross-entropy.

**Strategy fusion and fixes**

No strategy fusion in SPARTA or LBS. Rollouts run the real blueprint, whose actions depend only on each agent's AOH, so the estimate is the true value of 'deviate now, then follow the blueprint'. Theorem 1 bounds the loss: V(search) - V(blueprint) >= -2 T Delta |A| N^(-1/2) with N rollouts per step. The Dec-POMDP failure is belief corruption instead. If a second agent searches while assuming its partner follows the blueprint, its belief filter is wrong. Independent search on both players scored as low as 13.69-14.41 with threshold 0, against the blueprint's 22.99 (Table 4). With 0.05 belief uncertainty and threshold 0.2 it reached 24.18 but never beat single-agent search (24.21). Fixes: allow only one searcher; use multi-agent search where every agent replicates the searcher's procedure for all AOHs in its range (with the same random seed), within a max range MR; and use retrospective belief updates, which delay range-search until later common knowledge shrinks the range. Independent LBS on both players also hurt (24.34 vs 24.48 for single-agent LBS). RL Search's multi-agent variant conditions only on public information so both players' deviations stay consistent. In the experiments the search was run once and shared.

**Pimc property measurements**

None. No leaf correlation, bias or disambiguation is measured. Related measurements: SPARTA's Figure 2 tracks the search's predicted expected score by turn, which rises monotonically from the blueprint's value as expected. LBS's Figure 4 measures belief cross-entropy over the game (learned vs exact vs grounded).

**Opponent model in search**

The partner is the fixed, common-knowledge blueprint, which is literally the policy the partner plays (cooperative self-play), so the model is exact. The searcher itself follows the blueprint after its first action. Blueprints tested: SmartBot and WTFWThat (handcrafted), an Ape-X DQN 'RLBot', SAD, and CloneBot (imitation of search) in SPARTA; public-LSTM R2D2/VDN Q-learners in LBS; independent Q-learning in RL Search. RL Search single-agent fine-tunes only the searcher's policy, with the partner on the blueprint. Multi-agent RL Search fine-tunes both players jointly.

**Opponent observation in simulation**

Seat view. In SPARTA each candidate hand in the belief stores a partner-bot copy that has observed the game as it would have under that hand (distval.getPartner). In each rollout the partner acts on its own observations of the sampled world: it sees the searcher's sampled hand, which is legitimately visible to it, and not its own hand, which is real and unchanged. LBS's public-LSTM blueprint pi(h(public trajectory), private observation f_i) lets a sampled hand be inserted without replaying the game, and every agent still acts on its own private view. Simulated agents never see the full state, except through the centralized Q bootstrap at LBS leaves, which is a value estimate and not an action choice.

**Chance nodes**

Sampled. SPARTA: per rollout, remove the sampled hand from the remaining deck composition, shuffle the rest with a per-rollout seeded mt19937 (portable_shuffle) and install it as the simulated deck. Draws then happen inside the rollout. OBL/RL-search code: GameSimulator copies the live state, puts the real own hand back into the deck, deals the sampled hand, and re-seeds the copied game's RNG (game_.SetSeed(newSeed)). Hanabi Learning Environment draws come from that game-object RNG. There are no afterstates or bucketing; Monte Carlo averaging over up to 10K rollouts covers both hand and draw uncertainty.

**Depth and leaf evaluation**

SPARTA: full rollouts to game end with the blueprint and no value net. LBS (Table 2, Strong blueprint 24.08, 10K rollouts per step, seconds per game in parentheses): depth 1: 24.26 (6 s); 2: 24.35 (9 s); 4: 24.41 (14 s); 8: 24.43 (25 s); 16: 24.48 (47 s); 32: 24.45 (84 s); infinity: 24.42 (121 s); exact SPARTA 24.52 (215 s). Depth 16 was best for every blueprint. Full rollouts were consistently a little worse, which the authors attribute to rollouts reaching under-explored states where the learned belief and Q are wrong. Under a fixed test budget (128K rollouts at depth 1, halving rollouts as depth doubles, Figure 6), LBS-16 was still best, but LBS-32 and LBS-8 swapped places. RL Search: H = 3 for single-agent and H = 1 joint for multi-agent, with a Q bootstrap. In Atari the best horizon was 32 for both games.

**Action factoring for multiselect**

Not needed. Hanabi has about 20 legal actions in 2-player play (play or discard one of 5 cards, plus up to 10 hints), all enumerated. RL Search notes that exhaustive two-step joint search would cover about 20^20 joint policies, and handles that with function approximation (fine-tuning) rather than action factoring.

**Search regularization to blueprint**

Deviation threshold: play the search action only if its estimated value beats the blueprint action's by more than delta. Delta was 0.05 points in SPARTA and LBS, 0.05 in single-agent RL Search and 0.035 in multi-agent RL Search. The code default is SEARCH_THRESH = 0.1, implemented as a bonus added to the blueprint move's mean. SPARTA found the 0.05 threshold improves score 'even for a large number of rollouts', perhaps because the blueprint's move keeps later searches and conventions intact. In unsound independent search the threshold is critical: belief uncertainty 0.05 gave 14.41 at threshold 0, 23.62 at 0.1, 24.18 at 0.2 and 24.02 at 0.5. RL Search also starts every fine-tune from the blueprint weights ('always restart from bp'). It accepts the fine-tuned policy only if its simulated mean over E = 10,000 games beats the blueprint by epsilon, and skips search entirely when the blueprint's simulated mean is already within the threshold of the maximum possible score (code). There is no KL or magnet term.

### Net Integration

**Policy prior use**

The blueprint is the rollout policy for every agent after the first action, and the deviation baseline. In SPARTA it is also the likelihood model in the counterfactual belief filter. It does not prune candidates: all legal actions are evaluated, and UCB prunes them statistically. CloneBot takes the blueprint's action as an input feature so it can fall back to it. In RL Search the blueprint initializes the network being fine-tuned and its epsilon-greedy rollout policy. In Atari, PPO fine-tuning starts from the PPO policy and critic.

**Value net use**

SPARTA: no value net, game-end scores only. LBS: the blueprint's own centralized Q-values (recurrent DQN with value decomposition, the sum of per-player Q_BP given each player's private features and the public trajectory) are the leaf value after N steps. LBS notes RL training typically yields centralized value functions that 'capture the required dependency on the sampled state'. Calibration on searched states is not measured. The evidence is that shorter bootstraps (16) beat full rollouts and that belief failures cluster in under-explored states. RL Search: a Q bootstrap max_a Q_theta(s_H, a) for Hanabi. In Atari it uses the PPO critic V_phi(s_H) and fine-tunes it jointly.

**Search for training targets**

Mostly play-time only. The one amortization experiment is SPARTA's CloneBot: imitation of single-agent search on SmartBot. Training used AOH-action pairs from 1.3M searched games, a 2-layer 128-unit LSTM given the blueprint action as an extra input, and the objective sum over actions of pi_clone Q(tau, a) on search Q-values (better than an MSE or cross-entropy loss), for 100,000 SGD steps at batch 256. Measured: SmartBot 22.99, single-agent search on SmartBot 24.21, CloneBot 23.32, search on CloneBot 24.37. So one round of distillation kept about 27% of the search gain in the raw policy, and searching on the distilled policy added +0.16. The authors note no convergence guarantee for repeated search-then-learn. LBS lists retraining the belief on LBS-generated data, and amortizing search into training, as future work. RL Search is decision-time only.

**Cheap search tricks**

(1) UCB-like pruning plus the deviation threshold: about 10x fewer rollouts per timestep. (2) Paired-difference baseline (SEARCH_BASELINE). (3) A learned belief replaces exact tracking. Exact tracking costs about 2e6 policy evaluations per game and memory that grows exponentially with hand size. (4) Truncated N-step rollouts with a Q bootstrap: LBS-1 kept 55% of the exact-search gain at a 35.8x speedup, and LBS-16 kept 91% at 4.6x. (5) Public-LSTM blueprint architecture: the recurrent state depends only on public information, so all sampled hands share one hidden state. SPARTA instead stores or replays an RNN state per candidate hand, which explains its 7-card out-of-memory failure. (6) GPU batching of rollout network calls (rela BatchRunner, rollout batch size 8,000 in the RL-search code) and multi-threaded CPU rollouts. (7) RL Search amortizes one fine-tune over the next H moves, and skips search when the blueprint is already near the maximum possible score. (8) Retrospective belief updates and a max range make multi-agent search feasible on 86% of timesteps at MR = 10,000.

**Training throughput vs search tradeoff**

Partial evidence. LBS fixed 24-hour training budget split between blueprint RL and belief training (Figure 5): more RL time improves the blueprint monotonically, but the final LBS score drops if the belief is under-trained. The best split was about 18 h RL and 6 h belief. RL Search in Atari Ms. Pac-Man spent extra samples on decision-time fine-tuning instead of more PPO training. Weak blueprint (1880): 5510 with RL fine-tuning vs 1920 with continued PPO for the same 8e5 extra samples. Random blueprint: 2730 vs 1280. That compares test-time fine-tuning with more training, not training-time search. No Hanabi experiment compares training-time search with more self-play.

### Selective Search

**Which decisions and trigger**

SPARTA single-agent: only the designated player searches, which is 50% of turns in 2-player games, and it searches every one of its turns. It deviates only when the gain exceeds the threshold. Multi-agent SPARTA with retrospective updates: an agent searches only when every earlier search turn has been range-searched, i.e. when the acting player's AOH range is at most MR (a common-knowledge trigger). It searches on 56.2% of timesteps at MR = 80, 77.2% at 2,000 and 86.0% at 10,000. LBS: every turn of the single searching player, with a fallback to the blueprint when the belief model cannot produce enough legal hands. RL Search: searches on its turn unless it is executing an accepted fine-tuned policy for the next H moves. The code also skips search when the blueprint's simulated mean is within the threshold of the maximum possible score, and falls back when belief acceptance is below 5%. No policy-uncertainty or margin trigger is used.

### Results

**Strength gain from search**

SPARTA 2-player (Table 1; average score, then perfect-game rate; columns are no search / single-agent / multi-agent at MR 2,000). SmartBot: 22.99 / 24.21 / 24.46 (29.6% / 59.1% / 64.8%). CloneBot: 23.32 / 24.37. DQN: 23.45 / 24.30 / 24.49. SAD: 24.08 / 24.53 / 24.61 (56.1% / 71.1% / 75.5%). Single-agent search on SAD at 3/4/5 players: 23.99 to 24.61, 23.81 to 24.49, 23.01 to 23.91. On WTFWThat at 2/3/4/5 players: 19.45 to 22.78, 24.20 to 24.83, 24.83 to 24.96, 24.89 to 24.94. Max range sweep on SmartBot: MR 0 = 24.21, 80 = 24.30, 400 = 24.40, 2,000 = 24.46, 10,000 = 24.48. LBS (Table 1, 5,000 games): 5-card 24.08 to 24.48 (SPARTA 24.52); 6-card 24.57 to 24.76 (SPARTA 24.82); 7-card 23.67 to 24.26 (SPARTA out of memory). Table 2, blueprint to SPARTA / best LBS: Weak 15.38 to 19.53 / 19.27; Medium 22.99 to 24.16 / 24.04; Strong 24.08 to 24.52 / 24.48; Best 24.42 to 24.66 / 24.62. LBS keeps 91% (LBS-16) down to 55% (LBS-1) of SPARTA's gain. RL Search (Table 1, 2,000 games), blueprint / SPARTA single / SPARTA multi / RL single / RL multi: normal 24.23 / 24.57 / 24.61 / 24.59 / 24.62 (perfect 63.2% / 73.9% / 75.46% / 75.05% / 75.93%); 2-hint 22.99 / 23.60 / 23.67 / 23.61 / 23.76 (perfect 17.5% / 25.85% / 26.87% / 27.85% / 31.01%). Gains are largest for weak blueprints (+4.15 on Weak) and shrink to about +0.2-0.5 on strong ones.

**Results vs humans or baselines**

SPARTA on SAD set the 2-player self-play state of the art at 24.61 (previous best 24.08) and also topped the 3-5-player results for learned policies. Search on WTFWThat beat the 3-5-player records. LBS's paper reports SPARTA on its 'Best' blueprint at 24.66, then the highest 2-player self-play score reported. RL Search reports a new state of the art of 24.62 (75.93% perfect games) with multi-agent RL search, and clearer wins on the 2-hint variant (23.76 vs 23.67 for multi-agent SPARTA). Humans: no reliable statistics. Experienced players suggested top humans reach perfect scores in about 60-70% of 2-player games, versus 75.5% for the best SPARTA agent, which maximizes expected score rather than perfect games. No ad-hoc play with humans or unknown partners was evaluated in these papers.

**Exploitability probe**

None. The game is fully cooperative, so there is no adversary. Theorem 1 is the relevant guarantee: no worse than the blueprint up to a O(N^(-1/2)) Monte Carlo error, assuming exact beliefs and partners who really play the blueprint. Robustness to partners who do not follow the blueprint was not tested and is listed as future work.

**Deck specificity**

Not applicable (one fixed deck). Search and beliefs are tied to a specific blueprint and variant, though. SPARTA's belief filter and LBS's belief model assume the partner plays that exact blueprint, and each LBS belief model was trained to convergence for each blueprint. The 6- and 7-card variants needed new blueprints and beliefs. Blueprint strength mattered more than the search method: gains of +4.15 on Weak vs +0.44 on Strong.

**Known failures**

(1) Belief corruption from more than one searcher: independent multi-agent SPARTA fell to 13.69-14.41 with no threshold. The cause is partners assuming blueprint play; the fix is single-agent search, or common-knowledge range-search with retrospective updates. Independent LBS on both players: 24.34 vs 24.48. (2) Cost explosion: multi-agent search needs about 1,000x the rollouts of single-agent search (1.8e8 per game at MR 10,000, 90 core-hours per game) and grows with player count. Exact beliefs run out of 64 GB at 7-card hands. Fix: learned beliefs (LBS). (3) Learned-belief brittleness: LBS-infinity under-performs truncated LBS. Long rollouts reach under-explored states where the belief fails (0.1% of games revert to the blueprint) and Q is wrong, and the belief gap to exact grows late in the game. Fixes: truncated rollouts, and future retraining of the belief on search-generated data. (4) Small or unresolvable gains on strong blueprints: RL Search vs SPARTA in normal Hanabi. (5) Reward choice: the code notes that optimizing for perfect games (25 points) 'tends to produce worse scores and fewer wins, due to bad reward shaping'. (6) RL Search can be stuck in the local optimum of a weak blueprint. Amortized MCTS (replanning every 30 steps) in Atari scored below the blueprint. (7) Every method assumes the partner's policy is known exactly.

### Fair Play

**Rng and seed isolation**

Yes, explicitly in code. SPARTA's SearchBot has its own std::mt19937 gen_, separate from the game server's RNG. It draws a fresh seed for each rollout group from gen_ and reshuffles the remaining deck composition per rollout, so the live deck order is never used. The OBL/RL-search GameSimulator reseeds each copied game (game_.SetSeed(newSeed), seeds drawn from the actor's rng_). This matters because the Hanabi Learning Environment draws chance outcomes from the mutable mt19937 inside the game object: an un-reseeded copy would replay the live game's future draws. Multi-agent SPARTA intentionally shares the search's random seed across agents so they can replicate each other's search, which is common knowledge and not hidden information.

### Not confirmed

- year_and_authors
- code_engine_availability
- sample_sharing_and_variance_reduction
- compute_per_decision
- training_compute
- laptop_feasibility
- evaluation_protocol_and_power
- hidden_info_leak_safeguards
- relevance_to_our_setup

<a id="item-19"></a>
## 19. Pluribus and DeepStack depth-limited search

*Belief-based search*

### Basic Info

**Name**

Pluribus (six-player no-limit hold'em) and DeepStack (heads-up no-limit hold'em) depth-limited search, plus Modicum from 'Depth-Limited Solving for Imperfect-Information Games', the two-player method that Pluribus's search generalizes

**Year and authors**

DeepStack: Moravcik, Schmid, Burch, Lisy, Morrill, Bard, Davis, Waugh, Johanson, Bowling (University of Alberta, Charles University, Czech Technical University), Science 356:508-513 (2017); peer reviewed; arXiv 1701.01724 with supplement. Depth-limited solving / Modicum: Noam Brown, Tuomas Sandholm, Brandon Amos (CMU), NeurIPS 2018 pp. 7663-7674; peer reviewed; arXiv 1805.08195. Pluribus: Noam Brown and Tuomas Sandholm (CMU and Facebook AI Research), Science 365:885-890 (30 Aug 2019, DOI 10.1126/science.aay2400); peer reviewed, with a 30-page supplement that holds the search details. Follow-up used here: Zarick, Pellegrino, Brown, Banister, 'Unlocking the Potential of Deep Counterfactual Value Networks' (Supremus), arXiv 2007.10442 (2020, preprint).

**Game**

DeepStack: heads-up no-limit Texas hold'em (HUNL, 200 big-blind stacks), played against 33 professionals. Modicum: HUNL against the top bots Baby Tartanian8 (ACPC 2016 winner) and Slumbot (ACPC 2018 winner), plus heads-up no-limit flop hold'em (NLFH, two betting rounds) for exact exploitability. Pluribus: six-player no-limit Texas hold'em with 100 big-blind stacks ($50/$100 blinds, $10,000 stacks), against elite professionals in 5 humans + 1 AI and 1 human + 5 AI formats.

**Hidden information**

Each player's two private hole cards (1,326 combinations per player, 169 strategically distinct preflop) and the order of the 5 board cards still to be dealt. The deck is the fixed, known 52-card deck: there is no decklist uncertainty, and all actions are public. Pluribus faces five opponents' hidden hands. Beliefs are small enough to list exactly: the Obscuro paper puts heads-up common-knowledge sets at most C(52,2)*C(50,2) ~ 1.6x10^6, and poker-specific tricks make search cost scale with the 1,326-hand infoset.

**Sources**

https://noambrown.com/papers/19-Science-Superhuman.pdf (Pluribus main paper, read in full) ; https://noambrown.com/papers/19-Science-Superhuman_Supp.pdf (Pluribus supplement, read in full: real-time search, continuation strategies, Algorithm 2, hardware, statistics) ; https://arxiv.org/abs/1701.01724 and https://arxiv.org/pdf/1701.01724 (DeepStack paper plus supplement, read in full: Tables 1-7, network training, re-solving details) ; https://arxiv.org/pdf/1805.08195 (Depth-Limited Solving / Modicum, read in full including Appendix A) ; https://arxiv.org/pdf/2007.10442 (Supremus; DeepStack reimplementation vs Slumbot, read in part) ; https://arxiv.org/pdf/2007.13544v2 (ReBeL, for its comparison with DeepStack's random-situation training) ; https://arxiv.org/pdf/2506.01242v2 (Obscuro, for the poker common-knowledge size) ; https://github.com/lifrordi/DeepStack-Leduc (README plus GitHub API metadata) ; https://github.com/happypepper/DeepHoldem (README) ; https://github.com/fedden/poker_ai (README plus metadata)

**Code engine availability**

Pluribus: not released. The paper says that because poker is played commercially, 'the risk associated with releasing the code outweighs the benefits'. Pseudocode for MCCFR with pruning and for nested search is in the supplement. Most of the code is CMU game-solving code licensed exclusively to Strategic Machine and Strategy Robot. Modicum: not released. DeepStack: the HUNL agent and networks were not released. The official example is github.com/lifrordi/DeepStack-Leduc (Lua/Torch7, no-limit Leduc only, about 950 stars, no license file, last push January 2018). The community HUNL port github.com/happypepper/DeepHoldem extends it (Lua/Torch, no license, 2018). The community Pluribus-style MCCFR project github.com/fedden/poker_ai is GPL-3.0 per its README badge and is archived. No weights for any of the three.

### Search Method

**Search family**

Belief-based subgame solving with CFR, not determinization or ISMCTS: hidden hands are enumerated as probability vectors (ranges) rather than sampled. DeepStack uses 'continual re-solving'. At every decision it solves a depth-limited, sparse lookahead from the current public state with a hybrid of vanilla CFR and CFR+ (regret matching+, uniform weighting, simultaneous updates) inside a CFR-D re-solving gadget. Leaves past the depth limit get deep counterfactual value networks, whose input is both players' ranges, so leaf values change every CFR iteration (in effect a public-belief-state value function). Pluribus uses nested unsafe search with Linear Monte Carlo CFR (large or early subgames) or vector-based Linear CFR that samples only chance (smaller subgames). Leaves are 'multi-valued states': at the depth limit each player still in the hand picks one of k=4 continuation strategies for the rest of the game, and the value comes from rolling out those strategies. Modicum is the heads-up version of that multi-valued approach.

**Search unit and horizon**

Both compute a strategy for every hand the searcher could hold, then act with the real hand. DeepStack: re-solves at each own decision from the actual public state to the end of the current betting round. Leaves are the public states right after the next public cards (flop or turn), scored by the flop or turn network. On the turn it solves to the end of the game (river bucketed); on the river the whole remainder is solved. First-level actions: F, C, 1/2P, P, A (plus 2P preflop and river); later levels F, C, P, A. Pluribus: the subgame is rooted at the start of the current betting round, not at the current decision; actions Pluribus has already taken this round are frozen for its actual hand. In round 1 the leaves are the chance nodes at the start of round 2. In round 2 with more than two players the leaves are at the start of round 3 or right after the second raise, whichever comes first; otherwise the subgame runs to the end of the game. Leaf values are rollouts to the end of the hand under the chosen continuation strategies. Modicum: depth-limited to the end of rounds 1 and 2; from round 3 on it solves to the end of the game.

**Hidden card sampling**

No sampling of hidden cards: all 1,326 hole-card pairs are carried as explicit probabilities. Pluribus keeps, from an outside observer's view, a distribution over the 1,326 pairs for every player including itself, starting at 1/1326 each. At each new betting round it applies Bayes' rule to the observed actions, using the blueprint if no search has run yet and otherwise the last search's strategy. This is likelihood weighting by the opponents' observed choices under the assumption that they played the computed strategy, which is why it is called unsafe. Unsafe search also lets it skip hands that already have zero probability, about 4x faster, since in six-player poker most hands fold at the first action. The root of each subgame is a chance node over the nodes of the root public state, weighted by normalized reach probability. DeepStack never tracks the opponent's range. It keeps its own range (Bayes-updated with its own computed strategy) and a vector of opponent counterfactual values per hand, which are upper bounds the gadget enforces. The gadget then rebuilds an opponent range by letting each opponent hand either 'terminate' at its bound or 'follow' into the subgame. To speed up re-solving at the first action of a round, it warm-starts from the previous re-solve's opponent range with weight b=0.9. It uses the conservative mixture (estimate mixed with uniform) when second to act, and the aggressive version (forced follow with probability b) when first to act. Value-network training situations use random ranges from a recursive procedure that splits hands by hand strength and assigns random probability mass to each half, chosen to cover the ranges CFR might query rather than likely ranges. Preflop re-solves enumerate all 22,100 flops through the flop network.

**Opponent decklist assumption**

Not applicable: the 52-card deck is known and fixed. The analogue is the hand prior. It is uniform over the 1,326 pairs, conditioned exactly on visible cards (card removal), then Bayes-weighted by observed actions under the agent's own computed strategy (Pluribus). DeepStack replaces the opponent range with counterfactual-value bounds, which stay valid even if the opponent's actual range differs. No measured effect of the prior choice. ReBeL later reported that a value network trained on uniformly random beliefs without abstraction 'fails to learn anything valuable', which is the risk in DeepStack's random-situation training that its hand-strength-based range generator was built to avoid.

**Strategy fusion and fixes**

Strategy fusion does not arise inside the search. Both solve the actual imperfect-information subgame with information sets, so the searcher's own later choices cannot depend on cards it cannot see. Both papers attack a related problem at the depth limit: leaf values in imperfect-information games are not fixed. In the sequential rock-paper-scissors example, if the opponent is assumed to play the equilibrium after the leaf, 'always Rock' looks just as good as the equilibrium mix. Using a single blueprint continuation at the leaves is the imperfect-information version of assuming a fixed opponent in rollouts. Fixes: DeepStack makes leaf values a function of both players' current ranges and re-queries them every CFR iteration. Modicum and Pluribus use multi-valued leaves: at each leaf infoset the opponent chooses among several continuation strategies, and the choice must be the same at all leaves it cannot tell apart. Pluribus also lets the searcher choose, which removes Modicum's over-defensiveness. Measured (Modicum, mbb/g, 95% CI): naive depth-limited solving with a single blueprint value scored -10 +/- 8 vs Baby Tartanian8 and -1 +/- 15 vs Slumbot; multi-valued leaves scored +6 +/- 5 and +11 +/- 9. In NLFH, one value per leaf state was worse than plain randomized pseudo-harmonic action translation, while 16 values came close to the lower bound of having the off-tree bet in the abstraction.

**Pimc property measurements**

None. Neither system uses PIMC, and leaf correlation, bias and disambiguation (Long et al. 2010) were not measured.

**Opponent model in search**

Inside the subgame there is no fixed opponent model: CFR solves all players' strategies jointly (equilibrium play, the imperfect-information analogue of minimax). Beyond the depth limit: DeepStack's value networks give values when both players play an equilibrium from the leaf public state given the ranges. In Pluribus each player still in the hand chooses, or mixes over, four continuation strategies: the blueprint; the blueprint with fold probabilities x5; with call probabilities x5; and with raise probabilities x5, each renormalized. For memory these are compressed by pre-sampling one action per abstract infoset. Modicum's opponents (only the opponent chooses) get, in round 2, the blueprint, fold x10, and blueprint versions biased toward check/call and toward bet/raise. In round 1 they get 10 strategies from a 'self-generative' double-oracle-like loop of approximate best responses, weakened so they do no better than the blueprint against the blueprint. There is no opponent adaptation: Pluribus plays a fixed strategy and does not know who its opponents are.

**Opponent observation in simulation**

Each simulated player acts on its own view. CFR strategies are indexed by each player's information set (own hole cards plus public actions and board). Continuation-strategy choices must be identical for all leaf nodes in the same infoset of the chooser. Rollouts follow the blueprint's abstract infosets, which bucket only the player's own cards and the board. DeepStack's networks output per-hand counterfactual values, one value per private hand conditional on the public state and ranges. There is no opponent omniscience anywhere.

**Chance nodes**

Board cards. Pluribus puts leaves at the chance node starting the next round. MCCFR samples chance; the vector-based Linear CFR samples one board per thread. Future rounds inside a subgame use lossy 500-bucket information abstraction per round (the current round is lossless). The blueprint uses 200 buckets per postflop round via k-means. DeepStack applies its networks at the start of a round, right after the public cards. Preflop re-solving enumerates all 22,100 flops through the flop network: an auxiliary network that predicts the average over flops is used during the early, omitted CFR iterations, and full enumeration only in the final iterations. Ranges enter the networks as 1,000 hand-strength buckets.

**Depth and leaf evaluation**

DeepStack: depth limit at the end of the betting round. The paper says a four-action depth limit cuts the game from 10^160 decision points to at most 10^17, and the sparse re-solved games have about 10^7. Leaves get a 7-layer x 500-unit PReLU MLP with an outer layer that enforces zero sum. Validation Huber loss is 0.026 of the pot (turn network) and 0.034 (flop network); validation loss stopped improving much beyond 5 hidden layers. Sparse trees lose little: with 1,000 CFR iterations on river situations, F,C,P,A (61k nodes) had L1 counterfactual-value error 25.5 mbb/g vs 18.1 for an 11-action tree (555k nodes); F,C,2P,A (48k nodes) had 64.8. Pluribus: rollouts to the end of the hand under the chosen continuation strategies. Modicum: round-1 leaves use a 240 MB table of 10 values per state; round-2 leaves use real-time rollouts of the 4 stored strategies, with 3 rollouts per leaf found optimal given memory speed. As an alternative it trained a 2-hidden-layer x 64-unit network (34 input features, 4 outputs, 180 million examples per player, Huber 0.03) so it could run on a 4-core CPU. Network leaves lost to Baby Tartanian8 by 11 +/- 10 mbb/g, versus +6 +/- 5 with rollouts. What depth bought: Libratus could only search from round 3 on, solving to the end of the game, while depth-limited solving made search possible in rounds 1-2. Pluribus's supplement says real-time search on the flop with more than three players is 'likely infeasible' without depth limits.

**Action factoring for multiselect**

Not applicable to subset choices; the multi-option issue in poker is continuous bet sizing, handled by action abstraction. DeepStack's lookahead uses F, C, 1/2P, P, (2P), A at the first level and F, C, P, A deeper. Adding actions beyond F,C,P,A helped little under LBR (F,C,P,A -479 +/- 216 vs default -383 +/- 219 vs 7 actions -406 +/- 218). Pluribus's blueprint has 1-14 raise sizes; search uses 1-6, typically no more than 5. When an opponent takes an action that is not in the abstraction, Pluribus adds it to the subgame and re-searches from the round root. In round 1, raises within $100 of a blueprint size are mapped by pseudo-harmonic translation. There are no pointer networks or action prefixes.

**Sample sharing and variance reduction**

No hidden-world sampling, so there is no world-to-world variance: every candidate action is scored against the same full range vectors. Pluribus's MCCFR adds sampling noise in large subgames. Modicum takes 3 rollouts per leaf and stores continuation strategies as one pre-sampled action per abstract infoset, accepting a slight loss of precision. For evaluation, AIVAT control variates cut variance by about 9x in Pluribus and standard deviation by 85% in DeepStack. Pluribus also replays each human hand with a 'Control' copy of Pluribus in the human's seat and subtracts its result. Neither paper reports where more samples or iterations stop helping.

**Search regularization to blueprint**

No KL term; anchoring is done through safety constraints or freezing. DeepStack's re-solving gadget enforces the opponent counterfactual-value bounds from the previous solve, so a re-solve cannot make it more exploitable than its previous solution: exploitability < k1*eps + k2/sqrt(T) (Theorem 1). The CFR-D gadget did better than max-margin in early tests. Modicum's Proposition 1 adds a root constraint that the opponent's best-response value must not rise above the blueprint's. In practice Modicum used unsafe nested solving in rounds 1-2 and the first round-3 subgame, then safe Reach subgame solving. Pluribus uses unsafe search, which it says can be highly exploitable in some cases, with two mitigations. It always re-solves from the start of the betting round, and it freezes only its own already-taken action probabilities for its actual hand, leaving opponents' strategies unfrozen. It also plays the final CFR iterate rather than the average, to avoid poor low-probability actions, while updating beliefs with the weighted average. Continuation strategies are bounded perturbations of the blueprint (x5 bias). There is no deviation threshold.

### Net Integration

**Policy prior use**

No neural policy. In Pluribus and Modicum the blueprint (an abstract MCCFR strategy) is used as the round-1 policy (Pluribus), to set root beliefs and reach probabilities, and as the base and rollout policy for the continuation strategies. Modicum never plays the blueprint directly. DeepStack has no blueprint: each re-solve starts from its own previous re-solve (its range and the opponent counterfactual values) plus a warm-start opponent range.

**Value net use**

DeepStack's leaf networks are trained by supervised regression on solver output, not game outcomes. Turn network: 10 million random turn situations, each solved with 1,000 CFR+ iterations using actions F, C, P, A and no card abstraction. Flop network: 1 million random flop situations solved by the depth-limited solver with the turn network at its leaves, so its targets are bootstrapped. Auxiliary preflop network: 10 million situations, with targets averaged from the flop network over all 22,100 flops. Situations are not on-policy; the training ranges were made broad to cover what CFR queries. Calibration evidence: validation Huber 0.026 / 0.034 of the pot, and LBR found no exploit. But a faithful reimplementation lost to Slumbot by 63 +/- 40 mbb/g. Supremus gained 239 mbb/g (to +176 +/- 44) with lower network error, more accurate CFR convergence (DCFR+, about 6x faster on GPU) and finer actions. That points to leaf-value accuracy and solver convergence, not soundness, as the binding limits. Pluribus has no value network. Modicum's optional network was trained on values of the blueprint against its 4 stored continuation strategies.

**Search for training targets**

Pluribus and Modicum use search at play time only. The blueprint is computed offline by MCCFR self-play with no search, and search outputs are never fed back. DeepStack trains offline, bottom-up: solves of turn situations produce turn-network targets, and depth-limited solves using the turn network produce flop-network targets, so search does generate training targets layer by layer. There is no self-play loop or expert iteration, and no measured comparison against training without search targets. ReBeL (2020) was the follow-up that put search-generated targets into a self-play loop.

**Cheap search tricks**

Pluribus: Linear CFR discounting for the first 400 minutes (about 3x faster convergence); skipping actions with regret below -300,000,000 in 95% of iterations (about 2x); unsafe search computing strategies only for hands with nonzero probability (about 4x); memory allocated only for action sequences actually reached (more than 2x less memory); continuation strategies compressed to one sampled action per abstract infoset; MCCFR for large or early subgames and vector CFR otherwise; final-iterate play; subgames of only 100-2,000 action sequences. No GPUs. DeepStack: sparse lookahead trees; batched GPU calls to the value networks across many public subtrees at once ('key to making DeepStack fast'); the auxiliary preflop network only in early iterations; early iterations left out of the averages; preflop cache; warm-started opponent range. Modicum: preflop solutions cached, with newly seen bet sizes added and re-solved; 3 rollouts per leaf; strategies stored at 1 byte per action; a tiny 2x64 network for CPU speed. Its CFR+ ignores the first 50% of iterations in the average and discounts regrets by sqrt(T)/(sqrt(T)+1) for the first 30 iterations, cutting subgame exploitability about 3x.

**Training throughput vs search tradeoff**

Real-time search substituted for offline compute. Modicum's blueprint took 700 core hours and 16 GB (a 5 GB abstraction). With depth-limited search it beat Baby Tartanian8 (about 2 million core hours, 18 TB) and Slumbot (about 250,000 core hours, 2 TB). Without search the same blueprint lost: -57 +/- 13 and -11 +/- 8 mbb/g. DeepStack's networks took more than 1 million core hours, and the DLS paper argues PBS-value networks are about 1,000x costlier to learn than best-response values because they learn equilibrium values. Pluribus's blueprint took 12,400 core hours (about $144 at spot prices), and the authors estimate depth-limited search cut compute and memory needs by 'probably at least five orders of magnitude'. This is a search-versus-precomputation comparison, not a search-versus-more-self-play-games comparison.

### Cost and Scale

**Compute per decision**

DeepStack: one NVIDIA GTX 1080, Torch7. Sparse re-solves of about 10^7 decision points in under 5 s. CFR iterations: preflop 1,000 (980 left out of the average), flop 1,000 (500), turn 1,000 (500), river 2,000 (1,000). Mean thinking time 3.0 s per action (median 2.3): preflop 0.2 s (cache hits), flop 5.9, turn 5.5, river 2.1; 7.2 s per hand. Pluribus: one node with two 14-core Intel Haswell E5-2695 v3 CPUs (28 cores), under 128 GB, no GPU. A single subgame search takes 1-33 s, and it averages 20 s per hand against copies of itself, about twice as fast as professionals. Modicum: a 4-core CPU and 16 GB, about 20 s per hand. Preflop MCCFR runs 30 s (rarely needed thanks to caching), flop MCCFR 10-30 s, turn 150-1,000 CFR+ iterations, river 300-2,000. The network variant spends 5-10 s evaluating all round-2 leaves before solving (about 50 MB of stored values).

**Training compute**

Pluribus blueprint: 8 days on one 64-core node (four 16-core Xeon E5-8860 v3, under 0.5 TB of the 3 TB used) = 12,400 core hours, no GPUs, about $144 at spot rates. 664,845,654 action sequences in the abstraction, of which 413,507,309 were reached. DeepStack: turn network data took 175 core-years on 6,144 CPU cores of Calcul Quebec MP2. Flop network data took half a GPU-year on 20 GPUs. Each network then trained about 350 epochs over 2 days on one GPU. Modicum: 700 core hours of MCCFR.

### Selective Search

**Which decisions and trigger**

Pluribus: in round 1 it plays the blueprint, searching only if an opponent's raise is more than $100 off every blueprint size and no more than four players remain; otherwise the raise is mapped by randomized pseudo-harmonic translation. In rounds 2-4 it always searches. A new search starts at each round boundary and whenever an opponent takes an off-tree action. So the triggers are game phase and off-blueprint opponent actions, not policy uncertainty. DeepStack and Modicum re-solve at every decision, with preflop answers cached (DeepStack's preflop mean of 0.2 s reflects cache hits). Libratus, the earlier system, searched only from round 3 on.

### Results

**Strength gain from search**

Modicum vs the same blueprint without search (AIVAT, mbb/g, 95% CI). Vs Baby Tartanian8: blueprint -57 +/- 13, naive depth-limited solving -10 +/- 8, multi-valued depth-limited solving +6 +/- 5. Vs Slumbot: -11 +/- 8, -1 +/- 15, +11 +/- 9. So +63 and +22 mbb/g from search, of which the multi-valued leaves account for +16 and +12. With network leaves instead of rollouts: -11 +/- 10 vs Baby Tartanian8. For scale, Baby Tartanian8 beat Slumbot by 36 +/- 12, and Libratus beat Baby Tartanian8 by 63 +/- 28. NLFH exploitability: with 1 value per state, depth-limited solving was worse than action translation; with 16 values it nearly matched having the bet in the abstraction, using subgames about 10,000x smaller than solving to the end. Pluribus: no ablation, which the authors say was too costly given poker variance. DeepStack: no no-search baseline exists, since re-solving is the policy. Its LBR exploitability was 0 (LBR lost 383-775 mbb/g to it), versus 3,302-4,675 for abstraction-based programs without search.

**Results vs humans or baselines**

DeepStack (Nov-Dec 2016): 44,852 hands against 33 International Federation of Poker professionals from 17 countries. +486 +/- 40 mbb/g with AIVAT (95% CI; raw +492 +/- 220). Against the 11 players who completed 3,000 hands: +394 mbb/g, with 10 of 11 individually significant; the best, Martin Sturc, lost 70 +/- 119, not significant. These were not HUNL specialists, and DeepStack never played the top bots; a later reimplementation lost to Slumbot by 63 +/- 40 mbb/g. Pluribus 5 humans + 1 AI (13 professionals, each with over $1M in winnings; 10,000 hands over 12 days): +47.7 +/- 25.0 mbb/game, p=0.028. 1 human + 5 AI (Darren Elias and Chris Ferguson, 5,000 hands each): +32.7 +/- 14.9, p=0.014. Elias was down 40.2 +/- 21.9 (p=0.033) and Ferguson 25.2 +/- 20.2 (p=0.106). Modicum: +6 +/- 5 vs Baby Tartanian8 and +11 +/- 9 vs Slumbot, using under 0.1% of Libratus's compute.

**Evaluation protocol and power**

Both used AIVAT variance reduction, which needs the agent's full-range strategy; Pluribus used a multi-player version. Pluribus used one-tailed t-tests at 95%, 10,000 hands per format, hands treated as i.i.d., seats randomized daily, humans paid $0.40-$1.60 per hand by AIVAT score. Even so, individual humans could not be separated (per-participant SEs of 86-515 mbb/g). DeepStack: 95% CIs with AIVAT, and an 85% cut in standard deviation made 3,000-hand matches significant. Modicum: AIVAT, 95% CIs of 5-15 mbb/g; the hand count is not given in the main text. Gains near 10 mbb/g needed very large samples, and Supremus vs Slumbot ran 150,000 hands for +/- 44 at one SE. Small gains are only visible with control variates and duplicate-style replays.

**Exploitability probe**

DeepStack: yes, with local best response (LBR) across several action sets. LBR lost to DeepStack in every setting (-383 +/- 219 to -775 +/- 255 mbb/g; -428 +/- 87 with fold/call only). It beat Hyperborean (4,675), Slumbot (4,020) and Act1 (3,302), all worse than always folding (750). A 2 TB full-cards abstraction also lost more than folding once action translation was needed. Caveat: LBR is only a lower bound. Zarick et al.'s DeepStack reimplementation was also unexploited by LBR (+536 +/- 68) yet lost head-to-head to Slumbot. Modicum: exact best-response exploitability in NLFH only. Pluribus: no best response, which is infeasible in six-player poker; the authors point to its steady win rate as a sign that humans found no exploitable weakness.

**Deck specificity**

Not applicable (one fixed deck), but everything is tied to a game configuration. Pluribus's blueprint is for 100-big-blind six-max with a hand-tuned action abstraction; DeepStack's networks are for 200-big-blind HUNL; bet-size sets are hand-chosen. Nothing was evaluated across variants.

**Known failures**

(1) Naive depth-limited search, with leaves valued as if everyone keeps playing the blueprint, ignores that opponents can change strategy past the horizon. The cause is the rock-paper-scissors problem; the fix is multi-valued leaves or belief-conditioned values, worth about +16/+12 mbb/g in Modicum. (2) With only the opponent choosing continuations, Modicum's searcher was too defensive; Pluribus lets the searcher choose too. (3) Self-generated opponent continuations can beat the blueprint, making the searcher overly conservative; Modicum caps them at blueprint strength. (4) Unsafe search can be highly exploitable because it assumes opponents played the computed strategy; Pluribus mitigates this by re-solving from the start of the round with opponents unfrozen. Unsafe search beat safe alternatives head-to-head in practice. (5) Re-search inconsistency: after an off-tree action, a re-search can switch the root choice from A to B even though Pluribus already played A, making later strategy nonsensical. The fix is freezing Pluribus's own taken actions for its real hand. (6) CFR's average strategy keeps poor low-probability actions; Pluribus plays the final iterate. (7) DeepStack's sparse trees void its soundness theorem. It was very expensive (over 1M core hours), and despite showing no LBR exploitability it lost to Slumbot in reimplementation (-63 +/- 40). Supremus fixed this with lower network error, better CFR convergence and finer bet sizes (+176 +/- 44). (8) Network leaves were worse than rollouts in Modicum (-11 +/- 10 vs +6 +/- 5). (9) Abstraction-based, no-search agents are heavily exploitable through action translation (LBR 3,000-4,700 mbb/g). (10) Pluribus has no guarantees outside two-player zero-sum and does not adapt to opponents.

### Fair Play

**Hidden info leak safeguards**

Leaks are prevented by construction rather than by tests. The search runs over public states and ranges, and the searcher computes its strategy for every hand it could hold. Only after that balanced strategy is computed does it pick the action for its actual hand. The opponent's real cards never enter the computation: DeepStack's re-solve uses only the public state, its own range and opponent counterfactual values. Humans played through a GUI or the ACPC dealer protocol, which sends the bot only its own cards. AIVAT uses Pluribus's full-range strategy afterwards, for scoring only. No explicit leak tests are reported.

**Rng and seed isolation**

Not discussed. There are no world copies: hidden hands are enumerated rather than sampled, and future board cards inside a search are sampled or enumerated by the solver. The dealer process holds the real deck and sends only public cards, so there is no seed for a search to leak.

### Relevance

**Relevance to our setup**

The machinery itself does not transfer. Both systems list every possible hidden hand (1,326 per player) and run CFR over the true information sets, which works only because poker hides two cards. Rocks' hidden state (the opponent's hand, life cards and deck order drawn from a 50-card list) cannot be listed, so the Rust seat copies have to stand in for a range; that is Obscuro's regime, not DeepStack's. What does transfer is the depth-limit lesson from Modicum and Pluribus, and it maps directly onto the counter-timing bug. Whether to spend a counter at 4-5 life depends on what the opponent does after the search horizon, i.e. whether the final hit comes next turn and how big it is. A search that scores its horizon by rolling out the PPO policy for both seats, or by the PPO critic, is Modicum's 'naive depth-limited solving'. It implicitly assumes the opponent will keep playing like the PPO blueprint, the rock-paper-scissors failure: the search can 'know' the opponent will not swing at the leader for the last 2,000 power. In Modicum the naive version still captured most of the gain (-57 to -10 vs Baby Tartanian8), and multi-valued leaves added the rest (-10 to +6; vs Slumbot -1 to +11). Concrete mapping: (1) Candidates: the legal counter and blocker commitments at the current defence step, pruned to the top few by PPO prior. (2) Worlds: K Rust seat copies (32-64) built only from Rocks' seat view and reused for every candidate (common random numbers). (3) Horizon: force the candidate, then roll forward through the rest of the opponent's turn, Rocks' next turn and the opponent's next attack turn (where the lethal swing happens), or to game end, which is short at 4-5 life; Pluribus also rolls out to the end of the hand. (4) Continuation strategies: after the forced move, the opponent picks among k=4 PPO variants with Pluribus's x5 reweighting: plain PPO; attack-the-leader logits x5; counter/event/blocker use x5; pass/end-turn x5; renormalized. Rocks gets the same menu, Pluribus's fix for over-defensive play. (5) Values: 1-3 rollouts per (world, continuation) (Modicum found 3 optimal), scored at terminal or by the PPO critic from Rocks' seat. (6) Aggregation: the opponent knows its own hand, so its continuation can differ per world, while Rocks' action must be the same across worlds. The cheapest version is Q(a) = mean over worlds of the minimum over opponent continuations of v(a, world, continuation). A few hundred regret-matching iterations over the small matrix also let Rocks pick a continuation shared across worlds. (7) Search only counter and block decisions at 5 life or less; like Pluribus, search where the blueprint is known to be weak. Hidden-information safety comes free if worlds are built only from the seat view, as in DeepStack and Pluribus. Cost: copies are negligible; batched PPO rollouts in lockstep make 768 rollouts per decision practical. THE ONE THING TO COPY: multi-valued depth-limit leaves. Score each candidate counter commitment against about 4 x5-biased versions of the PPO policy for the opponent, taking the worst per sampled world, instead of against a single PPO rollout or critic value. This is the Modicum/Pluribus fix for search that trusts the opponent to keep playing like your own policy.

### Not confirmed

- laptop_feasibility

<a id="item-20"></a>
## 20. ReBeL, Student of Games and Obscuro

*Belief-based search*

### Basic Info

**Name**

ReBeL (Recursive Belief-based Learning: public belief states, CFR-D search and a self-play value net), Student of Games (SoG: growing-tree CFR with sound self-play) and Obscuro (superhuman Fog of War chess via knowledge-limited unfrozen subgame solving, KLUSS)

**Year and authors**

ReBeL: Noam Brown, Anton Bakhtin, Adam Lerer, Qucheng Gong (Facebook AI Research), NeurIPS 2020; peer reviewed; arXiv 2007.13544 (v2, 29 Nov 2020). Student of Games: Martin Schmid, Matej Moravcik, Neil Burch, Rudolf Kadlec, Josh Davidson, Kevin Waugh, Nolan Bard, Finbarr Timbers, Marc Lanctot, G. Zacharias Holland, Elnaz Davoodi, Alden Christianson, Michael Bowling (DeepMind, with Sony AI, Amii and the University of Alberta on v2). Science Advances 9:eadg3256 (2023), peer reviewed. arXiv 2112.03178: v1 of 6 Dec 2021 was titled 'Player of Games'; v2 of 15 Nov 2023 is the journal version. Obscuro: Brian Hu Zhang and Tuomas Sandholm (CMU; Sandholm also Strategy Robot, Strategic Machine, Optimized Markets), 'General search techniques without common knowledge for imperfect-information games, and application to superhuman Fog of War chess'. arXiv 2506.01242 v1 2 Jun 2025, v2 28 Feb 2026; listed in the ICLR 2026 conference proceedings, so peer reviewed. Its predecessor ZS21 is Zhang and Sandholm, 'Subgame solving without common knowledge', NeurIPS 2021 (KLSS).

**Game**

ReBeL: heads-up no-limit Texas hold'em (HUNL); turn endgame hold'em (TEH, HUNL with the first two rounds check/call, about 2x10^11 infostates) for exact exploitability; Liar's Dice (1 die with 4, 5 or 6 faces, and 2 dice with 3 faces). Student of Games: chess, Go, HUNL and Scotland Yard, plus Leduc hold'em and a small Scotland Yard map ('glasses') where exploitability is exact. Obscuro: Fog of War (dark) chess as played on chess.com. You see only the squares your pieces can move to, and you win by capturing the king, with no check or checkmate.

**Hidden information**

ReBeL and SoG poker: each player's two hole cards (1,326 combinations per player). ReBeL's public belief state (PBS) is the public state plus 2 x 1,326 probabilities. Liar's Dice: each player's private dice. Scotland Yard: Mr X's location among 199 map nodes (detectives are public). Chess and Go have none. Obscuro: where the opponent's unseen pieces are. Information sets of 10^5-10^6 positions are common and more than 10^7 is rare. Common-knowledge sets are probably over 10^12 in practice, with a constructed lower bound of about 4x10^18. In 5 s/move games the average set of possible positions had 17,264 entries. Piece sets, decks and dice are fixed and known: no decklist uncertainty.

**Sources**

https://arxiv.org/abs/2007.13544 and https://arxiv.org/pdf/2007.13544v2 (ReBeL, read in full incl. appendices D, E, Table 1-2, Algorithm 1) ; https://github.com/facebookresearch/rebel (README and metadata via GitHub API) ; https://arxiv.org/abs/2112.03178 and https://arxiv.org/pdf/2112.03178v2 (Student of Games, read in full incl. supplement Tables S1-S5, GT-CFR, training process, IS-MCTS/RL baselines) ; https://arxiv.org/abs/2506.01242 , https://arxiv.org/html/2506.01242v2 and https://arxiv.org/pdf/2506.01242v2 (Obscuro, read in full incl. appendices C.1-C.8, D hardware statistics, E.1) ; https://proceedings.iclr.cc/paper_files/paper/2026/hash/9705eec26e511d7844a591ce10c33a3f-Abstract-Conference.html (ICLR 2026 listing) ; https://www.cs.cmu.edu/~sandholm/cs15-888F25/Lecture_13_KLUSS_fow-chess.pdf (Sandholm's KLUSS lecture slides) ; https://export.arxiv.org/abs/2106.06068 (ZS21 KLSS; abstract via search snippets only) ; https://arxiv.org/pdf/2007.10442 (Supremus, for the HUNL comparison table) ; https://pypi.org/project/misty-chess/ (third-party Obscuro-style engine) ; https://lichess.org/study/sja93Uc0 (the 20 games vs the top human, linked from the paper; not opened)

**Code engine availability**

ReBeL: github.com/facebookresearch/rebel, Apache-2.0, archived, about 700 stars. Liar's Dice only: C++ data generation and CFR, Python training, a recursive_eval exploitability tool, and released value-net checkpoints for 1x4f, 1x5f, 1x6f and 2x3f. The poker code and weights were deliberately withheld because of the risk of cheating. Student of Games: no official code or weights; the only hit is a 2-star community repo (moscars/student-of-games), unverified. Obscuro: no code or weights. Games are published as Lichess studies. It depends on Stockfish 14 (GPL) as its evaluator. A third-party GPL-3.0 engine, 'misty-chess' (PyPI, Sep 2026, by Brian Liou, runs at mistboard.com), says it follows Obscuro's architecture; it is not official.

### Search Method

**Search family**

All three are belief-based search with CFR-family solvers, not determinization. ReBeL: depth-limited CFR-D (or CFR-AVG, or Linear Optimistic fictitious play) on a subgame rooted at a public belief state. A value network gives infostate values at the leaves and is re-queried every iteration with the current beliefs. The same search runs in training and test, making it AlphaZero over PBSs. SoG: growing-tree CFR (GT-CFR) alternates public-tree CFR updates (regret matching+, linear averaging) with PUCT-guided expansion simulations that add public states. It is embedded in safe continual re-solving with a counterfactual value-and-policy network (CVPN) at the leaves, and is sound in the limit. Obscuro: no network and no public tree. It runs one-sided GT-CFR on the game tree itself, built over a sampled subset of possible positions, solved with predictive CFR+ (last iterate). The subgame is built by KLUSS and wrapped in Maxmargin/Resolve safety gadgets that use the previous move's solution as blueprint. Obscuro is the one that works when beliefs cannot be listed: it solves one shared tree over a few hundred sampled worlds, not independent per-world trees as in PIMC.

**Search unit and horizon**

ReBeL: the subgame always runs from the current PBS to the end of the current betting round, so the value net must cover six 'layers' of HUNL. Leaves are the PBSs at the start of the next round, scored by the value net. Liar's Dice subgames have depth 2. Off-tree opponent bets are added to the subgame. SoG: the tree is re-rooted at the previous search's closest public state, with a single branch to the current one, and grown only below the current public state. Size is set by s total expansion simulations and c expansions per CFR update: chess/Go train at SoG(400,1) and were evaluated up to 60,000; HUNL uses SoG(10, 0.01); Scotland Yard SoG(400,1). Leaves are scored by the CVPN. Obscuro: the tree grows until the clock-based time budget runs out and is carried over between moves. At 5 s/move it averaged 10.7 plies deep, 1,070,552 nodes and 14,404 infosets (181,421 nodes carried over). Each expanded node's children are scored by Stockfish 14 in MultiPV mode at depth 1, clamped to [-1, 1].

**Hidden card sampling**

ReBeL and SoG do not sample worlds for solving. They enumerate every infostate in the public state with its probability (a range), Bayes-updated under policies treated as common knowledge. In training, ReBeL samples the next root PBS from a leaf at a uniformly random CFR iteration, with epsilon = 0.25 random exploration by one agent. At test time it picks a random iteration and assumes all players' policies match it, which is its safe-search argument. SoG's expansion simulations sample an information state from the root beliefs, then a world state from it, but only to choose which nodes to add. Its re-solving gadget mixes the reconstructed opponent range with the previous search's range (alpha = 0.5). Obscuro keeps the full set P of positions consistent with all its observations, a hard consistency filter with no likelihood weighting, held in memory (usually under 10^6). Each move it samples a subset I of P uniformly without replacement, 'no more than a few hundred positions'. The KLUSS pseudocode tops up the current infoset to MinInfosetSize = 256 when the carried-over tree has fewer nodes there. The authors suggest sampling by an opponent model as future work.

**Opponent decklist assumption**

Not applicable: decks, dice and piece sets are fixed and known. In Obscuro the analogue is uniform weight over all positions consistent with its observations, with no opponent model; the authors expect model-weighted sampling to help but did not measure it. ReBeL and SoG weight infostates by Bayes under the self-play policy (common-knowledge assumption).

**Strategy fusion and fixes**

All three solve over information sets. The searcher's later decisions in the tree are tied across hidden states it cannot tell apart, so there is no strategy fusion inside the tree, unlike PIMC. ReBeL and SoG also condition leaf values on beliefs, so there is none past the depth limit either. Obscuro has two leaks. (1) At newly added sampled nodes the opponent is assumed to have perfect information: a pessimistic simplification, not fusion. (2) Leaves are scored by a perfect-information evaluator (Stockfish), which treats both sides as seeing the board past the leaf. The authors say this 'can cause game-theoretic issues' and suggest continuation strategies (Brown and Sandholm) or a learned evaluator. KLUSS drops nodes beyond second-order knowledge and keeps the searcher's distance-2 nodes unfrozen and re-optimized. That is unsafe in the worst case; KLSS has an explicit counterexample. Measured: freezing as in 1-KLSS ('KLUSS off') scored 42.0% against full Obscuro (58.0% for Obscuro, 1,000 games).

**Pimc property measurements**

None. Long et al. 2010 properties were not measured. Related: SoG's supplement shows IS-MCTS run separately from each information state in Leduc never got below 465 mbb/h exploitability over a parameter sweep. A2C reached 78 mbb/h, DQN about 900 and tabular Q-learning about 1,300, while CFR-based SoG kept falling with more training and search.

**Opponent model in search**

Equilibrium play throughout. CFR or PCFR+ solves both players, so within the subgame the opponent effectively best-responds; leaf values are equilibrium values (ReBeL/SoG networks) or Stockfish's minimax evaluation (Obscuro). SoG rebuilds its tree for opponent actions, reasoning about the opponent's behavior only through the beliefs. Obscuro 'does not know or attempt to model the opponent'. Its one-sided GT-CFR expands nodes with the non-exploring player on its current CFR strategy and the exploring player on a mix of uniform-over-support and a variance-based PUCT choice (C = 1). The exploring player alternates each iteration. No human-imitation model.

**Opponent observation in simulation**

ReBeL and SoG: each player acts on its own infostate within a common-knowledge PBS, so no omniscience. Obscuro: the KLUSS subgame keeps the opponent's information sets up to second-order knowledge relative to Obscuro's infoset, but it treats the opponent as perfectly informed at newly sampled nodes. Stockfish leaf values assume full information for both sides. So the simulated opponent is partly omniscient, which is conservative.

**Chance nodes**

ReBeL: subgames end at the start of the next betting round, before the chance deal; the value net covers the deal. All-in equities are learned rather than looked up. SoG: chance is part of the public tree, and the tree may depend on observed chance events. Obscuro: FoW chess has no chance. The Resolve gadget's root is a chance node over opponent infosets with weight alpha(J) = 1/2 * (y(J)/sum y + 1/m), mixing uniform with the blueprint's distribution. Turning that off (uniform root) scored 46.7% against full Obscuro (53.3%, 10,000 games).

**Depth and leaf evaluation**

ReBeL: fixed depth to the end of the betting round. HUNL value and policy nets are MLPs with 6 hidden layers of 1,536 units, GeLU and LayerNorm, Huber loss; input 1 + 1 + 1 + 5 + 2 x 1,326 (beliefs over both players' hands). Liar's Dice uses 2 x 256. In TEH, ReBeL reached the exploitability of about 125 iterations of full-game tabular CFR, where top poker agents use 100-1,000. SoG: no fixed depth. More expansion simulations raised Go Elo from +1426 at SoG(800,1) to +1970 at SoG(16000,10), and chess from +268 at SoG(8000,10) to +420 at SoG(60000,10). Leduc exploitability falls with more simulations even at 1 CFR update per simulation. CVPNs: poker MLP 6 x 2048, Scotland Yard MLP 6 x 512, chess/Go AlphaZero ResNets. Obscuro: average depth 10.7 plies with Stockfish 14 depth-1 MultiPV leaves. Swapping in a hand-made evaluator (material plus visible squares) scored 18.1% against full Obscuro (Obscuro 81.9%, 1,000 games), yet that version still beat ZS21 55.0% over 10,000 games. Each doubling of think time scored 52.3%-56.7% against the previous level, from 1/16 s up to 16 s per move: about +16 to +47 Elo per doubling, diminishing.

**Action factoring for multiselect**

Not applicable to subset choices. Poker bet sizing is abstracted. ReBeL uses at most 8-9 hand-chosen pot fractions, perturbed by +/-0.1 pot in training, and adds off-tree actions at test time. SoG uses randomized betting abstractions that cut about 20,000 actions to 4-5, with bet size drawn uniformly from 0.5-1.0 pot per hand. SoG expands the top k children by prior (k = 1 in perfect-information games, all children in imperfect-information games). Obscuro enumerates chess moves and limits final play by purification. No pointer networks or action prefixes.

**Sample sharing and variance reduction**

ReBeL and SoG: exact enumeration of infostates, so every action is evaluated against the same beliefs. ReBeL's exploitability numbers average 1,024 sampled playthrough policies (an upper bound). SoG builds 50 seeded policy samples and reports min/mean/max. Obscuro: every candidate move is solved inside one subgame over the same sampled positions, which amounts to common random numbers by construction. Sampled positions persist through the carried-over tree, and there is a minimum of 256 nodes in the current infoset. No study of where more sampled positions stop helping.

**Search regularization to blueprint**

No KL regularization. ReBeL gets safety by playing the policy of a random CFR iteration and passing down that iteration's beliefs, with no added constraints. It notes that a poor early iteration can be drawn and uses Linear CFR so early iterations carry little weight. SoG: safe re-solving gadget (opponent terminate/follow at counterfactual-value bounds from the previous search) plus alpha = 0.5 mixing toward the previous opponent range, which 'empirically improves the performance'. Obscuro: the previous move's solution is the blueprint. It builds both a Maxmargin and a Resolve gadget, using Maxmargin when all margins can be made nonnegative and Resolve otherwise. Alternate values come from u(x, y | J) instead of best-response values, for stability. New infosets start on Stockfish's best child. Purification samples among up to 3 'stable' actions only when margins are nonnegative; otherwise it plays the top action deterministically, which is the practical 'don't let noisy search mix in bad moves' guard.

### Net Integration

**Policy prior use**

ReBeL: an optional policy network warm-starts CFR in each subgame, which converged faster in TEH (Fig. 2) than value net alone. SoG: the CVPN policy head is the PUCT prior (softmax temperature 1.5 for chess/Go, 1 for poker/Scotland Yard). The expansion policy is 0.5 x PUCT + 0.5 x the CFR average policy, and the top-k children by prior are expanded. Obscuro: no policy net. New infosets are initialized to Stockfish's best child, and exploration is PUCT-like with empirical-variance bonuses.

**Value net use**

ReBeL: the infostate-value network is trained by bootstrapping. Targets are the root infostate values that CFR-D search computes at PBSs visited in self-play, a supergradient of the PBS value. Leaf PBSs for training are sampled at a random CFR iteration so the network is accurate where search queries it, so it is calibrated by construction. A network trained on random PBSs 'fails to learn anything valuable' (Fig. 2). Training on real game outcomes is mentioned as a bias/variance alternative. SoG: CVPN value head (Huber) trained on (a) TD(1) game outcomes on the main line (sample probability 0.2 in Go, 0 elsewhere) and (b) GT-CFR re-solves of PBSs queried during search. Queries per search are 1 in chess, 0.9 in HUNL and 0.3 in Scotland Yard. Recursive queries (0.1-0.2) cover leaves off the self-play line. Obscuro: no learned value. It uses Stockfish 14's neural evaluation, a perfect-information critic, at depth 1, clamped.

**Search for training targets**

ReBeL and SoG both use search during training as well as at play time. ReBeL: every self-play decision runs the full CFR-D search. Root values go to the value-net buffer (12M circular, sampled uniformly), and optionally average subgame policies to the policy buffer, so it is expert iteration over PBSs. Measured in TEH: the self-play value net nearly tracks an oracle 'perfect value net' curve, a random-belief value net learns nothing useful, and adding the policy net speeds convergence; these are curves, not a single number. SoG: 'sound self-play' runs GT-CFR inside the safe re-solving gadget at every decision so searches stay consistent. Policy targets are the GT-CFR root policies, and value targets are re-solved queries plus outcomes. Against search-free RL in Leduc (A2C 78, DQN about 900, tabular Q about 1,300 mbb/h), SoG's exploitability keeps decreasing with training steps and search. Obscuro: play time only; nothing is trained.

**Cheap search tricks**

ReBeL: policy-net warm start for CFR; Linear CFR; CFR-AVG; cached preflop subgames; single-threaded CPU CFR with network calls for leaves; at most 9 actions. SoG: fractional c (HUNL SoG(10, 0.01) adds one node per 100 CFR updates); virtual losses for ceil(c) parallel simulations; k = 1 expansion in perfect-information games, which cuts network calls from O(T^2) to O(T). Searches start from scratch, with no warm start across moves. Obscuro: three threads sharing one tree, one running lock-free PCFR+ and two expanding with locks. When time runs out, expansion stops first and PCFR+ runs a little longer. One-sided expansion focuses on nodes either player actually reaches (two-sided scored 46.7% against it, Obscuro 53.3% over 10,000 games). The tree is reused from the previous move. One Stockfish MultiPV call per expanded node scores all children. PCFR+ last iterate, with no averaging, uses the jitter in stopping time as implicit mixing. Partial pruning makes CFR iterations sublinear in tree size.

**Training throughput vs search tradeoff**

No paper compares search-based training with simply playing more games at equal compute. Indirect evidence: SoG, at roughly the TPU budget of its AlphaZero baseline, is weaker than AlphaZero in chess and Go. It won 2/400 games against AlphaZero(s=8000, 800k steps) in Go; the authors attribute this to MCTS being more efficient than CFR in perfect-information games. In HUNL SoG beat Slumbot by only 7 +/- 3 mbb/hand, versus ReBeL's 45 +/- 5 and Supremus's 176 +/- 44. Obscuro needs no training and shows that real-time search with an off-the-shelf evaluator suffices; even a trivial evaluator beat the earlier state of the art.

### Cost and Scale

**Training compute**

ReBeL HUNL: 90 DGX-1 machines (8 x 32 GB V100 each, 720 GPUs) for data generation and one machine for training. 1,750 epochs of 2.56M examples (about 4.5B examples), batch 1,024; wall-clock not given. TEH: 300 epochs. Liar's Dice: 1 GPU plus 60 CPU threads, 1,000 epochs of 25,600 examples. SoG: 'a similar amount of TPU resources' to the AlphaZero baseline, which used 3,500 concurrent actors each on one TPUv4 for 800k steps. Steps: chess 3M, Go 1M, HUNL 1.1M, Scotland Yard 17M; wall-clock not given. Obscuro: none.

### Selective Search

**Which decisions and trigger**

All three search every decision. ReBeL caches preflop subgames and re-solves when an opponent takes an off-tree action. SoG searches every move in play and in self-play. Obscuro searches every move with a time budget set from its remaining clock. None uses a learned or uncertainty-based trigger.

### Results

**Strength gain from search**

ReBeL: no HUNL comparison against the network without search. In TEH, search with the self-play value net reaches an exploitability equal to about 125 full-game CFR iterations. In Liar's Dice, ReBeL CFR-D at depth 2 with 1,024 iterations has exploitability 0.015-0.024, versus 0.001-0.002 for full-game tabular CFR, which becomes intractable as games grow. SoG: more search, same network: Go +544 Elo (SoG(800,1) +1426 to SoG(16000,10) +1970) and chess +152 Elo (SoG(8000,10) +268 to SoG(60000,10) +420). Leduc exploitability drops with simulations. Obscuro: think time doubling from 1/16 s to 16 s per move scored 56.4%, 56.5%, 56.7%, 54.0%, 53.7%, 52.3%, 52.4% and 52.3%, each over 10,000 games against the previous level. Technique ablations against full Obscuro: purification off scored 29.8% (Obscuro 70.2%), KLSS-style freezing 42.0% (58.0%), two-sided GT-CFR 46.7% (53.3%), simple evaluator 18.1% (81.9%). GT-CFR alone, with the other improvements off, beat ZS21's LP-based search 72.6%.

**Results vs humans or baselines**

ReBeL HUNL: beat Baby Tartanian8 by 9 +/- 4 and Slumbot by 45 +/- 5 mbb/g (+/- 1 SD), and LBR by 881 +/- 94. Against Dong Kim (the human who lost least to Libratus): +165 +/- 69 (1 SE) over 7,500 hands, raw +358 +/- 188. SoG HUNL: beat Slumbot by 7 +/- 3 mbb/hand over 3.1M hands and LBR by 434 +/- 9. Chess: SoG(60000,10) +420 Elo, above Stockfish 8 with 4 threads and 1 s (+382) but below AlphaZero at 60k simulations (+592). Go: SoG(16000,10) +1970, about 1,100 Elo above Pachi at 100k (+869) but far below AlphaZero (+3139). Scotland Yard: 55% against PimBot (a determinized MCTS) even at 10M PimBot simulations, 2,000 games per point. Obscuro: 85.1% against ZS21 (+834 =33 -133). 97% (+97 =0 -3) in 100 completed games against chess.com FoW players rated 1450-2006. 80% (+16 =0 -4, +241 Elo, p = 0.0118 exact binomial) against the #1-rated FoW blitz player (2318, Aug 2024), 20 games at 3+2. 1,000-0 against a random player.

**Evaluation protocol and power**

ReBeL: AIVAT; +/- is 1 SD for bots and 1 SE for the human match (7,500 hands). Exact exploitability in TEH (one fixed board, $20,000 stacks) and Liar's Dice. SoG: AIVAT over 3.1M HUNL hands. The text says 95% CI, but Table 2 says one standard error; I did not resolve the conflict. Round-robin of 200 games per pair (100 per color) for chess/Go Elo; 2,000 games per Scotland Yard point with roles swapped; 50 seeds for exploitability ribbons. Obscuro: 1,000- or 10,000-game AI-vs-AI matches, all ablations significant at z > 5. The human evidence is small (20 games against the top player, decided mostly by blunders), and 17 of 117 amateur games were excluded. Small gains are visible only in the 10,000-game AI matches.

**Exploitability probe**

ReBeL: exact exploitability in TEH and Liar's Dice, with Liar's Dice upper bounds from averaging 1,024 sampled policies; in HUNL, an LBR (call for two rounds, then fold/call/pot/all-in) lost 881 +/- 94. SoG: exact exploitability in Leduc and the glasses map, decreasing with training and simulations; in HUNL, a fold/call LBR lost 434 +/- 9, whereas the same style of LBR beats Slumbot (Slumbot loses 522 +/- 50 to it). Obscuro: no best-response test, since the game is far too large; only the random-opponent sanity check and the Nash gap of the last iterate in the expanded tree, 'approximately equivalent to half a pawn'.

**Deck specificity**

Not applicable: no deck choice. Networks are trained per game. ReBeL randomizes stack and bet sizes during training so one network handles arbitrary stacks and bets in real time. Obscuro relies on a game-specific perfect-information evaluator (Stockfish), and the authors note that this, along with storing the full set of possible states, may not carry over to more complex games.

**Known failures**

ReBeL: (1) value and policy inputs grow linearly with the number of infostates per public state, which the authors call intractable for games with little common knowledge such as Recon Chess; (2) the theory covers only two-player zero-sum; (3) value nets trained on random beliefs fail, so self-play coverage is essential; (4) the toy example shows unsafe search can be exploited (RPS: a pure Paper response), and the random-iteration fix can draw a weak early iteration, mitigated by Linear CFR; (5) the poker code was not released. SoG: (1) weaker than AlphaZero at similar compute in chess and Go; (2) a small HUNL margin against Slumbot (7 +/- 3) compared with ReBeL (45) and Supremus (176); (3) requires listing infostates per public state, and the authors suggest a generative model that samples world states as the fix; (4) heavy compute; run time quadratic in GT-CFR iterations; no warm start between moves; hand-chosen betting abstractions; c = 1 not always best. Obscuro: (1) KLUSS and KLSS are unsafe in the worst case (an explicit KLSS counterexample exists), justified as 'often sound in practice' and better when the blueprint is weak; (2) the perfect-information evaluator and the perfect-information opponent at new nodes can distort play, with continuation strategies or a learned evaluator suggested as fixes; (3) storing every possible state and sampling uniformly may not scale; (4) one-sided GT-CFR may never expand parts of the tree (still convergent); (5) without purification, noisy PCFR+ strategies put weight on bad moves (29.8% vs full Obscuro); (6) it lost 3 of 100 games to amateurs and 4 of 20 to the #1 player, mostly by material blunders; (7) it does not model or exploit weak opponents. Note: the research outline calls Obscuro/KLUSS 'sound search when beliefs can't be listed'; the paper itself says it is not sound in theory.

### Fair Play

**Hidden info leak safeguards**

ReBeL and SoG build PBSs only from public observations plus policies, and compute strategies for every infostate, so the true opponent cards never enter. Obscuro maintains P purely from its own observation history. Sampled positions come from P, and the opponent's real position is never used. No explicit leak tests are reported in any of the three.

**Rng and seed isolation**

Not discussed in any of the three. Obscuro uses wall-clock stopping jitter as implicit randomization of the last PCFR+ iterate; that is about mixing, not seed isolation. Its sampled positions come from its own observation-consistent set, so no engine seed is shared with the live game.

### Relevance

**Relevance to our setup**

ReBeL and SoG are the imperfect-information versions of AlphaZero and expert iteration, but both need a public belief state that lists every information state with its probability. That is 2 x 1,326 in HUNL and 199 Mr X nodes in Scotland Yard, and the value-net input and output grow with that count. ReBeL names this as its main limitation; SoG calls enumeration 'prohibitively expensive' in some games and proposes sampling world states. Rocks' hidden state (opponent hand multiset, life cards, deck order) cannot be listed, and their training budgets (720 V100s; thousands of TPUv4 actors) are far beyond one laptop, so neither is usable as-is. Two lessons carry over. (a) ReBeL: a value net trained on random beliefs learned nothing useful, so values must be trained or checked on the states the search actually reaches. If the PPO critic scores search leaves, measure its calibration on leaves produced by seat-copy search (states after a forced counter, mid-opponent-turn, at 1-5 life), not only on ordinary self-play states. (b) SoG: per-world IS-MCTS stayed at 465 mbb/h or more exploitability in Leduc, while CFR-based search kept improving. Per-world search can be exploited in principle, separately from its head-to-head strength. Obscuro is the match: search when beliefs cannot be listed, on a 6-core desktop, with no training. Mapping: Obscuro's set P of consistent positions corresponds to the Rust seat copy's redraw space (both decklists minus seen cards). Its uniform sample of a few hundred (minimum 256) corresponds to K seat copies. Its central move is to put all sampled worlds into ONE game tree. Rocks' nodes with identical Rocks observations form a single information set, so the counter/block choice now and Rocks' later counter/block choices in the same opponent turn are tied across worlds. PIMC lets those later choices 'know' whether the opponent holds a +2000 event, which makes early counter spending look safer than it is. At each sampled world the opponent is treated as fully informed, which is conservative. The tree is solved with PCFR+ (or plain regret matching+) and the last iterate is played with purification. Stockfish's role is taken by the PPO critic. It is a seat-view critic, so it cannot play the omniscient-leaf role; a perfect-information critic trained PerfectDou-style would be the closer match. Natural depth limit: the end of the opponent's current attack turn, or the opponent's next turn when at 4-5 life, scored by the critic. Obscuro's ablations rank what matters: purification (it lost 70-30 when off), unfrozen re-optimization of the searcher's own nearby nodes (58-42), evaluator quality (82-18), one-sided expansion (53-47). Warnings: KLUSS is unsound in theory, so measure it with seeded duplicate games against the plain PPO policy. An opponent treated as omniscient plus perfect-information leaves bias toward over-defending, the opposite of today's mis-timing, so check that it does not swing into hoarding counters. THE ONE THING TO COPY: Obscuro's single joint subgame over about 256 seat-consistent sampled worlds. Rocks' decisions are merged into information sets by Rocks' own observations, the opponent is fully informed per world, the tree is solved with a few hundred PCFR+ iterations, and play is purified to the top action unless the solve's margin is nonnegative. That is the smallest step from PIMC that removes strategy fusion at Rocks' later counter/block choices without listing beliefs.

### Not confirmed

- compute_per_decision
- laptop_feasibility

<a id="item-21"></a>
## 21. Pokemon Showdown search bots

*Net-guided search with hidden information*

### Basic Info

**Name**

Pokemon Showdown search bots. Foul Play: determinized (PIMC) root-parallel DUCT MCTS on the Rust poke-engine, with likelihood-weighted opponent-set sampling. PokeChamp: LLM-guided depth-limited minimax. Context from the PokeAgent Challenge benchmark (NeurIPS 2025 competition), plus Wang 2024 (PPO actor-critic + test-time MCTS) as the only net-guided search bot found

**Year and authors**

(1) Foul Play: Patrick Mariglia (pmariglia). Open-source community project; Metamon cites it as Mariglia 2019. Python engine rewritten in Rust as poke-engine; MCTS replaced expectiminimax. Blog post 11 May 2025, Smogon re-introduction thread from 5 Jul 2025. Not peer reviewed, but Mariglia wrote its method appendix (E.1.2) in the PokeAgent paper. (2) PokeChamp: Seth Karten, Andy Luu Nguyen, Chi Jin (Princeton), arXiv 2503.04094 (Mar 2025), ICML 2025 (PMLR 267:29205-29222). Peer reviewed. (3) PokeAgent Challenge: Seth Karten, Jake Grigsby, and about 30 co-authors including competition teams (Mariglia for FoulPlay), plus advisors Milani, Vodrahalli, Zhang, Fang, Zhu and Jin (Princeton, UT-Austin, CMU, NYU, Google DeepMind). arXiv 2603.15563 (16 Mar 2026, v2, CC BY-NC-SA 4.0). Listed as a NeurIPS 2026 poster (track not stated on the page); the competition ran Jul-Dec 2025 at NeurIPS 2025. (4) Context: Jett Wang, 'Winning at Pokemon Random Battles Using Reinforcement Learning', MIT M.Eng thesis, Feb 2024, advisor Joshua Tenenbaum. Not peer reviewed; only the abstract and a secondary citation were readable. Metamon (Grigsby et al., RLJ 2025, arXiv 2504.04395) is a search-free offline RL comparison point.

**Game**

Competitive Pokemon singles on Pokemon Showdown: 2 players, zero-sum, simultaneous moves, stochastic (damage rolls, crits, accuracy, secondary effects). About 9 legal actions per turn (up to 4 moves, each optionally with Terastallization in Gen 9, plus up to 5 switches); battles last about 20-100 turns. Foul Play plays singles in all generations, without Z-moves or Dynamax. It won the PokeAgent Gen 9 OU track and has ladder results in Gen 9 OU, Gen 9 Random Battle and Blitz, Battle Factory, and Gen 1-5 OU and random formats. PokeChamp was evaluated in Gen 9 OU and Gen 8 Random Battles. The PokeAgent battling track used Gen 1 OU and Gen 9 OU.

**Hidden information**

Mostly team construction. Gen 9 OU has team preview, so all 6 opposing species are known from turn 1. Hidden per opposing Pokemon until revealed: its 4 moves, item, ability, EV/nature spread (hence exact stats) and Tera type. PokeAgent puts the effective Gen 9 OU team space at about 10^37.8 (Gen 1 OU about 10^23.5). Gen 1-4 OU have no team preview, so unrevealed teammates are also hidden; PokeAgent notes Gen 1 OU has greater effective hidden information. Random Battles: the opponent's species are hidden until switched in, but each species has fewer than a dozen possible sets from a known generator, so the information is nearly open. Both sides choose simultaneously each turn, so the opponent's current action is hidden too. Hidden information shrinks fast: damage taken, move order, item effects and revealed moves narrow the set space as the battle goes on.

**Sources**

https://github.com/pmariglia/foul-play (README plus source read via the GitHub API: fp/search/main.py, fp/search/standard_battles.py, fp/search/random_battles.py, fp/search/helpers.py, fp/modes/base.py, fp/modes/standard_battle.py, fp/modes/random_battle.py, fp/config.py, fp/battle/inference.py function list); https://github.com/pmariglia/poke-engine (README, src/mcts.rs read in full, src/mcts_threaded.rs header, src/genx/evaluate.rs constants); https://pmariglia.github.io/posts/foul-play (author's write-up and ladder table); https://www.smogon.com/forums/threads/re-introducing-foul-play-a-competitive-pokemon-battle-bot.3767378/ (author posts, Jul-Dec 2025); https://arxiv.org/html/2603.15563 (PokeAgent paper, full text: Sections 3, 5, Appendix B, D.1, E.1); https://neurips.cc/virtual/2026/poster/139132 (NeurIPS 2026 poster listing); https://arxiv.org/html/2503.04094v1 (PokeChamp paper); https://github.com/sethkarten/pokechamp (README, pokechamp/llm_player.py tree_search, bayesian/team_predictor.py); https://arxiv.org/html/2504.04395v2 (Metamon: Section 5.4 Foul Play matches, Appendix A on Wang 2024 and Huang & Lee 2019); https://dspace.mit.edu/handle/1721.1/153888 (Wang 2024 thesis record and abstract; the PDF returned HTTP 429 and was not read).

**Code engine availability**

Foul Play: public, GPL-3.0. Python 3.11+; builds the Rust engine from source per generation (e.g. make poke_engine GEN=gen9); Docker image; actively maintained (last push Oct 2026). poke-engine: public, MIT, Rust with Python bindings (poke-engine on PyPI, docs at poke-engine.readthedocs.io). It offers expectiminimax, iterative deepening, MCTS, a damage calculator, and an instruction generator with apply/reverse. No learned weights: the evaluation function is hand-tuned. PokeChamp: public, MIT (sethkarten/pokechamp), runs on poke-env and a local Showdown server, supports GPT/Gemini/Llama/Ollama/OpenRouter backends; it uses pretrained LLMs, so there are no task weights. PokeAgent: public live leaderboard and resources at pokeagentchallenge.com; Metamon code, 30 checkpoints, 4M human-derived trajectories, 18M synthetic trajectories and 200K+ teams released (Metamon repo MIT). Wang 2024: no public code found.

### Search Method

**Search family**

Foul Play is PIMC/determinization with an MCTS solver per world. Each decision samples N complete opponent teams (sets), turning the game into N perfect-information stochastic simultaneous-move games. Each world gets an independent decoupled-UCT (DUCT) MCTS in poke-engine: each side picks its own move by UCB1 (c = sqrt(2)) at every node, and chance outcomes are sampled by probability. Root visit shares are averaged across worlds (root parallelization). It is not ISMCTS: there is no shared information-set tree and no re-determinization within a tree. PokeAgent calls it 'root-parallelized MCTS in imperfect-information battling'. It replaced expectiminimax, which reached about 5 turns deep and treated the opponent as moving after the bot, which the author says is not how Pokemon works. PokeChamp is depth-limited minimax over a single filled-in world: max over a few candidate own actions, min over a few predicted opponent actions, with an LLM scoring leaves. Wang 2024 is an AlphaZero-like MCTS guided by a PPO actor-critic; details unverified.

**Search unit and horizon**

Foul Play: one turn's action (move, move with Tera, or switch, including the team-preview lead) is chosen at the root. Each simulated turn is a joint simultaneous move pair, and the tree goes many turns deep: about 10+ turns on promising lines and 2-3 on unpromising ones (author and PokeAgent appendix). Each MCTS iteration expands one new joint-move node and scores it with the static evaluation. There are no rollouts to game end; terminal states score 1 or 0. PokeChamp: the default depth K = 2 in the code means one joint turn (our action, opponent action) is simulated, then the leaf state is scored by the LLM (a 1-100 win-likelihood score, falling back to HP difference). The paper describes a generic depth-k minimax but does not report k.

**Hidden card sampling**

Foul Play (fp/search/standard_battles.py, random_battles.py, battle/inference.py). Each decision draws num_battles worlds, each given weight 1/N. Within a world, each alive opposing Pokemon gets one complete set. (1) Hard consistency filters: candidate sets are pruned by set_makes_logical_sense and by inference from the battle log. Damage dealt and taken (checked against poke-engine damage rolls) narrows stats and items. Move order on equal priority sets min/max speed ranges, and outspeeding implies Choice Scarf. Weather lasting more than 5 turns implies the extending item. Using a status move rules out Assault Vest. Taking hazard damage rules out Heavy-Duty Boots. Hidden Power type is limited by observed effects. Revealed moves, item, ability and Tera are kept. (2) Prior weights, in order. First, a full team set from TeamDatasets (teams scraped from Smogon forums and public replays, filtered for consistency), picked uniformly. The author notes dataset counts do not reflect the real distribution. This is used always if no moves are known, otherwise 75% of the time. Second, a TeamDatasets spread/item/ability plus a separately sampled moveset. Third, Smogon usage-stat trait combinations weighted by count, with moves drawn by usage rate adjusted as 1 - (1 - rate)^(1/k). Movesets with more already-known moves are upweighted (x2 or x3). (3) Unrevealed Pokemon (no team preview, e.g. Gen 1-4 OU): a species is drawn from the top 50 by mean teammate co-occurrence with the revealed Pokemon in usage stats. In Random Battles it is drawn from the generator's pool with its team-building constraints (no more than 3 Pokemon weak to one type, 2 of a type, 1 shared 4x weakness, or 1 species), and set weights follow set counts. The mega-evolution item is sampled by usage. (4) Not done: no likelihood weighting by the opponent's decision choices (e.g. that a switch suggests a counter); all evidence comes from mechanics and observed outcomes. Worlds per decision: num_battles = parallelism x multiplier (1, 2 or 4; see which_decisions_and_trigger). The author suspects diminishing returns beyond about 8 worlds but has no data. PokeChamp: no world sampling. The paper fills hidden stats with Smogon usage statistics plus LLM-estimated attack/defense stats. The current repo adds a naive-Bayes predictor trained on about 1M replay-inferred Metamon teams: P(species | teammates), and P(config | species) boosted by (1 + matched revealed moves)^2. It is used as a point (MAP) estimate.

**Opponent decklist assumption**

The opponent's team, the TCG decklist analogue, is a meta prior conditioned on what has been revealed. In Gen 9 OU the 6 species are known from team preview, so only sets are drawn: from format-specific Smogon usage stats (--smogon-stats-format can override which stats file is used), scraped forum teams and replay-derived sets, then filtered by revealed information. Without team preview, unknown teammates come from usage-stat co-occurrence. In Random Battles the generator's known set pool is used, which is close to exact. No ablation measures the effect, but the author's claim is consistent: Foul Play performs best when it has reliable information about the opponent's team, and set prediction matters as much as, or more than, accurate and fast search. The ladder pattern fits this but is confounded by format: GXE is 88% in Gen 9 Random Battle and 81% in Battle Factory (#1), vs 80% in Gen 9 OU. The author calls Gen 3 OU teammate sampling 'very non-scientific' with room to improve. PokeChamp uses usage-stat and naive-Bayes point estimates, with no measured effect.

**Strategy fusion and fixes**

Foul Play is plain PIMC. Inside each sampled world both players see everything, so its search assumes it knows the opponent's sets for the whole 10-turn horizon (strategy fusion), and the simulated opponent knows our full team (opponent omniscience). Neither effect is measured, discussed or fixed. Three things soften it: (a) worlds are re-sampled every turn after inference has narrowed the sets, so hidden information shrinks quickly; (b) root decisions are averaged over worlds before choosing; (c) DUCT handles simultaneous moves correctly within a world, so the opponent does not get to react to our move, unlike PokeChamp's sequential minimax. In Pokemon most hidden information (sets) is revealed or strongly constrained within a few turns, so PIMC's errors are plausibly small; that is not verified. PokeChamp: a single world plus min-over-opponent minimax makes it pessimistic. It effectively assumes the opponent sees our move and knows our team, and the paper reports no fix.

**Pimc property measurements**: Not measured for any Pokemon bot found (no leaf correlation, bias or disambiguation numbers).

**Opponent model in search**

Foul Play: within each world, a symmetric DUCT game solver. The opponent picks its move at every node with its own decoupled UCB1 on 1 - score, with all its legal actions considered. This is an approximate equilibrium or best-response-style model, not a human model or a policy net. There is no opponent-behavior inference (e.g. from past switching tendencies), and the same hand-crafted evaluation drives both sides. PokeChamp: the opponent's candidate replies are (1) the heuristic best-damage move from a turns-to-KO estimate, (2) the best-matchup switch, and (3) an LLM-predicted opponent action from an opponent-perspective prompt. Minimax takes the worst case over them. Top-1 opponent action prediction was only 13-16%, against random below 1%, and the authors say the model under-predicts switching.

**Opponent observation in simulation**

Foul Play: opponent omniscience. The opponent's DUCT selection runs on the full sampled state, which includes our real, fully known team, moves and items, plus its own sampled set. It does not act on its own seat view, though at the root only our team is exactly known. PokeChamp: the opponent prompt is built from the simulated state with our side fully visible to it.

**Chance nodes**

poke-engine generates, for each joint move pair, a list of outcome branches with probabilities ('instructions': accuracy, secondary effects, crits, damage). Selection samples one outcome in proportion to its probability, so likelier paths get more search. Damage roll grouping: the 16 damage rolls (85-100%) and the crit chance are clustered by whether they KO, and each non-KO group is averaged with its probabilities summed, instead of exploring all 32 values. Damage branching is done only at the root and its children (MCTS_DAMAGE_BRANCH_DEPTH = 2); deeper nodes do not branch on damage. States are mutated and reversed by instruction lists, not copied. PokeChamp handles stochastic outcomes such as accuracy with expected values in its damage-formula simulator.

**Depth and leaf evaluation**

Foul Play uses no rollouts and no learned value. Each new node is scored by a hand-crafted evaluation (src/genx/evaluate.rs) summing HP and alive bonuses (30 per alive Pokemon, 100 x HP fraction), stat-boost terms with nonlinear multipliers, status penalties (frozen -40, toxic -30, asleep/paralyzed/burned -25), substitute +75, screens, and hazards (Stealth Rock -10, Sticky Web -25). Tera use costs -75. The score is sigmoid(0.0125 x (eval - root_eval)), tuned so about 200 points saturates near 1, and terminals score 1 or 0. Depth comes from MCTS selectivity: 10+ turns on promising lines vs about 5 for full-width expectiminimax, and the change to MCTS was motivated by that depth gain. The author says the eval was tuned by trial and error and is not fully optimized; algorithmic tuning did not work. Its weakness is long-term planning: it values only clear HP gains within about 10 turns and struggles with slow or stall strategies. A third-party attempt to replace the eval with a neural net was too slow; MCTS iterations fell enough that head-to-head results were much worse (author, Smogon, Dec 2025; no numbers). PokeChamp: an LLM scores the leaf 1-100 after one simulated turn, with HP difference as fallback, and LLM evaluation is restricted to shallow depth to save time.

**Action factoring for multiselect**

Not needed: Pokemon singles has about 9 atomic actions per turn, all enumerated. Tera is encoded as separate actions (e.g. 'move-tera'), and mega evolution the same way. The team-preview lead choice is searched as a switch. There are no subset choices like counter commitments.

**Sample sharing and variance reduction**

All root actions are evaluated in the same N sampled worlds, because each world's tree covers every legal root move, so candidate moves share sampled sets (common random numbers at the world level). Chance outcomes inside each tree are sampled independently, using Rust rand::rng() per search. Aggregation: for each move, the visit share in each world, weighted by the world's sample weight (1/N), is summed. Moves with at least 75% of the top move's aggregate share are kept, and one is drawn in proportion to share. That smooths noise and makes play less predictable. More worlds are used when information is scarce. Where extra worlds stop helping is not measured; the author guesses about 8. The threaded per-world MCTS uses virtual loss (3 visits).

**Search regularization to blueprint**

None; there is no blueprint policy. The only regularizing step is the final choice: randomized selection among moves within 75% of the best aggregated visit share, instead of argmax. PokeChamp restricts the search to LLM-proposed and heuristic candidates, which acts as hard pruning toward an LLM prior rather than KL regularization.

### Net Integration

**Cheap search tricks**

Foul Play / poke-engine: (1) A Rust engine that applies and reverses instruction lists instead of copying full states (copies are expensive in later generations). (2) Damage-roll grouping into KO and non-KO clusters, with damage branching only in the first 2 plies. (3) A static eval instead of rollouts. (4) Root parallelism over worlds via a Python ProcessPoolExecutor (--search-parallelism), plus optional threads per world (--search-threads, a lock-free tree with virtual loss). (5) A wall-clock budget per world (--search-time-ms, default 100 ms). It shrinks the number of worlds when the player's Showdown timer is at or below 60 s, and runs a second batch of searches if time allows. (6) The poke-engine README example shows 25,000 MCTS iterations in 100 ms on one Gen 4 state, about 250k iterations/s per thread. PokeChamp: a damage-calculator shortcut that the LLM can choose instead of minimax when our KO comes no later than the opponent's; at most 2 opponent actions per node in the optimized tree; LLM evaluation only at shallow depth.

**Training throughput vs search tradeoff**

Not tested at equal compute. Indirect evidence from the competition: 13 of 16 PokeAgent qualifiers extended the public offline-RL baselines. Hand-built search (Foul Play) won Gen 9 OU 50-14 over a 50M-parameter actor-critic (Q), but offline RL (PA-Agent) won Gen 1 OU, where Foul Play qualified only 8th. Metamon's search-free offline RL drew with Foul Play in Gens 3-4 and beat it in Gens 1-2 over 300-battle matches. The authors link this to shallower effective search depth in the longer early-gen games. The evidence suggests search is not uniformly better than scaled learned policies, and that it depends on format, horizon and engine fidelity.

### Selective Search

**Which decisions and trigger**

Foul Play searches every decision, including team preview. The world budget adapts to how much is unknown and to the clock. Standard formats (search_params): 2x parallelism worlds at team preview or when the opposing active has fewer than 3 known moves, 1x otherwise, cut to 1x when 60 s or less remain. Random Battles: early in the game (3 or fewer opposing Pokemon revealed, and the active has shown no moves), 4x worlds at half the time each (2x under time pressure); otherwise 2x (1x under pressure). So high hidden information buys more shallow worlds, and low hidden information buys deeper search per world. PokeChamp has a game-condition trigger. When the damage calculator finds a move that KOs no slower than the opponent can KO us, the LLM is asked whether to take that move directly or run minimax. Otherwise minimax runs.

### Results

**Strength gain from search**

No clean 'same evaluator without search' ablation exists for Foul Play. Its whole decision rule is search, and the only reported comparison is that the switch from expectiminimax (about 5 turns) to MCTS (10+ turns) helped, without numbers. The neural-eval variant was worse head-to-head (unquantified). PokeChamp vs the same LLMs without the minimax harness: in Gen 9 OU against the Abyssal heuristic bot, PokeChamp (GPT-4o) won 84% vs PokeLLMon (GPT-4o) 40% and One-Step-Lookahead 44%. PokeChamp (Llama 3.1 8B) won 56%, and beat PokeLLMon (GPT-4o) 64% head-to-head. PokeChamp (GPT-4o) beat PokeLLMon (GPT-4o) 76% head-to-head. In the Gen 9 OU mirror without Tera: 90% vs 60%. In Gen 8 Random Battles without Dynamax: 70% vs 56%. Wang 2024 vs search-free PPO: cross-format only. Huang & Lee 2019 (PPO, no search) reached 1677 Glicko-1 / 72% GXE in Gen 7 Random Battle, and Wang's PPO+MCTS reached 1756 Glicko-1 / 79.5% GXE and peak rank 8 (1693 Elo) in Gen 4 Random Battle. Different formats, so not a controlled gain.

**Results vs humans or baselines**

Foul Play on the human Showdown ladder, by format, with GXE recorded after Glicko deviation fell below 50: Gen 9 OU 80% GXE (peak 1879, top 100); Gen 9 Random Battle 88% (peak 2341, top 50); Gen 9 Random Battle Blitz 84% (2018, rank 1); Gen 9 Battle Factory 81% (1624, rank 1); Gen 3 OU 71% (1815, peak rank 4, which the author calls a lucky run); Gen 4 Random Battle 85% (1728, rank 3); Gen 5 OU 76%. The author calls it above average when its predictions are good, but not consistently dominant at the top of the ladder. PokeAgent Gen 9 OU: #1 qualifier, outperformed the private organizer baselines on all metrics, a close semifinal against PA-Agent, and a 50-14 win over Q in the best-of-99 final; it was also the #8 qualifier in Gen 1 OU. Metamon offline RL: drew Foul Play in Gens 3-4 and beat it in Gens 1-2 (300 battles per generation, poke-engine v0.31.0). PokeChamp: projected ladder Elo 1300-1500, top 30%-10% (Gen 9 OU, Sep 2024). Excluding timeout losses (about one third of games), it won 76%. Its rating was 1268 vs bots, and PokeChamp-Fast was rated 1150-1310. PokeAgent's overall verdict: the strongest baselines are competitive with top humans but not superhuman.

**Exploitability probe**

No formal best-response attack on any search bot. Informally, the Foul Play author says it is certainly exploitable by an opponent who knows it is playing a bot. PokeChamp's paper reports that human players who knew they faced it found and exploited its under-prediction of switching. PokeAgent tracks head-to-head win rates among top entries (Fig. 8) but does not run exploiters.

**Deck specificity**

The engine and search are format-generic, but the build is per generation (Cargo features, e.g. gen4 or gen9). The evaluation weights are global and hand-tuned with a Gen 9 focus; older generations are less vetted, and Gen 1-2 are least tested. Set-prediction data is per format (Smogon stats, team datasets). Foul Play plays fixed teams from fp/teams (a random team from a folder per battle), and the author says it does best with offense or balance and worse with stall. Team choice clearly matters in this domain. PA-Agent selected teams by tournament (keeping those above 60% win rate against 50+ lineups), and Q's biggest jump came from changing its team set. There is no measurement of deck/team effect vs search effect for Foul Play.

**Known failures**

Foul Play: (1) Short horizon and HP-centric eval: it sees at most about 10 turns and values only clear HP gains, so it is weak at slow plans and against stall. Cause: a static eval with no long-term value; no fix yet beyond the NNUE- and PUCT-style ideas the author mentions. (2) Hidden-set errors: much weaker in open-information formats when sets are mis-predicted, and Gen 3 OU teammate sampling is crude. Fix: more inference rules and better data (an ongoing data refactor). (3) PIMC defects (strategy fusion, opponent omniscience) are unmeasured and unaddressed. (4) A neural-net eval was too slow and lost head-to-head because iterations collapsed. (5) Engine infidelity: poke-engine is 'not a perfect engine'; it lacks Z-moves and Dynamax, and older generations are less tested. (6) Exploitable by humans who know it is a bot. (7) Resource-heavy at its strongest settings. PokeChamp: about a third of ladder losses were timeouts. It falls to stall because its value underweights chip damage, and it switches excessively under uncertainty while under-predicting opponent switches. Humans exploited this. Its single-world minimax is pessimistic, and its opponent prediction is only 13-16% top-1.

### Fair Play

**Hidden info leak safeguards**

Structural. Foul Play is an ordinary Showdown websocket client. It receives only its own side's request JSON and the public battle log, the same as a human client, and rebuilds the opposing side from that log plus set datasets. The real opposing sets live only on the Showdown server, so there is nothing to leak. Each world is built by deep-copying the bot's belief state and filling unknowns from data. PokeChamp likewise plays through poke-env. Neither project describes explicit leak tests.

**Rng and seed isolation**

Structural. The live battle's RNG runs on the Showdown server. Foul Play's world sampling uses Python's random module, and poke-engine's MCTS uses its own per-search Rust RNG (rand::rng()). Neither touches the server's seed, so the bot cannot learn the real damage-roll or crit sequence. No explicit seeding policy is described.

### Relevance

**Relevance to our setup**

Foul Play is the strongest working example of 'sample the opponent's hidden configuration from a meta prior with hard consistency filters, then search each world'. It is also a warning about net-scored deep search. Mapping to Rocks: the human's unseen OPTCG cards correspond to Pokemon sets. Our 'redraw from both decklists minus seen cards' corresponds to Foul Play's sampling from datasets filtered by revealed evidence; our case is stronger if the decklist is known, closer to Random Battles, where Foul Play is at its best. What transfers: (1) Hard consistency filters from observed mechanics. Foul Play rules out sets from damage, speed order, item effects and move use. In OPTCG we could rule out hands from the opponent's revealed plays, passes, and failures to counter or trigger when it would clearly have paid. (2) Evaluate all candidate actions in the same N worlds, aggregate per-world preferences weighted by world probability, then choose randomly among near-best options. (3) Spend more worlds and shallower search when uncertainty is high, fewer worlds and deeper search when it is low, and shrink the budget under time pressure. What does not transfer: deep DUCT MCTS with a hand eval at about 250k iterations/s. With a 0.63 ms Python net at the leaves we get about 150x fewer evaluations, and Foul Play's author reports the NN-eval version lost for exactly this reason. Also, Foul Play's opponent is omniscient inside each world, and no one has measured what that costs. For a counter or block decision, where the human's hand matters, we should instead run the opponent's continuation on its own seat view in each copy. The one thing to copy: Foul Play's world-shared, probability-weighted root aggregation with a 'within 75% of best' randomized pick, applied to the handful of counter commitments, with each world scored by a shallow rollout plus the value head rather than a deep tree. PokeChamp's lesson is smaller: a cheap game-condition gate (skip search when a simple calculation already shows a clear lethal or safe line) saves most of the search budget.

### Not confirmed

- policy_prior_use
- value_net_use
- search_for_training_targets
- compute_per_decision
- training_compute
- laptop_feasibility
- evaluation_protocol_and_power

<a id="item-22"></a>
## 22. Cicero and piKL

*Opponent model in search*

### Basic Info

**Name**

Cicero and piKL: KL-regularized search that pulls each player's policy toward a human-imitation anchor. Covers piKL-Hedge (Jacob et al. 2022), DiL-piKL and RL-DiL-piKL / Diplodocus (Bakhtin et al. 2022, ICLR 2023), and Cicero (Meta FAIR, Science 2022)

**Year and authors**

Three linked Meta AI (FAIR) papers, all peer reviewed. (1) piKL: Athul Paul Jacob, David J. Wu, Gabriele Farina, Adam Lerer, Hengyuan Hu, Anton Bakhtin, Jacob Andreas, Noam Brown, 'Modeling Strong and Human-Like Gameplay with KL-Regularized Search', arXiv 2112.07544 (Dec 2021, v2 Feb 2022), published at ICML 2022 (PMLR 162, pp. 9695-9728, as cited by the Cicero paper). (2) DiL-piKL / Diplodocus: Anton Bakhtin, David J. Wu, Adam Lerer, Jonathan Gray, Athul Paul Jacob, Gabriele Farina, Alexander H. Miller, Noam Brown, 'Mastering the Game of No-Press Diplomacy via Human-Regularized Reinforcement Learning and Planning', arXiv 2210.05492 (Oct 2022), ICLR 2023 poster. (3) Cicero: Meta Fundamental AI Research Diplomacy Team (FAIR), Bakhtin, Brown, Dinan, Farina, Flaherty, Fried, Goff, Gray, Hu, Jacob, Komeili, Konath, Kwon, Lerer, Lewis, Miller, Mitts, Renduchintala, Roller, Rowe, Shi, Spisak, Wei, Wu, Zhang, Zijlstra, 'Human-level play in the game of Diplomacy by combining language models with strategic reasoning', Science 378:1067-1074 (online 22 Nov 2022, issue 9 Dec 2022), doi:10.1126/science.ade9097, with an 82-page supplement.

**Game**

Mainly Diplomacy: 7 players, simultaneous moves, general-sum, mixing cooperation and competition. DiL-piKL targets the no-press variant (no messages). Cicero plays full-press Diplomacy with private natural-language negotiation, in 5-minute-turn blitz games on webDiplomacy.net. The piKL paper also covers chess and Go (MCTS with human-imitation priors such as Maia) and, in Appendix L, 2-player Hanabi (piKL-SPARTA).

**Hidden information**

There are no hidden cards and no deck. The Diplomacy board and all past orders are public. What is hidden: (a) this turn's orders, because moves are simultaneous; (b) in full-press, private pairwise messages between other players, which Cicero never sees but which can coordinate their orders; (c) other players' intentions and how honest their messages are. So the uncertainty is about opponent policy, not hidden state, and that is what piKL models. Hanabi, from the piKL appendix, is the only true hidden-card case: your own hand is hidden, and a learned belief model samples it.

**Sources**

https://arxiv.org/abs/2112.07544 and https://arxiv.org/html/2112.07544v2 (piKL full text, including Table 7 search parameters and Appendix L on Hanabi); https://arxiv.org/abs/2210.05492 and https://arxiv.org/html/2210.05492v1 (DiL-piKL / Diplodocus full text, including Tables 1, 2 and 7 and Appendix H.2); https://gwern.net/doc/reinforcement-learning/imperfect-information/diplomacy/2022-bakhtin.pdf (Cicero Science article, full text read); https://gwern.net/doc/reinforcement-learning/imperfect-information/diplomacy/2022-bakhtin-supplement.pdf (Cicero supplementary materials, sections E.1-E.4, I and Table S15 read); https://www.science.org/doi/10.1126/science.ade9097 (official DOI); https://github.com/facebookresearch/diplomacy_cicero (README read via the GitHub API: code layout, licenses, RL launch configs).

**Code engine availability**

Public: github.com/facebookresearch/diplomacy_cicero holds the code for both Cicero and Diplodocus, and the repository is now archived (read-only). Code license is MIT. The fairdiplomacy_external subfolder (game rendering, webDiplomacy connector) is under a separate AGPL variant. Model weights are released under CC-BY-NC 4.0 as an encrypted download; the README gives the decryption password. The webDiplomacy human game and dialogue data is NOT released, so the supervised and imitation stages cannot be reproduced. RL can be rerun on top of the released pretrained models. In the code, DiL-piKL is internally called 'bqre1p' (fairdiplomacy/agents/bqre1p_agent.py), and Cicero's pairwise and correlated planning is in br_corr_bilateral_search.py. No code is linked for the chess, Go or Hanabi piKL experiments.

### Search Method

**Search family**

Belief and equilibrium-based search: per-turn regret minimization (Hedge / FTRL-style, mirror-descent-like) with KL regularization toward an anchor policy. It is not PIMC and not ISMCTS. Each Diplomacy turn is treated as a one-shot simultaneous-move subgame. Every player's policy over a small candidate set is updated iteratively, roughly as pi(a) proportional to tau(a) * exp(Q(a)/lambda), and the averaged iterates converge to an equilibrium of the KL-regularized game. That convergence is proven for 2-player zero-sum; for general-sum the guarantee is regret bounds and staying near the anchor. Variants: piKL-Hedge (single lambda), DiL-piKL (lambda sampled per iteration from a distribution of player 'types'), and CoShar piKL / Cor-BR (a regularized joint, correlated anchor, used in RL). In chess and Go, piKL is plain AlphaZero-style PUCT MCTS with a human-imitation prior; Grill et al. 2020 show PUCT is approximately KL-regularized policy optimization, with c_puct setting the strength. In Hanabi it is SPARTA-style single-step search with a KL term.

**Search unit and horizon**

The unit is one full turn of orders for one power: a joint action over all its units, treated as one atomic action. The horizon is 1 ply: the joint action of all 7 players is applied, and the value net scores the resulting state. piKL in Diplomacy uses rollout length 0, while the earlier SearchBot of Gray et al. 2020 rolled out 2 move phases. Cicero does a '1-step rollout' following the joint action and then applies the RL value model. Budgets: piKL used 30 candidate actions per player and 512 search iterations. DiL-piKL at test time samples up to 30 candidates per player (50 during RL training) with 256 iterations. Cicero runs 256 DiL-piKL iterations per pairwise computation over 35 candidates per player. Chess and Go used 50 PUCT playouts per move.

**Hidden card sampling**

Not applicable as card sampling: Diplomacy has no hidden state to determinize. The analogous step is sampling the other players' possible actions, and here it is learned and conditioned on observations. (1) Candidates for each player come from the policy nets, not enumeration. In piKL and Diplodocus these are the up-to-30 most likely actions under the imitation or RL policy (top-p 0.95, at most 3.5 or 6 candidates per unit). In Cicero, 30 are sampled from the dialogue-conditional anchor, and up to 1,024 more come from the cheaper dialogue-free RL policy. The top 30 of those, ranked by the RL policy, are rescored under the anchor, and the top 35 of the combined 60 by anchor probability are kept, with their relative anchor probabilities as a tabular anchor. (2) Likelihoods come from the anchor net, which conditions on board, order history, the dialogue Cicero has seen, and player rating, so observed behavior and messages reshape the prior. piKL then reweights by value. (3) Correlation from unseen private dialogue: Cicero samples N = 1,000 joint actions of the other six players from the product of their independent piKL policies. Each sample is reweighted by self-normalized importance sampling, using the ratio of the joint (correlated) RL policy to the product of its per-player marginals. (4) In the Hanabi appendix, the hidden hand is sampled from a learned belief model (the same one for all variants). Unregularized greedy SPARTA with exact beliefs scored 23.49, close to the learned-belief numbers.

**Opponent decklist assumption**

Not applicable: there are no decks. The nearest analogue is the assumption about what kind of player the opponent is, and that is explicit and measured. DiL-piKL treats each lambda as a player type, with a common-knowledge prior over types. Cicero used a uniform prior over 6 log-spaced lambda values from 0.001 (nearly value-maximizing) to 0.3 (nearly imitation). Diplodocus at test time used a uniform prior over {1e-4, 1e-3, 1e-2, 1e-1} for every player and played lambda = 1e-4 itself. In RL training it used 2 types: {1e-4, 1e-1} for Diplodocus-Low and {1e-2, 1e-1} for Diplodocus-High. The anchor is conditioned on player rating, and at inference Cicero conditioned on the top rating bucket so it imitates strong players. The papers report that sampling lambda from a distribution beat a single fixed lambda, and that DiL-piKL agents beat a best response to the plain imitation (BC) policy (BRBot): 29%/28% vs 18% population score, and tournament Elo 181/152 vs 119. The rating-conditioning effect is not reported separately.

**Strategy fusion and fixes**

Strategy fusion does not arise as in PIMC. There is no determinization of hidden state, and search is one ply over a public board with a value net at the leaf, so the agent never plans as if it will later know hidden cards. The analogous risk is assuming opponents know things they do not, and Cicero fixes it explicitly. Dialogue is private, so Cicero predicts each other player j by pairwise DiL-piKL between itself and j only. Both anchors condition only on the Cicero-j conversation, board and history, and the other five players are sampled from the dialogue-free RL policy conditioned on Cicero's and j's actions. This stops, for example, an adversary's predicted policy from reacting to a coordination it cannot see. Correlation among the others is then restored by importance sampling. In Hanabi, SPARTA-style one-step search with a blueprint continuation avoids fusion. How much any of this costs is not separately measured.

**Pimc property measurements**: Not measured; these are not PIMC methods, and the Long et al. 2010 properties are not discussed.

**Opponent model in search**

This is the core contribution. Each other player is modeled as a piKL agent that maximizes its expected value against everyone else's policy minus lambda * KL(pi_j || tau_j). Here tau_j is a human-imitation anchor: in no-press, a BC net; in Cicero, a dialogue-conditional seq2seq model fine-tuned from BART-large on webDiplomacy. All players are solved jointly by regret minimization, so each opponent is neither minimax nor 'same policy as me' but human-like and value-seeking. DiL-piKL samples each player's lambda each iteration from a type distribution, so opponents are a mixture from near-imitation to near-optimal. In both Diplodocus and Cicero, the agent's own type is also sampled during the equilibrium computation, because others cannot know it, but the agent actually plays a low-lambda, near-best-response policy. Cicero's final choice: it plays argmax over a_i of u_i(a_i, predicted joint policy) + lambda * log tau_i(a_i), with lambda = 3e-3. That is far smaller than the lambdas used for others, so dialogue strongly shapes predictions of others but only breaks ties for Cicero's own move. Comparisons: a pure best response to BC (BRBot) was clearly weaker. Unregularized self-play agents (DORA, DNVI) diverge from human conventions and do badly with humans: DORA ranked 32nd, Elo -20, 13% average score. In chess and Go, the same human-imitation net (Maia-style) is the prior for both sides.

**Opponent observation in simulation**

The board is public, so there is no seat-view issue for state. Cicero is careful about information sets for dialogue. The anchor model was trained to predict all players' actions from the viewpoint of a particular player A, using only the conversations A took part in. Pairwise piKL predicts player j from what j could know (its conversation with Cicero), not from Cicero's full view. The other five players in each pairwise computation come from a dialogue-free RL policy that sees no private messages. So the simulated opponents act on their own information, not on an omniscient view of Cicero's conversations. In Hanabi piKL-SPARTA, the searcher samples its own hidden hand from the belief model. The partner is the blueprint acting on its own observations, as in SPARTA.

**Chance nodes**

There are none: Diplomacy is deterministic given the joint orders. The only randomness is in sampling candidate actions and opponent actions inside the regret iterations, plus the 1,000-sample importance-sampled joint policy. Hanabi draws, in the appendix, are handled by belief sampling and rollouts as in SPARTA.

**Depth and leaf evaluation**

A value net scores the state after a 1-ply joint action. There are no rollouts to game end, and piKL's rollout length is 0. What the value net is trained on mattered more than depth. piKL used a value net trained on human games (the 'improved BC value'). Diplodocus and Cicero learned value by self-play RL with piKL search in the loop, so the value assumes human-like, but less blunder-prone, continuation play; the authors credit this for correctly valuing positions that need precise play, such as stalemate lines. Ablation in Cicero (Table S15): replacing the RL value with a supervised value trained only on human games cut Cicero's score against six imitation agents from 32.0% to 25.8%. Diplodocus Appendix H.2: DiL-piKL at inference on top of imitation-trained policy and value barely beat plain Hedge, but on RL-DiL-piKL-trained policy and value it helped greatly. No depth ablation: 1 ply was used throughout, and Gray et al.'s 2-phase rollouts were dropped.

**Action factoring for multiselect**

A Diplomacy turn is a combinatorial subset-style choice: one order for each of up to 17+ units, with supports that must match other units. The full action space is far too large to enumerate. It is factored by sampling whole-turn candidates from an autoregressive policy: an LSTM order decoder over units in the no-press nets, or a seq2seq Transformer that writes order strings in Cicero. They keep the top-k by likelihood (30 to 35), capping how many candidates may differ only in one unit's order (max candidates per unit: 3.5 in piKL, 6 in Diplodocus RL), and then search over these as atomic actions. Cicero mixes candidates from two nets: the dialogue-aware anchor gives human-plausible actions, while the RL policy finds unusual but better ones. The joint space of all players (35^7, over 10^10) is never enumerated; it is handled by per-player policies plus sampling. For a TCG, the analogue is generating whole counter-commitment subsets from the policy, keeping a few, and searching over them as atomic options.

**Sample sharing and variance reduction**

Inside each regret iteration, opponents' actions are sampled once from their current policies. Then every candidate action of the updating player is scored against that same sampled opponent joint action, as the counterfactual value u_i(a, a_-i^t) for all a. That is effectively common random numbers across candidates. The step size eta is set each iteration from the observed standard deviation of the player's utility (a Brown et al. 2017 heuristic). Cicero rescales every lambda by sqrt(Var_i(s))/c with c = 0.05. Var_i(s) is the empirical variance of player i's value over 100 rollouts of the raw policy to the next movement or negotiation turn, plus a small epsilon. The effect: high-variance positions get proportionally stronger pull toward the anchor, so noise does not drive deviations. All lambdas are also multiplied by 10 on the first turn. The papers do not study where more iterations or samples stop helping; 256-512 iterations were fixed.

**Search regularization to blueprint**

This is the whole point of the method. Objective: U_i = u_i(pi_i, pi_-i) - lambda_i * KL(pi_i || tau_i). Note the reverse KL direction relative to MCTS's implicit KL(tau || pi). Theorem 1 bounds the average policy's KL to the anchor by about (1/lambda)(regret/T + constant), so lambda directly caps how far search can move. Settings used: piKL in Diplomacy, lambda = 1e-1 (keeps imitation-level human-prediction accuracy) or 1e-3 (stronger). DiL-piKL / Diplodocus at test time: a uniform distribution over {1e-4, 1e-3, 1e-2, 1e-1}, with the agent playing lambda = 1e-4. On turn 1 it samples from {1e-2, 1e-1.5, 1e-1, 1e-0.5} and plays 1e-2. BRBot is the lambda = 0 limit against lambda = infinity opponents. Cicero: 6 log-uniform values from 0.001 to 0.3 for predicting others, scaled by value standard deviation and x10 on turn 1, and lambda = 3e-3 for its own best response. Cicero RL (Cor-BR): fixed lambda = 0.03 with 100 samples. Chess and Go: c_puct plays the role of 1/lambda, and c_puct = infinity is the raw net. Hanabi: lambda from 0.5 to 50 (larger because Hanabi's utility range is 0-25). Effects: piKL at lambda = 0.1 scores about 1.4x the imitation anchor while matching its prediction accuracy. At lambda = 1e-3 it beats unregularized search head-to-head by about 5% and has about 6 points higher human-prediction accuracy. In Hanabi, greedy 2-player piKL-SPARTA at lambda = 0.5 scored 23.72 vs 19.98 for unregularized SPARTA.

### Net Integration

**Policy prior use**

The policy is used five ways. (1) Candidate generation: top-k samples from the imitation or RL policy, so search never considers moves outside them. (2) Anchor: tau(a) multiplies exp(Q/lambda) in every piKL update, so it is both a prior and a regularizer. (3) In chess and Go, it is the PUCT prior. (4) Cheap opponent model: Cicero uses the dialogue-free RL policy, conditioned on its own and player j's actions, to sample the other five players in each pairwise computation. It also uses it to measure correlation for importance sampling. (5) Tie-breaker for Cicero's own move: + lambda * log tau_i(a_i). The RL policy proposal net is trained on search outputs, so in Diplodocus and Cicero the prior improves with training.

**Value net use**

piKL in Diplomacy: a value net trained on human games to predict final score (improved BC value). Diplodocus: value from RL-DiL-piKL self-play, a DORA/DNVI-style 1-step value-iteration target computed from the equilibrium policy each turn. Cicero: value from RL-Cor-BR self-play. The loss regresses V(s) toward the policy-weighted value of successor states under the search policy, a 1-step bootstrapped target, so it learns values that assume human-like correlated continuation play. Because the data-generation workers ran the same search, the value is trained on the state distribution the search reaches. Calibration is not reported directly, but the ablations show the source of the value is decisive: 32.0% vs 25.8% (RL vs human-only value in Cicero), and no gain from DiL-piKL over IL nets vs a large gain over RL nets (Diplodocus H.2). The authors note there are only about 100,000 final outcomes in the webDiplomacy data. Final outcome is a very noisy label for an intermediate state, which is why RL was needed for the value. Table S11: RL-Cor-BR's value beat RL-DiL-piKL's against coordinating agents but lost in populations of independent agents. The value needs to match the population you will face.

**Search for training targets**

Both regimes appear. piKL (2021) is play-time only: it searches over fixed imitation-learned nets in chess, Go, Diplomacy and Hanabi. Diplodocus and Cicero use search in the training loop, AlphaZero/ReBeL/DORA-style expert iteration. Data workers run the regularized search on every turn of self-play games. Policy targets are the search policy, and value targets are 1-step values under it. Both go to a shared replay buffer while trainer workers update and broadcast the nets. In Diplodocus, the anchor stays fixed through training to keep RL near human play. Measured differences: (a) Population score (Table 1, 1,000 games per test): Diplodocus-Low 29% and -High 28%, vs DNVI-NPU 20%, BRBot 18%, DNVI 15%, HedgeBot (play-time piKL on IL nets) 14%, DORA 13%, SearchBot 7%. (b) In the human tournament, Diplodocus-High had Elo 181 vs DORA's -20. (c) Running DiL-piKL only at inference on IL nets did not beat Hedge; the gain needed RL-DiL-piKL-trained nets (H.2). (d) Cicero: the RL value is worth about +6 points over a human-only value (32.0% vs 25.8%). (e) Fig. 3: unregularized RL (DORA, DNVI) loses human-prediction accuracy and score vs HedgeBot as training goes on, while Diplodocus-High gains score and keeps prediction accuracy.

**Cheap search tricks**

1-ply search with no rollouts (rollout length 0). The action space is cut to 30-35 policy-sampled candidates per player. 256-512 regret iterations. The step size is set automatically from utility standard deviation. A cheap dialogue-free RL policy stands in for the 5 non-focal players in each pairwise computation. Self-normalized importance sampling of 1,000 joint actions avoids enumerating 35^7 joint actions. Chess and Go use only 50 playouts. Cicero data-parallelized order sampling, message sampling and state-value evaluation over 8 GPUs to answer messages within about 15-30 s. During RL, Cor-BR replaces the infeasible full CoShar piKL with one regularized best-response step using 100 samples.

**Training throughput vs search tradeoff**

Not tested at equal compute. No experiment compares search-generated targets with simply playing more self-play games for the same budget. The relevant evidence is qualitative: unregularized self-play RL (DORA) produced a strong but human-incompatible agent, and search in the loop is what kept the agent human-compatible. Search-free imitation of humans is cheap but weak and exploitable.

### Cost and Scale

**Compute per decision**

Cicero (blitz, 5-minute turns): one machine with 80 Intel Xeon CPU cores and 8 NVIDIA V100 GPUs. Message generation took 10-30 s. Planning runs one 256-iteration pairwise DiL-piKL per other player (6 of them) over 35 candidates each, plus 1,000 importance-sampled joint actions, and is rerun as dialogue changes. Diplodocus (human tournament): 256 iterations, up to 30 candidates per player, under a 5-minute-per-turn limit. Per-move wall-clock is not given. piKL in Diplomacy: 30 candidates, 512 iterations, value-net leaves. Chess and Go: 50 playouts per move. None of the papers reports raw simulations per second.

**Training compute**

Large-cluster scale. Cicero's dialogue models were trained on 128 V100 GPUs for 250K steps and on 256 V100 GPUs for 100K steps. The dialogue-free policy/value net used 32 V100 GPUs for 400 epochs of supervised training. The repo's RL launch commands for both Cicero and Diplodocus use launcher.slurm.num_gpus=256 on a Slurm cluster (single 8-GPU machines are possible but very slow). Data: 125,261 webDiplomacy games, of which 40,408 had dialogue (12.9M messages). The piKL Go imitation net trained on 8 GPUs for 64 epochs (about 475k minibatches). RL wall-clock and self-play game counts are not stated in the text I read.

### Selective Search

**Which decisions and trigger**

Every decision is searched: each movement, retreat and build phase. Cicero also replans as new messages arrive. There is no uncertainty-gated or selective search. There are two state-dependent knobs. (1) Cicero multiplies lambda by 10 on the first turn. Diplodocus switches to a higher-lambda set on turn 1 and plays lambda = 1e-2 instead of 1e-4. Both keep openings human-like and diverse. (2) Cicero scales all lambdas by the standard deviation of the value estimate, so deviation from the anchor is effectively trusted only where value differences are large relative to noise. That acts as a soft, continuous trigger rather than an on/off one.

### Results

**Strength gain from search**

Large in every domain. Diplomacy, piKL on imitation nets: at lambda = 0.1, about 1.4x the anchor's score with the same human-prediction accuracy. In the 8-agent pool, where parity is about 14.3%, piKL-HedgeBot scored 32.9% vs the imitation policy's 7.9%. Cicero (Table S15, 280 games per matchup, 40 per power): Cicero scored 32% against six imitation agents (its anchor without planning). One imitation agent against six Cicero agents scored 4.5%. Removing the RL value cut Cicero to 25.8%. Diplodocus: inference-time DiL-piKL over IL nets gave little gain over Hedge (H.2), but DiL-piKL with RL-trained nets more than doubled the population score of prior agents (29% vs 13-14%). Chess and Go: MCTS with 50 playouts over a human-imitation prior raised top-1 human-move prediction slightly. Maia1900 went from 53.2% to 54.3%, and Go from 57.8% to 58.5%; the chess table in the HTML is partly garbled, so these are approximate. Many settings won more than 85-90% of games against the raw imitation net (1,000 games per setting). Hanabi: the sampled imitation policy scored 8.81; 1-player piKL-SPARTA at lambda = 0.5 scored 21.16 vs unregularized 20.56. With greedy play, IL scored 19.72 and 2-player piKL-SPARTA-G 23.72 (4,000 games, standard error about 0.03).

**Results vs humans or baselines**

Cicero played 40 anonymous games in a webDiplomacy blitz league from 19 Aug to 13 Oct 2022. It ranked in the top 10% of participants who played more than one game, and 2nd of 19 who played at least five. Its mean score was 25.8%, more than double the 12.4% average of its 82 opponents. It also placed 1st in an 8-game tournament with 21 participants. Diplodocus played a 200-game no-press tournament against 62 humans, beginner to expert, with one bot and six anonymous humans per game. Diplodocus-High was ranked 1st (Elo 181, 27% +/- 4% average score over 50 games) and Diplodocus-Low 3rd (Elo 152, 26%). Both had higher average scores than every human who played more than two games. BRBot was 6th (Elo 119, 23%) and DORA 32nd (Elo -20, 13%). Against prior bots in the population test: Diplodocus 29%/28% vs DNVI-NPU 20%, BRBot 18%, HedgeBot 14%, DORA 13%, FPPI-2 9%, SearchBot 7%, SL 6%.

**Evaluation protocol and power**

Diplodocus tournament: 50 games per agent with a 5-minute turn limit and a stochastic game end. Ratings use multi-player BayesElo (prior SD about 350), which corrects for opponent strength and which power was drawn. The authors state the error margins are large, so the results do not conclusively show it beats the best humans or separate it from BRBot. Population tests: 1,000 games per agent, with the 7 seats sampled from a fixed baseline pool. Cicero: 40 human games; bot-vs-bot ablations of 280 games each (40 per power, one agent A vs six agents B); fewer matchups with Cicero as B because six Cicero agents are expensive. piKL: 1,000 games per c_puct in chess and Go, and 4,000 games per setting in Hanabi, with standard errors reported. The authors also note nontransitivity: head-to-head win rate against an earlier version is uninformative in general-sum Diplomacy, so populations are used. A few points' difference is detectable in the 1,000-game population tests but not in the 40-50-game human evaluations.

**Exploitability probe**

No formal best-response attack was run against any of the agents; exploitability is also ill-defined in 7-player general-sum Diplomacy. Two informal probes. (1) Cicero's authors show imitation agents are easily manipulated by sending many friendly messages, while talking more to Cicero has negligible effect on outcomes; planning removes that exploit. (2) Three human experts gave qualitative reviews of the Diplodocus agents; one called Diplodocus-Low's alliance logic predictable and 'potentially exploitable'. For 2-player zero-sum games, piKL's theory gives convergence to the equilibrium of the regularized game, which bounds exploitability only relative to that regularized game.

**Deck specificity**

Not applicable: no decks. The nets are trained for the standard 7-power Diplomacy map, and the anchor conditions on power, player rating and dialogue. The papers' comparisons show that the source of the nets (human anchor plus RL value trained with search) mattered more than the search algorithm alone.

**Known failures**

(1) Behavior cloning alone is brittle and exploitable: the anchor learns spurious correlations, such as friendly messages implying friendly moves. Fix: piKL reweights the anchor by value. (2) Unregularized self-play RL drifts from human conventions and plays badly with humans (DORA: Elo -20). Fix: piKL and DiL-piKL inside the RL loop with a fixed human anchor. (3) Search only at inference over imitation nets gives little gain (Diplodocus H.2), and a human-only value is noticeably worse than an RL value (25.8% vs 32.0%). Fix: train the value with search in the loop. (4) piKL-Hedge did not clearly improve human-prediction accuracy over imitation in Diplomacy, and theory covers only 2-player zero-sum. (5) Joint correlated piKL (CoShar) is infeasible (35^7 joint actions), so it was approximated by Cor-BR and importance sampling. A value trained to expect coordination underperforms among agents that do not coordinate (Table S11). (6) Cicero-specific: intents in messages can leak its own plans to adversaries, so it filters candidate messages by value impact (accepted messages preferred 62% of the time). The language model hallucinates or contradicts intents; filters caught 83% of nonsense and had 65% recall on intent violations. (7) Expert critiques: Diplodocus-Low was sometimes too aggressive for tournament scoring and was judged inconsistently by experts. (8) Human evaluations are small (40-50 games per agent), so claims against top humans are not conclusive.

### Fair Play

**Hidden info leak safeguards**

There are no hidden cards to protect. Cicero played anonymously through webDiplomacy's normal interface, so it saw only its own conversations, the same as any player. The information-set discipline is in the models: the anchor predicts all players from one player's viewpoint using only that player's conversations, and pairwise piKL keeps each opponent's predicted policy from using dialogue it did not see. The leak Cicero did guard against runs the other way: its own plans leaking through its messages. It handles this with value-based message filtering. No tests for hidden-state leaks are described, because none apply.

**Rng and seed isolation**

Not applicable or not described: Diplomacy has no hidden random state such as deck order, and the papers do not discuss RNG seeding for search.

### Relevance

**Relevance to our setup**

Rocks's counter and block choices are small simultaneous-feeling subgames. We pick a counter commitment for this attack; the human picks how to continue the turn (next attacker, target, events). piKL tells us how to (a) model that human and (b) stop noisy search from overriding the PPO policy. Mapping: the anchor tau for our side is the PPO policy. The opponent's anchor is the PPO policy evaluated on the opponent's seat view in each Rust world. Later, it could be a 'ranked-player' imitation net trained on ranked human OPTCGSim logs (34 logs is far too few today), conditioned on rating as Cicero did. Payoffs Q(our commitment, their continuation) come from averaging the PPO value over about 32 seat-copy worlds redrawn from both decklists minus seen cards. Then run a few hundred iterations of KL-regularized Hedge. The opponent's policy is tau_opp * exp(Q/lambda_opp) with lambda_opp drawn from a small set (DiL-piKL), so the human is neither minimax nor a copy of us. We then play argmax over a of [E Q(a) + lambda_self * log pi_PPO(a)], with lambda_self small. The one thing to copy is Cicero's noise-scaled regularization: multiply lambda by the standard deviation of the world-sampled value estimates. Search then overturns the PPO counter choice only when the gain clearly exceeds sampling noise, which directly targets the risk that PIMC noise spends counters badly at 4-5 life. Caveats: (1) the big gains in Diplomacy needed a value net trained on states the search reaches. Inference-only search over imitation nets barely helped, so check our PPO value's calibration on post-counter states before trusting the leaves. (2) Diplomacy has no hidden cards, so the hidden-information part, redrawing the human's hand, must come from PIMC-style sampling, not from this work.

### Not confirmed

- laptop_feasibility

