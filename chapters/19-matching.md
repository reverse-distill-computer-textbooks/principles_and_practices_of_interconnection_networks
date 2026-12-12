# 19. Allocating many resources in parallel

Crossbar allocation is a bipartite matching problem when each input and output can be used at most once. A scheduler must balance how many requests it grants, which requests it favors, and how fast it can run.

## 19.1 Choose an explicit representation

Rows can denote requesters, columns destinations, and an asserted cell a feasible assignment. The output matching must use only asserted cells and never use an input or output twice.

## 19.2 Compute an exact matching

[Run the exact matching lab](../start.md#switch-matching-lab).

Find alternating augmenting paths that swap matched and unmatched edges. If I0 requests O0 and O1 while I1 requests only O0, greedily giving I0→O0 yields one; reroute I0→O1 and grant I1→O0 to reach two. Maximum cardinality is not maximum weight.

## 19.3 Break matching into local arbitration steps

A round of request, grant and accept lets each side own a small arbiter. It can leave an augmenting path and miss the optimum; evaluate rounds, grant waste and hardware timing together.

### 19.3.1 Iterate parallel grant and accept

Each round works on remaining unmatched inputs and outputs. Random choices can break synchronization; a finite iteration budget means no exact optimality claim.

### 19.3.2 Use iSLIP pointer feedback

Rotate output and input priority using successful accepted grants, with first-iteration pointer updates in the usual algorithm. Updating a rejected output grant as if it succeeded changes behavior under persistent contenders.

### 19.3.3 Favor outputs with few alternatives

An output with one requester has little flexibility. Prioritizing constrained edges can avoid some greedy misses, but local degree alone does not solve every matching instance.

## 19.4 Sweep a wave through request cells

A cell accepts if its row and column are still available when reached. Starting position and wrap policy affect fairness; propagation depth across the array affects timing.

## 19.5 Compare incremental and batched grants

Incremental designs extend or update prior assignments; batched designs consider a fresh snapshot. The incremental approach must invalidate stale eligibility, while batching trades latency and logic for a wider view.

## 19.6 Allocate in a fabric with internal contention

Disjoint endpoints do not ensure disjoint middle-stage links. Either reserve a complete compatible path or define rollback/feedback if a later segment cannot be allocated.

## 19.7 Measure under varied traffic

Compare accepted matches, fairness and latency over uniform, hotspot and correlated bursts. A cardinality result on one snapshot is a bound on that snapshot, not guaranteed long-run throughput.

## 19.8 Tiny Tera allocation case

The Tiny Tera connects matching quality to hardware cycle budgets. Focus on whether more iterations improve traffic performance enough to justify either extra logic or a slower slot rate.

## 19.9 Compare algorithms on equal terms

Use an exact matching oracle on small matrices and an iterative schedule where clock or wiring dominates; record which objective each solves.

## 19.10 Distinguish maximal from maximum

Using only I0→O0 in the §19.2 example is maximal: no edge can be added without removing it. It is not maximum, because a two-edge replacement exists.

