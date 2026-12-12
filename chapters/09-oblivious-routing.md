# 9. Spread load without reading congestion

An oblivious rule can use randomness, path diversity, and topology, but not measurements of current contention. That makes its offered link load analyzable by superposition. Distance matters twice: longer paths consume more channel service, yet may avoid the most heavily used channel.

## 9.1 Two-phase randomization as traffic smoothing

Valiant routing picks a random intermediate, routes from source to intermediate, then routes to the destination. On a regular network with uniform independent choices, the first phase spreads each source’s outgoing traffic and the second phase spreads traffic toward destinations. An overloaded destination remains overloaded; this balances the **fabric**, not the destination’s physical ingress pin. Budget for extra hops and put phase information in the header or VC state.

### 9.1.1 Use an intermediate coordinate in a torus

Sample a node in the torus coordinate space, then route each phase using a legal dimension-order route. On a ring of size 10, source 0 and adjacent destination 1 need one hop directly; intermediate 5 gives 5 + 4 = 9 hops. Choose this class of policy when protection against concentrated demands matters more than preserving nearest-neighbor cost. Give the two phases a resource-dependency proof; simply concatenating two individually valid paths need not preserve deadlock freedom.

### 9.1.2 Randomize through an indirect fabric

An indirect fabric lacks an ordinary compute endpoint at every switching position. Path mixing can use intermediate endpoints or switch stages appropriate to its topology; the key is that the intermediate choice assigns traffic across alternative internal resources. If four independent, equivalent middle lanes are available and traffic is sprayed uniformly, each sees one quarter of a stream in expectation. Some arrivals still collide in a short interval, so this is not a reservation or a cycle-level performance guarantee.

## 9.2 Randomize while keeping hop count minimal

Minimal oblivious routing picks among shortest paths. It avoids needless work for local traffic, but cannot redistribute demand where all shortest paths cross the same cut. If the only length-two routes use the same egress channel, changing the first hop is immaterial to that bottleneck. Check path diversity by link, not by counting route strings.

### 9.2.1 Choose an ascent through a folded Clos

Between endpoints in different leaf groups, the ascent can choose among equivalent middle-stage paths while the descent steers toward the target leaf. Two equally eligible spines give two shortest paths; a blocked target leaf uplink group is still a limiting cut. Choose stable per-flow selection if the receiver assumes order; choose finer-grained spreading only if sequencing is handled elsewhere.

### 9.2.2 Sample ways to traverse the minimal torus region

Once shortest directions are chosen in each coordinate, any order of the required coordinate steps yields a shortest path. A policy can pick an intermediate within that region and use dimension-order legs for simple hardware control. This does not necessarily sample every monotone path with equal probability. Example: with two X steps and one Y step there are three monotone orders, but a fixed phase order and a nonuniform split can favor XXY. Verify the resulting edge probabilities rather than assuming symmetry.

## 9.3 Weight longer choices by distance

For opposite directions of lengths d and k−d in a k-node ring, choose the short path with probability (k−d)/k and the long path with d/k. Their expected directional hop counts are both d(k−d)/k. With k=10 and d=2, an 80/20 split contributes 1.6 expected hops to each direction. Applied by dimension, this favors locality more than full intermediate randomization, but balance for this symmetric demand is not a worst-case guarantee for every matrix.

## 9.4 Add the load contributions

For directed channel c, let e(c,s,d) count its expected traversals by a packet from s to d. Offered load on c is Σ λ(s,d)e(c,s,d). If two flows offer 0.6 and 0.7 flit/cycle and use the channel with expected counts 1/2 and 1, its load is exactly 1.0 flit/cycle. Normalize per-channel capacity; the maximum utilization gives a bottleneck bound. If the admissible traffic matrices have per-terminal input and output limits, maximizing one linear channel load over those constraints reveals a worst case. The same linear superposition is not generally valid for adaptation.

## 9.5 Why the Avici switch is a useful reality check

The Avici TSR case connects topology symmetry and oblivious path diversity to a packaged, scalable switch. An egress can stay a bottleneck despite multiple nominal routes, and changing units of granularity can affect ordering and buffering. When reading a large commercial fabric diagram, trace where the paths first diverge and where they merge; a route that differs only before a saturated common edge cannot relieve that edge.

## 9.6 Read the analyses with their traffic model in view

Valiant’s result addresses load balancing under assumptions on demands, intermediate distribution, and network structure. Minimal and weighted alternatives target other objective mixes. Compare studies at the same injection normalization and distinguish expected path loading from guarantees on latency tails, queue depth, and packet order.

## 9.7 Practice with original checks

**Q. A Valiant-routed workload sends two flits/cycle to a receiver accepting one. Can intermediate randomization fix the overload?** No. The terminal has a service cut of one flit/cycle.

**Q. Can a minimal policy be oblivious without being deterministic?** Yes. Randomly choose one of two equal-hop spines without reading either spine’s occupancy.
