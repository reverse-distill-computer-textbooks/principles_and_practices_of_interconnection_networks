# 20. Connecting endpoints to a fabric

## 20.1 Endpoint contracts

An interface must bridge the processor's ordering and progress rules to a fabric that can stall. Decide explicitly who owns each pending request, where a completion appears, and what bounds the outstanding work.

### 20.1.1 A minimal register mailbox

One data register and one control/status register suffice when software can serialize requests. If each word takes two control transactions plus one data transaction, a 100 MHz interface cannot exceed about 33 million words/s even before stalls; useful for bring-up, not bulk streaming.

### 20.1.2 Addressed interface registers

Map setup, status, and doorbells into distinct addresses so independent control operations do not share a single command format. Order payload/configuration stores before the start write, using the platform's I/O ordering rules, rather than relying on source order.

### 20.1.3 Queues described in memory

A descriptor names the buffer, length and operation; ownership transfers when the producer publishes it. At eight requests outstanding and a 200-cycle round trip, completions cannot exceed 0.04 requests/cycle if credits are recycled only on completion. Buffer lifetime must extend to the completion.

### 20.1.4 Delivering inbound messages

Polling saves wakeup overhead at high event rates; interrupts save idle work; interrupt moderation trades latency for fewer notifications. A receive queue with eight available entries can accept only eight arrivals during a service pause unless another buffer or backpressure intervenes.

## 20.2 Interfaces for shared addresses

A remote memory operation must preserve the architecture's memory contract through packet translation; packets carrying address, operation and transaction ID are not by themselves a coherent shared memory system.

### 20.2.1 Processor-side memory requests

Track outstanding misses separately, and use IDs to place out-of-order replies into the right entries. Three misses could return in order 2, 0, 1 without violating semantics if the core observes the architecture's ordering requirements.

### 20.2.2 Coherence across endpoints

A directory can recall a line from its dirty owner and establish a single writer before permitting a new write. Do not conflate coherence for an address with the ordering model across different addresses. Reserve response resources if request progress depends on replies.

### 20.2.3 Memory-side queues

A memory interface translates requests into controller operations and maps replies back to requester IDs. Prefer reordering for locality only when it respects dependencies and does not starve old transactions. A long row-hit stream can otherwise keep delaying a conflicting old miss.

## 20.3 Between a line and a switch fabric

Line-side data and internal cells can run at different rates and sizes. Segmentation and reassembly make fixed internal scheduling practical, but an egress bottleneck still requires buffering or admission control; an eight-unit/cycle fabric cannot sustain ten at one egress.

## 20.4 Lessons from the MIT M-Machine

Treat user-level messaging as a processor/interface co-design problem: dispatch a message with little software overhead while controlling destination admission. Compare a short hardware-assisted path with a general memory-backed queue, and account for handler and queue capacity as well as wire time.

## 20.5 Further reading checkpoints

Compare interface descriptions by data movement, ordering, notification and isolation. A claimed zero-copy path still has reads and writes somewhere; identify which copy was eliminated.

## 20.6 Review: latency versus throughput

**Q:** A descriptor saves CPU work but leaves throughput unchanged. Why? **A:** If egress bandwidth was already the bottleneck, the reduced submission overhead cannot raise its service rate. Check CPU time and sustained delivered bandwidth separately.
