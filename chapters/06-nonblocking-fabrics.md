# 6. Guarantee simultaneous connections

Define what “does not block” means before choosing a fabric. The definition is about legal connections and the permissions allowed when adding one.

## 6.1 Separate admission from interference

A strict connection guarantee means a new admissible input–output pair can be established without tearing down existing paths. A performance isolation goal concerns whether traffic affects other traffic's delay or bandwidth. Even a nonblocking circuit fabric can require queueing outside the crossbar when several packets want the same output.

## 6.2 Use a crossbar as the one-stage baseline

An N×N crossbar can implement every permutation in one configuration. A request set can still demand one output more than once; the allocator must choose one of those contenders. Crosspoint growth is quadratic and long control/data paths can make a large crossbar unattractive compared with staging.

## 6.3 Factor a large switch into stages

A three-stage symmetric Clos C(n,m,r) has r input modules of n ports, m middle r×r switches, and r output modules of n ports; each outer module is linked to each middle switch. It serves rn inputs and rn outputs. The choice of m is a cost-versus-guarantee decision, not just an implementation detail.

### 6.3.1 Count hardware and legal connections

The crosspoint count in this ideal symmetric model is 2rnm+mr². For n=2, r=4, m=3, it is 96 versus 64 in a single 8×8 crossbar. Stage factoring is not always cheaper at small scale; choose parameters for the target radix and control complexity rather than assuming it wins universally.

### 6.3.2 Explain the strict guarantee by excluding middle choices

For an idle inlet and outlet, at most n−1 middle choices are occupied by live calls from its input module. At most n−1 are occupied toward its output module. At m≥2n−1, their union cannot exhaust all middles; choose a middle excluded by neither. This is the symmetric unicast construction, not a multicast claim.

### 6.3.3 Use rearrangeability if the connection table can change

With m≥n, a full admissible permutation can be routed in a symmetric Clos by allowing existing assignments to change. That statement does not promise a local insertion preserving earlier middle indices. If an active connection cannot pause or move, the cheaper rearrangeable guarantee is not the one you need.

### 6.3.4 Assign middles by decomposing module demand

Build a bipartite multigraph from input modules to output modules with one edge for each call. Edge-color it into matchings; each color is a middle switch. Example: two modules on each side with one call for every pair form a four-cycle. Color opposite edges together, so two middles suffice. Each matching avoids reusing a module-to-middle link.

### 6.3.5 Remember that multicast changes resource constraints

One input may replicate into several branches. Copying early can consume multiple internal links; copying late keeps common segments shared but needs fan-out farther downstream. A unicast edge-coloring theorem does not model simultaneous branching. Decide where replication is possible and what fan-out the switch elements support.

### 6.3.6 Recurse when the middle switch no longer fits

Replace a large sub-switch with a smaller staged network if port radix or layout is limiting. Recalculate route control, buffering and latency; a logically unchanged outer contract may require a new admission algorithm or provisioning inside the recursive stage.

## 6.4 Use a mirrored butterfly for a rearrangeable permutation fabric

A binary Beneš on N=2ᵏ ports has 2k−1 stages of 2×2 switches (the middle is shared). Its recursive structure supports all permutations with rearrangement. Use it when configuring a batch is acceptable, not when you need immediate strict path insertion with no changes to existing flows.

## 6.5 Use a sorting network to establish global order

A sorting network schedules fixed compare-exchange layers independent of the data values. Route a permutation by sorting packets on unique destination ranks. With equal destinations, sorting groups contenders; it cannot create more destination ports. Compare comparator depth and payload movement with the complexity of a custom allocator.

## 6.6 Learn from the Velio grooming switch

Grooming switches aggregate and reorganize channels with different granularity from whole packets. Narrower time slots let an implementation carry several smaller connections on a wider physical path, but place scheduling and clock-alignment requirements on the design. Compare that granularity with the guarantees you are trying to make.

## 6.7 Read original nonblocking results with quantifiers attached

In every reference ask whether it promises an admissible routing after global rearrangement, insertion into every prior state, or insertion under a special online algorithm. Write those quantifiers down before carrying a bound into a new fabric.

## 6.8 Practice: choose a middle count

**Question.** A symmetric unicast Clos has n=4 ports per module. What m gives the textbook strict threshold? **Answer.** Seven, since at most three middles are prohibited at each endpoint-side module. Four middles suffice for rearrangeability, not that strict threshold.