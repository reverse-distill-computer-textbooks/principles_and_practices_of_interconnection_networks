# 25. Interpreting comparative experiments

## 25.1 Compare routing under matched conditions

Hold topology, buffers and workloads constant when comparing routing policies. A policy can trade low-load distance for high-load balance, so show the full curve rather than one preferred point.

### 25.1.1 Inspect the whole latency curve

Compare zero-load latency, the growth region, and behavior close to saturation. An extra hop costs even when idle but may save queueing later; report both effects separately.

### 25.1.2 Look beyond mean throughput

Per-source and per-destination delivered rates reveal starvation hidden by a good aggregate. For [2,2,2,2] and [0,0,4,4], both sums are eight; only the former gives every source equal service.

## 25.2 Control variables in flow-control tests

Keep resource accounting explicit. Changing buffer depth as well as policy does not isolate a policy effect; account for virtual-channel state and memories along with link bandwidth.

### 25.2.1 Separate queues without adding wires

Virtual channels can reduce head-of-line blocking and separate dependencies. Compare at equal aggregate buffer capacity first, then measure area or critical-path cost separately; the physical link still emits at its original rate.

### 25.2.2 Scale the network deliberately

As diameter grows, path length and contention patterns can change even if injection per node is constant. Use normalized offered load and identify which physical capacity scales with node count.

### 25.2.3 Vary temporal arrival patterns

Steady synthetic injection and bursty injection at the same mean need not see equal latency. Keep destination distribution fixed and vary only the temporal process to isolate burst effects.

### 25.2.4 Evaluate priority by class

Report class-level latency tails and service shares. A higher-priority class may improve while lower-priority traffic regresses; confirm whether that is the intended policy and test for starvation.

### 25.2.5 Check for persistent backlog growth

Near the saturation point a finite run can look stable. Compare several horizons, and distinguish bounded fluctuations from sustained backlog growth. Variability by seed can be informative rather than a nuisance.

## 25.3 Compare faults using stated assumptions

Specify which component fails, when, and how traffic is reinjected or redirected. E.g., compare pre- and post-fault capacity on the same workload, report disabled destinations separately, and do not hide them from throughput summaries.
