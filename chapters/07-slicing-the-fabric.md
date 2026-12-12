# 7. Split a wide fabric without hiding its bottlenecks

Splitting a data path into narrower pieces can simplify physical implementation. Which pieces are shared, independent, or synchronized determines the new failure and performance modes.

## 7.1 Adapt endpoint rates and network resources

A fabric interface maps endpoints with different widths, rates or burst sizes to its internal channels. Account for demand lost or delayed in that mapping before attributing the result to the core switches.

### 7.1.1 Concentrate several inputs onto fewer resources

A concentrator chooses which inputs to pass when fewer internal resources are available. Four endpoints each occasionally sending one beat can be multiplexed onto two outputs if workloads rarely overlap and buffers absorb the excess. Four sustained one-beat/cycle inputs cannot all get uninterrupted service on two one-beat/cycle outputs.

### 7.1.2 Distribute traffic across resources

A distributor gives incoming traffic access to alternate outputs. To spread bursts, select a mapping that uses all eligible resources rather than deriving the index from a field common to all hot flows. Keep packet-ordering requirements in mind; per-packet spreading can reorder traffic if paths see different delays.

## 7.2 Decide what a slice represents

The important distinction is between ganging multiple slices to carry a single transfer and using them as equivalent choices for independent messages. Synchronization costs dominate the first; assignment and load balance dominate the second.

### 7.2.1 Split the width but preserve a logical beat

Divide a 128-bit beat among four 32-bit planes and align their controls and timing. With lockstep operation a missing slice makes that beat unusable, so preserving checks and alignment belongs in the interface contract. The benefit can be smaller local datapaths; the penalty is control distribution and shared progress.

### 7.2.2 Divide work by network dimension

Partition a router by whole ports, usually by direction or dimension. A southbound flit arriving from the north stays intact in the north–south slice; a westbound arrival that must turn north crosses an added inter-slice link. This avoids synchronizing fragments of one beat. Budget inter-slice capacity and delay explicitly, especially in workloads dominated by turns.

### 7.2.3 Split a bundle into channels that carry independent transfers

Parallel planes can carry distinct traffic instead of bits of one beat. Hashing whole flows across planes tends to preserve each flow's order, but a single hot flow can remain stuck at one plane's capacity while another plane is idle. A distributor and merge policy are as important as the number of planes.

## 7.3 Preserve reachability after cutting across stages

In a multistage fabric the entrance may see all planes, while a later crossing may only connect some plane/port pairs. Trace a full path through the actual sliced graph before claiming permutations remain admissible. Check whether reassembly occurs once at the destination or at every stage, which changes wire and queue complexity.

## 7.4 Read Tiny Tera as an implementation case

A wide high-rate switch schedule can be shared by several synchronized data slices. The architecture separates a hard decision problem (which transfer is admitted) from physically parallel data movement. For review, ask how the control path stays aligned with the hardware planes and what happens when one plane is temporarily not ready.

## 7.5 Compare slicing claims at fixed delivered traffic

When reading a case study, note what the authors assume about operation across planes, skew, queues and ordering. Bandwidth gained from additional hardware is different from speed gained merely by re-partitioning an unchanged total width.

## 7.6 Practice: lockstep or independent planes?

**Question.** Four 32-bit planes run at 1 GHz. Is their raw aggregate capacity different for lockstep beats versus independent beats? **Answer.** Both arrangements have a raw sum of 128 Gb/s per direction if all are active. The effective capacity differs: lockstep may stall all planes for one missing slice, while independent assignment can leave some planes underused.