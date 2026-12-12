# 24. Building a useful fabric simulator

## 24.1 Match fidelity to the question

A fluid model helps with cuts and sustained rates; a cycle model shows arbitration bubbles, feedback delay, and exact credit timing. Escalate detail when a conclusion depends on state the coarser model omits.

## 24.2 Define where traffic comes from

A workload combines destinations, arrival times, lengths and causality. The same mean arrival rate can produce very different tails when packets synchronize or depend on previous replies.

### 24.2.1 Replay representative applications

A trace captures measured correlations but a fixed replay can hide application slowdown due to backpressure. Where completion triggers the next request, retain that causal dependence or document the open-loop limitation.

### 24.2.2 Construct controlled traffic

Use uniform traffic for a baseline and a hotspot or permutation to isolate a structural weakness. At equal aggregate load, compare a two-source alternating trace with two sources injecting together every other cycle; the latter needs short-term buffering.

## 24.3 Define how numbers are sampled

Specify warm-up, sample interval, whether injection stops before draining, and how latency samples are censored. Separate observations from the chosen aggregation statistic.

### 24.3.1 Discard the initialization transient

An empty network initially has no contention history. Track backlog and throughput by time windows before starting a stationary measurement; at overload, waiting longer may reveal nonstationarity instead of solving it.

### 24.3.2 Sample the steady regime

Use enough measurement time for rare congestion and do not adopt a stopping rule based only on the desired result. Distinguish sampling a fixed interval from injecting a tagged cohort and draining to observe its completions.

### 24.3.3 Quantify sampling uncertainty

Estimate uncertainty from independent replications or sufficiently large batches, not by treating correlated packet latencies as independent. E.g., if the sample standard deviation of 16 independent run means is 8 cycles, their standard error is 2 cycles.

## 24.4 Make time conventions explicit

Write down when a new flit, a grant, a departure and its returned credit become visible. Mixing current and next state can create phantom buffering or a bypass that hardware does not have.

### 24.4.1 Advance cycles or events

A cycle loop is clear for synchronous state updates; an event queue skips idle cycles. When events coincide, stage updates or document a priority rule and test agreement on small boundary cases.

### 24.4.2 Model admission separately

If a generated packet cannot enter the network, record whether it waits, is discarded, or suppresses future generation. Omitting the source queue can make measured delay look better precisely when offered load exceeds capacity.

### 24.4.3 Make randomness reproducible

Record seeds and the generator; consider one stream per source to avoid incidental rescheduling changing every other source. Independent replication matters for uncertainty; fixed seeds matter for debugging.

### 24.4.4 Debug with conserved quantities

For each measurement window check admitted = delivered + dropped + change in occupancy for consistent units and scope. Shrink failing traces before inspecting detailed router state.

## 24.5 Compare simulator assumptions

Use published methodology to establish vocabulary, then check model differences such as timing order, buffering scope and arbitration. Passing another implementation's headline throughput is weaker than agreeing on a hand-checkable trace.

## 24.6 Review: near and beyond saturation

**Q:** Delivered throughput is flat but backlog grows by 100 packets per window. Is the measured mean delay steady? **A:** Not for the full growing population. Plot admitted traffic and report overload explicitly instead.
