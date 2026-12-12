# 8. How packets choose paths

Separate the **legal path** from the **ability to transmit now**. The route computation may say “east”; flow control and arbitration say whether this packet can actually use east this cycle. A route that is short on paper can concentrate so much traffic that the end-to-end latency is worse.

## 8.1 Why shortest hops can overload a ring

Take a six-node bidirectional ring. Each node streams equally to the node two clockwise hops away. Shortest-path routing makes each clockwise link carry two streams and leaves counterclockwise links empty. Routing one third of each stream on the four-hop alternative instead leaves expected loads 4/3 streams on each directed link. With one flit/cycle per direction, the corresponding ideal injection bounds are 1/2 and 3/4 flit/cycle per source respectively, before arbitration or other constraints. **Why / when:** Measure the busiest link, not just average hop count, when evaluating a concentrated traffic pattern.

## 8.2 Classify what the route can observe

Deterministic routing chooses a fixed path per source–destination pair. Randomized oblivious routing can choose among paths, but its distribution ignores current load. Adaptive routing observes state such as credits or available queues. Minimality is separate: one can write either a minimal adaptive algorithm or a nonminimal oblivious one. Choose deterministic paths for simplicity and ordering, oblivious spreading when local signals are poor, and adaptation only when useful state is observable.

## 8.3 Specify the set of legal moves

A complete-path relation can map source/destination pairs to sets of paths, while an incremental relation returns allowed output channels from a current node and destination. Incoming channel, previous phase, or VC class may also be required. Example: a policy that forbids moving west after moving north cannot always be implemented from current coordinates alone; at a node reached by two different histories, the permitted next hops differ. Keep **selection** among these choices separate from **admissibility**.

## 8.4 Reasons to fix one path

A deterministic rule gives predictable resource dependencies and usually avoids overtaking within a flow if all packets share the same service order. It also gives the designer a simple worst-case question: which demands share this fixed output? Use it to create a baseline before spending area on diversity. Determinism by itself neither guarantees fairness nor prevents deadlock.

### 8.4.1 Let butterfly stages decode destination digits

In a conventional binary butterfly, each successive stage chooses a branch based on a destination bit in the topology’s encoding order. For a three-stage network whose stages consume most-significant bit first, destination 6 is 110₂, so the choices are 1, 1, 0. This reduces path computation to a small selector. It does not make the switch nonblocking: streams can still require the same interior link.

### 8.4.2 Complete each coordinate before the next

An X-then-Y mesh route from (1,1) to (4,3) first takes three +X hops and then two +Y hops. On a torus the choice within a dimension also considers wraps; distance halfway around an even-sized ring needs a tie rule. Fixed dimension order prevents a Y-to-X dependency, but a torus can still have a dependency cycle wholly within one dimension. In hardware, separating the dimensions can simplify the router datapath.

## 8.5 The Cray T3D as a dimension-by-dimension design

The T3D organizes routers around a three-dimensional torus and implements coordinate routing in dimension slices. The order is both a path rule and an interface contract between slices: traffic handed to a later slice never needs to return to an earlier slice. The case also shows why end-node arrangements matter: I/O nodes do not necessarily have every kind of attachment an interior torus node has. Validate routes to boundary and special nodes, not only routes between ordinary compute nodes.

## 8.6 What to consult after the basic rules

Use classic butterfly work to understand address decoding, and routing-relation work to understand why legal paths can depend on incoming resources. Compare policies on both path length and maximum induced load. A topology diagram is evidence of connectivity, not a guarantee that a routing rule actually uses the edges evenly.

## 8.7 Practice with original checks

**Q. Does a unique shortest path imply congestion cannot be avoided?** No. The six-node example has a unique shortest direction but a longer path can use idle capacity.

**Q. Which assertion checks an X-then-Y rule on a mesh?** Once a packet takes its first Y hop, all subsequent directional hops must be Y. This checks phase order; it does not in itself prove forward progress.
