# 21. Keeping faults local

## 21.1 Choose the fault model first

Distinguish independent flips, bursts, transient stalls, permanent faults and latent corruption. A single parity bit detects any odd count of flips, not every two-bit error; do not use a single-bit fault campaign as proof of coverage for bursts.

## 21.2 Detect, contain, then restore service

A detection flag is not recovery. Specify where data stops, how the fault is reported, and whether consumers see replay, a bounded stall, or a definitive error. E.g., validate a transfer before changing architectural state if silent partial delivery is unacceptable.

## 21.3 Protection on one link

Local checks provide a short recovery loop and isolate attribution, but they cannot discover corruption introduced outside their protected span. State both the protected bits and which component recomputes the check.

### 21.3.1 Measure link health

Use counters and windows to distinguish occasional errors from persistently degraded service. Ten errors in a million transfers differs from ten errors in one hundred; report the denominator and consider bursts separately rather than only reporting the mean.

### 21.3.2 Retry over a short span

Retain replayable data until acknowledged, and distinguish retransmits from new transfers before side effects occur. A link forwarding two flits per cycle with an eight-cycle credit/acknowledgment round trip needs room for roughly sixteen outstanding flits to avoid filling the window under ideal conditions.

### 21.3.3 Degrade or remove bad capacity

Where the protocol supports lane remapping, dropping a 16-bit lane from a four-lane link leaves 48 of 64 data bits per cycle before overhead. Endpoint behavior, delivery ordering and transition handling still need checking; a capacity estimate alone does not make reconfiguration safe.

## 21.4 Protect router state as well as data

A valid payload check says nothing about a corrupted output selection or control pointer. Differentiate checks for data RAM from invariants for credit accounting, control and tag integrity. Verify propagation when a router detects a fault it cannot repair.

## 21.5 Network-wide recovery policy

Path changes can restore reachability after a failure, but must preserve route legality, ordering requirements, and deadlock avoidance. A reachable fallback path is not sufficient if its dependencies no longer satisfy the proof.

## 21.6 Validate delivery at the destination

End-to-end integrity catches errors outside local replay domains. The receiver can reject an apparently valid hop-by-hop packet if the end-to-end transfer ID or integrity fails. Short retries and end-to-end verification address different fault scopes.

## 21.7 Compare reliability techniques

Read code, link-level and system-level methods together. Document whether a method detects, corrects, isolates, or only estimates error probability; several mechanisms share one of those jobs without offering identical guarantees.

## 21.8 Review: a persistent fault

**Q:** Why not retransmit forever if checks are working? **A:** A permanent fault cannot be repaired by repeating the same transfer. Bound recovery, then report failure or use a certified fallback.
