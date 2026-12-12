# 15. Defining and delivering service

Bandwidth, delivery deadlines, and fairness are different properties. A guarantee is a contract conditioned on traffic and scheduling assumptions; a measured average does not establish one.

## 15.1 Make a measurable contract

State the class, bound, traffic envelope, measurement boundary, and overload action. For example, a guarantee for conforming arrivals is distinct from an unconditional tail-latency promise.

## 15.2 Connect burst size with backlog

Sources with the same average rate can produce very different queues. Compare 12 flits arriving together with 12 evenly spaced flits on a one-flit-per-cycle output; the burst alone takes 12 cycles to drain.

### 15.2.1 Bound an arrival envelope

Use A(t+s)−A(t)≤σ+ρs, with consistent units and endpoint conventions. σ is the burst allowance; ρ is sustained rate. Sum envelopes conservatively when independently shaped flows merge without assumptions about phase.

### 15.2.2 Compute delay under a stated service curve

For envelope σ+ρt and fixed rate-latency service R·max(0,t−T), with R≥ρ, the fluid delay bound is T+σ/R. For T=2 cycles, σ=8 flits, R=2 flits/cycle, it is 6 cycles; packetization can add blocking.

## 15.3 Enforce guarantees in the datapath

Admission, shaping and scheduling must agree. A guarantee enforced on the injection port can disappear after two classes enter a shared congested queue.

### 15.3.1 Allocate resources to groups

Aggregate flows into a class when per-flow state would overwhelm the router. The class can meet its envelope while one constituent suffers, so preserve any required internal isolation.

### 15.3.2 Reserve service explicitly

Allocate known buffer or service capacity for conforming traffic, including the worst permitted burst. Borrow unused reservation only if it can be reclaimed within the delay model.

## 15.4 Design useful best-effort behavior

Without a strict rate contract, compare latency and allocation under actual contenders and offered load. Test both asymmetric and symmetric traffic rather than inferring properties from one uniform benchmark.

### 15.4.1 Compare delay experiences

Age-based service favors work that waited, provided age metadata is comparable. A flow crossing more queues can still pay more delay even when grants are locally fair.

### 15.4.2 Compare sustained shares

Two continuously eligible flows with weights 1:3 should approach 25% and 75% of available service under the intended weighted scheduler. State whether slots, flits, bytes or packets count; unequal message sizes change the interpretation.

## 15.5 Isolate resources where interference matters

Independent queues avoid some head-of-line interference, but a shared physical link still needs an arbitration guarantee. Map what is separated and where contention reconverges.

### 15.5.1 Trace a spreading bottleneck

When a slow output fills upstream buffers, unrelated traffic sharing them may stop well before the hotspot. Compare per-destination queues against a single shared FIFO under identical offered load.

### 15.5.2 Build noninterference at the contention point

Separate paths or enforce a service partition at every shared bottleneck relevant to the bound. If two classes share a serializer without a reservation or bounded priority scheme, separately buffered inputs alone do not establish isolation.

## 15.6 ATM service as a historical example

ATM shows how one fabric distinguished rate-sensitive and elastic traffic. The transferable lesson is coupling admission and scheduling with a declared contract, not reusing historical class names for new interfaces.

## 15.7 Avici virtual network isolation

Use the Avici case to ask which resource a virtual network partitions and which remains shared. A counterexample must show interference at an actual shared resource rather than only at the logical naming layer.

## 15.8 Follow the assumptions in related work

Compare network-calculus envelopes with scheduler-specific packet-delay bounds. Record whether arrival constraints and minimum service apply per flow, group, or output.

## 15.9 Check a guarantee

For an envelope 12+0.4t and service rate 2 after a 3-cycle latency, what is the fluid bound? Nine cycles. If sustained arrivals rise above 2, no finite bound follows from this model.

