# 3. Read a topology as a graph and a floorplan

A throughput estimate is a statement about topology *and* who sends to whom. Draw both before counting links.

## 3.1 Establish notation

Model the fabric as a graph with endpoints and routers, and give every link a direction, width, rate and physical placement. Distinguish attachment links from switching resources when comparing designs.

### 3.1.1 Distinguish nodes and directional channels

A router can participate in transmitting and receiving simultaneously only if its link and datapath support it. Treat a full-duplex pair as two directional channels; do not count the reverse capacity as available to a sender saturating the forward channel.

### 3.1.2 Compare networks with and without endpoints at internal routers

In a direct mesh, packets may pass through routers attached to other endpoints. In a multistage fabric, internal switches need not be endpoints. Compare pin counts, pipeline depth and where contention can arise; counting only the endpoint vertices hides internal hardware in the second design.

### 3.1.3 Bound capacity with a cut

A balanced separation of vertices is a bisection, while arbitrary partitions are cuts. Sum only outgoing capacities for traffic in one direction. In a 4×4 mesh split into two pairs of columns, four eastbound links of 8 units give at most 32 units eastbound across that bisection. Local workloads need not approach that limit.

### 3.1.4 Count paths and hops correctly

Shortest paths minimize hops for an unweighted graph, but some links can have different delays. A direct two-cycle hop can beat a two-hop route that needs two cycles on each of its links. Use a latency-weighted graph if position or pipelining makes hop cost unequal.

### 3.1.5 Use symmetry where traffic preserves it

Translations on a torus can map any router to any other, simplifying average distance and latency calculations. Crossings, heterogeneous links or a memory hot spot can break symmetry in practice. Do not average a hotspot away by rotating it along with the entire topology.

## 3.2 Specify offered traffic as a workload, not an adjective

A traffic matrix T[s,d] assigns rate to each source–destination pair. Uniform, nearest-neighbor and permutation patterns with the same total injection can produce very different link loads. Test both a common trace and a structured adversarial permutation drawn from legitimate traffic to expose imbalances.

## 3.3 Turn graph demand into performance measures

For known paths, overlay the demand matrix on channel use. Topology provides candidate paths; it does not dictate their utilization until a routing policy is specified.

### 3.3.1 Use the heaviest channel to bound throughput

If each unit of global workload generates 0.5 and 0.2 units on links with capacities 4 and 3, scale cannot exceed min(4/0.5, 3/0.2)=8. This assumes the chosen routes and no other restrictions. Arbitration or head-of-line blocking can make the attainable scale lower.

### 3.3.2 Separate pipeline and queuing latency

An empty path pays fixed traversal and packet serialization according to the flow control model. Queueing delay grows as resource demand approaches service capacity. At 90% offered load, latency is workload dependent; utilization alone does not tell you whether the injection stream is smooth or strongly bursty.

### 3.3.3 Count useful alternative paths

Two routes that use different first links but reconverge on a bottleneck do not give twice the bandwidth. Evaluate disjointness at the resource that matters: channel, port, switch, or chiplet link. Alternate routes can improve resilience or load balance, but adaptive use still needs a safe ordering of held resources.

## 3.4 Include packaging in the comparison

A wide crossing between dies can cost more pins, wires, retiming and energy than several hops within a die. Estimate both network cost and the physical locality of edges. If partition boundaries cut 64 signals twice, reducing logical router count may not have reduced expensive interface demand.

## 3.5 Read the SGI Origin 2000 as a locality case study

The historical machine connects processor/memory nodes via routers. Communication is possible across the machine, but nonuniform memory distance and capacity remain visible to software. Consider the difference between local and remote accesses and between the typically cheap path and the worst populated configuration.

## 3.6 Read topology references with a cost checklist

When comparing an abstract graph with a real interconnect, note whether the source counts bidirectional links individually, attachment ports, pin budget, wire length or switch radix. Those accounting choices can reverse an apparent ranking.

## 3.7 Practice: a hotspot defeats a healthy bisection

**Question.** Eight nodes each send one unit to the same host that drains at four units per cycle. Can a high-bisection fabric avoid a queue? **Answer.** No: the destination cut is only four. The bisection metric hides cuts specifically around that endpoint.