"""Replay an optional third search. Same three input paths as peer_choices.py.

Offline scoring only. No engine calls, fitting or training on these data.
"""
from collections import Counter
from math import exp
from pathlib import Path
import json
import sys

from peer_choices import ENGINES, JUDGES, interval, read


def allocate(ranks, count):
    """Expected allocation in descending priority, with random ties."""
    rates = {}
    for priority, n in sorted(Counter(ranks).items(), reverse=True):
        rates[priority] = max(0, min(1, count / n))
        count -= n
    return [rates[x] for x in ranks]


def replay(sample, label, short, price, third_cost):
    # Units are thousands of main-search nodes. Continuation from short to 500.
    n = len(sample)
    cost = 500 - short
    conflicts = sum(z != "agree" for _, z, *_ in sample)
    unresolved = sum(z == "third" for _, z, *_ in sample)
    expense = short + price + (conflicts*third_cost + unresolved*cost)/n
    quota = unresolved + conflicts*third_cost/cost
    print(label, "n", n, "expense", round(expense, 2), "one-scout deep fraction", round(quota/n, 4))
    for z in ("agree", "main", "scout", "third"):
        subset = [x for x in sample if x[1] == z]
        print(z, len(subset), "scout minus main", interval([(k,p) for k,_,p,_,_ in subset]),
              "deep minus main", interval([(k,d) for k,_,_,d,_ in subset]))
    rule = [(k, p if z == "scout" else d if z == "third" else 0)
            for k,z,p,d,_ in sample]
    print("rule minus short", interval(rule))
    print("rule minus deep", interval([(k,v-d) for (k,v),(_,_,_,d,_) in zip(rule,sample)]))
    for control in (("flag", "stability") if short == 100 else ("flag",)):
        ranks = [(z != "agree", control == "stability" and changed) for _,z,_,_,changed in sample]
        weights = allocate(ranks, quota)
        assert abs(sum(weights)-quota) < 1e-6
        diff = [(k,v-w*d) for (k,v),(_,_,_,d,_),w in zip(rule,sample,weights)]
        print("rule minus", control, interval(diff),
              *(interval([(k,x) for k,x in diff if k.startswith(tag+"|")]) for tag in ("g","t")))
        # The same comparator can take the scout's answer when it cannot go deep.
        follow = [(k,v-w*d-(1-w)*p) for (k,v),(_,_,p,d,_),w in zip(rule,sample,weights)]
        print("rule minus", control, "following scout", interval(follow))
    # Shuffle the third vote across disputes, preserving all action frequencies.
    take = sum(z == "scout" for _,z,*_ in sample)/conflicts
    extend = unresolved/conflicts
    shuffled = [(k, v-take*p-extend*d if z != "agree" else 0)
                for (k,v),(_,z,p,d,_) in zip(rule,sample)]
    print("rule minus shuffled", interval(shuffled))
    # Allocate by number of dissenting opinions, without using their move.
    for frac in (.10,.25,.40):
        q = frac*n
        a = allocate([z != "agree" for _,z,*_ in sample], q)
        b = allocate([{"agree":0,"main":1,"third":2,"scout":3}[z] for _,z,*_ in sample],
                     q-conflicts*third_cost/cost)
        print("time only", frac, interval([(r[0],r[3]*(y-x)) for r,x,y in zip(sample,a,b)]))


def main(pick, after, scales):
    scale = json.loads(Path(scales).read_text())
    values = [{k: 1/(1+exp(max(-40,min(40,int(s)/scale[j]))))
               for k,s in read(after,"after",j,1000000,1).items()} for j in JUDGES]
    moves = [read(pick,"pick",e,n,2) for n in (25000,500000) for e in ENGINES]
    rd = read(pick,"pick","rd11",100000,2)
    early = read(pick,"pick","rd11",12500,2)
    keys = sorted(set.intersection(*(set(d) for d in moves+[rd,early])))
    keys = [k for k in keys if all(k+"|"+d[k] in s for s in values for d in moves+[rd])]
    for a,b in ((0,1),(2,3)):
        for base, scout, tie, price, third_cost in (
            (4,a,b,50,50), (4,a,b,25,25), (a,b,4,25,6.25), (b,a,4,25,6.25),
            (a,b,(b+1)%4,25,25), (b,a,(b+1)%4,25,25)):
            sample = []
            for k in keys:
                m = rd[k] if base == 4 else moves[base][k]
                o = moves[scout][k]
                t = early[k] if tie == 4 else moves[tie][k]
                z = "agree" if m == o else "main" if t == m else "scout" if t == o else "third"
                def value(move):
                    return sum(s[k+"|"+move] for s in values)/len(values)
                sample.append((k,z,value(o)-value(m),value(moves[base+5][k])-value(m),
                               base == 4 and moves[4][k] != m))
            replay(sample, (ENGINES[base],ENGINES[scout],ENGINES[tie],price,third_cost),
                   100 if base == 4 else 25, price, third_cost)


if __name__ == "__main__":
    main(*sys.argv[1:])
