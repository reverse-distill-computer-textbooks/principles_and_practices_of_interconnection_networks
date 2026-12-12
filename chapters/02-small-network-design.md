# 2. Design a small fabric end to end

Use a four-endpoint, bidirectional ring as a worked design sketch: 64-bit links, one beat per cycle per direction, and four-flit packets. Work out unloaded latency before analyzing contention. This toy is independent of the chapter's example.

## 2.1 Turn a requirement into a specification

Write endpoint count, legal traffic, maximum packet length, target clock, peak and sustainable bandwidth, buffer budget, and what counts as transfer completion. At 500 MHz, a 64-bit directional link has 4 GB/s raw bandwidth. A four-flit packet with one header flit drops that to 3 GB/s payload even before contention. Check whether bursts must be accepted without stalling.

## 2.2 Select the wiring arrangement

A four-node ring uses four neighbor pairs; a complete graph uses six. The ring needs only two neighbor directions per endpoint, but its opposite pairs need two hops. Use the ring for a low-degree, physically ordered layout when locality helps; use a richer graph when distant traffic regularly saturates the ring's shared channels.

## 2.3 Make path selection specific

Use the shortest ring direction, with a documented tie-break for opposite pairs. That tie rule affects load: if both opposite transfers choose clockwise, a particular segment can see two streams where balanced clockwise/counterclockwise ties would have split them. Distinguish load balance from deadlock freedom; shortest paths are not a proof that cyclic resource waits are impossible.

## 2.4 Choose the unit of downstream allocation

Packet-level buffering must accommodate a complete packet at an intermediate stop; flit-level buffering can start forwarding earlier but can hold several resources at once. With four-flit packets and four free downstream slots, one whole packet can be accepted; with three free slots, store-and-forward admission must wait. For a ring, use independently justified deadlock avoidance in any multi-hop buffering scheme.

## 2.5 Invent the pipeline before counting cycles

Draw injection, path selection, arbitration, link traversal and ejection. A one-cycle grant-to-link delay is not zero even if arbitration is pipelined to issue grants every cycle. Hold the route selection and packet identity alongside the flits. If switching can interleave packets on one physical link, the receiver needs enough identity to distinguish them.

## 2.6 Check latency, bandwidth and storage together

Assume two hops, each with one header advance cycle and a pipelined one-flit/cycle datapath. Ignoring ejection delay and counting the first accepted transfer as cycle 1, the last flit arrives after 2 + (4−1) = 5 cycles. If the intermediate router waits for the whole packet before forwarding, the two serial four-cycle transfers instead take 8 cycles. Both can use the same wires; timing depends on forwarding and staging.

## 2.7 Practice: verify a better link before claiming a faster fabric

**Question.** Doubling link width reduces a four-beat packet to two beats. Can it double the remote packet rate? **Answer.** Only if the bottleneck is serialization and downstream storage, grants, and ejection can keep up. With one packet grant every four cycles, the widened link cannot create additional packet grants.

**Question.** What trace can expose a tie-break imbalance? **Answer.** Inject equal-rate traffic for each opposite pair, record per-direction link load, then vary only the tie rule. This isolates routing from a changing workload.