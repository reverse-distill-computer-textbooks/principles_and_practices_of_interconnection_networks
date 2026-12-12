# 22. Sharing one bus

## 22.1 A common transfer medium

A shared bus amortizes wires and exposes broadcast naturally. One successful 16-byte beat per four cycles at 500 MHz is 2 GB/s of payload, shared by all talkers. Choose this organization for small fanout when simple communication beats aggregate scalability.

## 22.2 Choose a bus owner

Arbiter policy governs how fast each requester becomes owner. A round-robin policy for four continuously requesting devices gives at most three intervening grants, assuming one bounded transaction per grant; long bursts increase elapsed cycles even with the same grant count.

## 22.3 Recover idle cycles

Separate address, arbitration, and data phases when timing and dependencies allow. The aim is to keep the shared resource productive; overlapping stages does not raise the bandwidth of a stage already saturated.

### 22.3.1 Overlap bus stages

Pipelining two stages of two cycles each gives one completion every two cycles after the fill, not one every four, assuming no conflicts. First-request latency remains four cycles.

### 22.3.2 Detach replies from requests

A split transaction releases the bus after issuing a request, then arbitrates for the reply when it is ready. Track IDs and bound registrations; otherwise a slow memory can fill all tags even while the bus has idle slots.

### 22.3.3 Amortize setup over successive beats

Two setup cycles followed by six one-cycle beats make the data phase 75% of elapsed bus time. Larger bursts help streaming but lengthen another requester's wait unless preemption or a burst limit exists.

## 22.4 When independent links help

Segmentation and switching allow nonconflicting transfers in parallel. Two disjoint links serving one transfer each per cycle can outpace a single bus, but traffic to one memory port still contends there.

## 22.5 Historical design: PCI

Use conventional shared PCI to reason about arbitration, address/data phasing, and bursts. Do not confuse that bus with PCI Express's packet links. A target-inserted wait state lowers delivered bandwidth even if nominal bus frequency and width remain unchanged.

## 22.6 Read bus timing against waveforms

Use a timing diagram to separate turnaround, setup, valid beats and target stalls. Good comparisons use the same payload size and contention conditions.

## 22.7 Review: effects of splitting

**Q:** Would a split transaction reduce the intrinsic latency of DRAM? **A:** No. It allows unrelated work during that delay, improving utilization without necessarily accelerating the slow request.
