# 5. Lay out short links and reason about wraparound

A mesh has regular local links, while a torus additionally joins the two edges of each dimension. The wrap edges are logically short but can be physically long unless the layout is folded.

## 5.1 Construct the k-ary n-cube

Index a node by n coordinates in 0,…,k−1. A mesh changes one coordinate by ±1 if the neighbor exists; a torus works modulo k. For k>2, the torus offers two directions per dimension. In a bidirectional 1D torus with k=8, the distance from 0 to 7 is one step; in the mesh it is seven.

## 5.2 Match performance to dimensions, radix and traffic

More dimensions shorten paths at the cost of additional ports, which can raise arbitration and crossbar cost. A flatter topology with thicker links may outperform a high-radix option under a fixed area or package budget.

### 5.2.1 Derive the traffic bound from a directional cut

Split an even k×k torus into two equal column bands. Each row contributes two links in a given cut direction, so the outgoing cut capacity is 2kW for link capacity W. The same split in a mesh has kW outgoing capacity. This bound is meaningful for a workload that sends across the split, not a nearest-neighbor stream wholly inside one half.

### 5.2.2 Compute coordinate distance before adding waiting

For an 8×8 bidirectional torus, each coordinate contributes min(Δ,8−Δ). The distance from (0,0) to (7,3) is 1+3=4, versus 7+3=10 in the corresponding mesh. To estimate cycle count, use actual link/stage latencies; a long wrap link may have additional pipeline depth.

### 5.2.3 Count minimal alternatives and check constraints

Without ties in sign, an offset of (3,2) has binomial(5,2)=10 minimal orderings if every permutation of coordinate steps is allowed. Dimension-order routing uses just one of them. If one dimension has an exact half-turn on an even ring, either sign gives a shortest path; not every such choice is legal under a deadlock-safe implementation.

## 5.3 Map the graph to a realistic layout

On a naïve linear floorplan of a ring, closing the loop creates a longest wire. Folding geometrically alternates logical neighbors so wrap length need not dominate. Include wiring layers, placement, retiming, link width and the cost of larger routers before preferring the torus over a simpler mesh.

## 5.4 Shorten common long trips with express links

An express link bypasses several intermediate routers. It can remove arbitration and pipeline stages for the bypassed part of the trip; it cannot remove wire delay, and can make endpoints of the express channels bottlenecks. Useful designs amortize the added ports over traffic that frequently traverses that distance.

## 5.5 Use the MIT J-Machine as a locality and granularity case

A machine built around fine-grained messages makes initiation and completion overhead important relative to message payload. The lesson for modern embedded fabrics is to measure the actual small-message path through the interface and router, not just bulk link utilization.

## 5.6 Compare cube references under common packaging assumptions

Check whether radix, dimensions and channel widths are varied independently or with pins or wire area held fixed. A conclusion about free hypothetical links need not hold under a fixed wire budget.

## 5.7 Practice: long wire, short route

**Question.** A wrap link takes four cycles while each ordinary link takes one. Are the shortest-hop and shortest-time routes between the ends of a six-node line always different? **Answer.** For 0→5 with no extra router delay, the wrap takes four and the long route takes five, so both prefer the wrap. Raise the wrap cost above five and the rankings diverge.