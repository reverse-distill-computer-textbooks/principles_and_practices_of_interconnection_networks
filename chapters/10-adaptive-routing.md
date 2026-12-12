# 10. Adapt routes to resource pressure

A credit or occupancy counter is evidence about a particular resource at a particular instant. It is not a measurement of the entire path. Adaptation pays only when the signal is informative enough to improve a choice whose legality has already been established.

## 10.1 Signals, decisions, and delayed backpressure

A greedy adaptive route selects one next hop from an allowed set; a typical score favors downstream availability. A distant blockage becomes visible through local backpressure only after intervening buffers absorb work. Example: two intervening empty queues each absorb four flits; an upstream choice can stay optimistic while eight flits accumulate. Small buffers expose congestion sooner but give fewer places to absorb temporary bursts. Test the response to a sudden load change, not just sustained load.

## 10.2 Restrict candidates to productive hops

In a mesh, a minimal candidate reduces Manhattan distance by one. From (1,2) to (3,4), east and north both qualify; west does not. When both productive outputs can accept a flit, a local occupancy tie-breaker can distribute demand without increasing the path’s hop count. This monotonic distance eliminates routing livelock for moving packets; it does not guarantee they can acquire a resource or avoid starvation.

## 10.3 Give the router a way around nonproductive regions

A fully adaptive rule can permit nonminimal legal hops, exploiting links a minimal rule would never try. A packet facing a blocked productive output may take a side route, paying additional channel work. Without constraints it can circulate indefinitely; an escape subnetwork, bounded detour policy with eventual escape, or equivalent correctness argument is needed. Use this freedom only when its resilience or load benefit justifies extra state, dependencies, and testing.

## 10.4 Divide global and local balancing

In a torus, a weighted oblivious decision can first select the directional region, and an adaptive rule can then choose productive turns *within that region*. This separates across-region load balance from local queue avoidance. A chosen longer direction may fix a six-hop journey rather than four; once chosen, each legal hop can still decrease a region-specific remaining distance by one. Never equate that progress invariant with an arbitration guarantee.

## 10.5 Search paths before committing data

Search can backtrack from a blocked branch or spread path probes and follow a successful one. This consumes time and resources that are normally more valuable than incremental on-chip routing’s small per-hop cost. It is often better offline: a route compiler can enumerate or search detours, score them against an admissible traffic model, and load just the resulting tables. Offline search must still enforce dependency and reachability constraints.

## 10.6 The CM-5 selects among upward alternatives

The CM-5 data fabric uses a folded Clos structure and independent links to nearby switches; upward diversity allows adaptation when one eligible output is blocked, while downward movement steers toward the chosen destination region. Concentration at the low levels means the sum of available terminal bandwidth is not a guarantee of equal bisection bandwidth. Ask how adaptive ascent handles alternate exits, and where a common destination-facing link finally removes diversity.

## 10.7 Reading notes for comparisons

Treat congestion scoring, allowed-turn sets, and starvation policy as separate knobs. Research comparing adaptive policies must state whether the benchmark allows nonminimal paths, what feedback is visible, whether faults are included, and how VCs are assigned. Otherwise a result for one queue depth or injection rule is easy to mistake for a routing theorem.

## 10.8 Practice with original checks

**Q. Can best-available-channel selection cause oscillation across bursts?** Yes. Multiple routers can respond to the same delayed pressure signal and move load together; smoothing or stable ties may help at the cost of slower response.

**Q. How can a packet be stuck when every permitted hop reduces distance?** Monotonicity constrains moves that occur; it says nothing about waiting for a full buffer or a perpetually lost grant.
