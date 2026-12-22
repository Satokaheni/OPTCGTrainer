import random, statistics, sys, threading, time
import optcg_engine as eng
db = eng.CardDb.load(); rd = lambda n: open(f"../decks/{n}.txt").read()
def position(seed, target):
    g = eng.FullGame.new(db, rd("rocks"), rd("buggy_user"), seed % 2, seed)
    rng = random.Random(seed)
    while True:
        d = g.full_decision()
        if d is None: return None
        if d["state"]["turn"] >= target: return g
        g.apply(rng.randrange(len(d["actions"])))
mode = sys.argv[1]
if mode == "length":
    lens = []
    for seed in range(1000, 1050):
        g = eng.FullGame.new(db, rd("rocks"), rd("buggy_user"), seed % 2, seed); rng = random.Random(seed); n = 0
        while (d := g.full_decision()) is not None:
            g.apply(rng.randrange(len(d["actions"]))); n += 1
        lens.append(n)
    print("decisions per game over 50 random FullGame.new games: mean %.1f median %d min %d max %d" % (statistics.mean(lens), statistics.median(lens), min(lens), max(lens)))
if mode == "positions":
    res = {k: [] for k in ("seat_copies_per_s","steps_per_s","decisions_per_s","py_moves_per_s","py_games_per_s")}
    seed = 100
    for k in range(20):
        while True:
            seed += 1; g = position(seed, 5 + k % 6)
            if g: break
        r = eng.bench(g, 0, 1.0, seed)
        for key in r: res[key].append(r[key])
        rng = random.Random(seed); gg = g.seat_copy(0, 5); n = games = 0; t0 = time.perf_counter()
        while time.perf_counter() - t0 < 1.0:
            d = gg.decision()
            if d is None: games += 1; gg = g.seat_copy(0, 5 + games); continue
            gg.apply(rng.randrange(len(d["actions"]))); n += 1
        dt = time.perf_counter() - t0
        res["py_moves_per_s"].append(n / dt); res["py_games_per_s"].append(games / dt)
    for key, v in res.items():
        print(key, "median", round(statistics.median(v), 1), "min", round(min(v), 1), "max", round(max(v), 1))
    print("seat copy per position:", [round(x) for x in res["seat_copies_per_s"]])
if mode == "threads":
    n = int(sys.argv[2]); secs = 3.0
    games = []
    for i in range(n):
        g = position(200 + i, 6)
        games.append(g)
    counts = [0] * n; go = threading.Barrier(n + 1)
    def work(i):
        rng = random.Random(i); gg = games[i].seat_copy(0, 1 + i); go.wait(); end = time.perf_counter() + secs; c = 0; k = 0
        while time.perf_counter() < end:
            d = gg.decision()
            if d is None: k += 1; gg = games[i].seat_copy(0, 100 * i + k); continue
            gg.apply(rng.randrange(len(d["actions"]))); c += 1
        counts[i] = c
    ts = [threading.Thread(target=work, args=(i,)) for i in range(n)]
    [t.start() for t in ts]; go.wait(); t0 = time.perf_counter(); [t.join() for t in ts]
    print(f"{n} thread(s): {sum(counts)/ (time.perf_counter()-t0):.0f} moves/s total, per thread {[round(c/secs) for c in counts]}")
