# 4. Trade paths for cheap stages

A butterfly gives all source–destination pairs a path with modest-radix switches. Reachability alone does not imply simultaneous compatibility.

## 4.1 Build stages from digit choices

For N=8 in radix 2, a three-stage binary butterfly chooses one destination digit at each stage. Use annotated stage labels to trace a packet. Each source–destination pair has a unique path in this ideal network, so contention cannot be resolved by choosing a different internal route unless the topology changes.

## 4.2 Recognize equivalent drawings

Different descriptions can use a shuffle between stages or relabel ports at every stage. Prove equivalence by exhibiting a bijection that preserves directed edges, rather than assuming matching shapes on paper imply equivalent connectivity. Use the same mapping when comparing contention patterns.

## 4.3 Calculate the cost of shared internal links

An N-port radix-2 design has approximately (N/2) log₂N small crossbars rather than one N×N crossbar. For N=16, 32 two-by-two devices implement 128 crosspoints versus 256 in the large crossbar. This is a logical count; buffering, wires, and bandwidth under conflicting traffic still belong in the comparison.

## 4.4 Add internal choices when a unique path is not enough

Extra stages and a mirrored stage sequence can let a path change its internal route while preserving its final destination. Use extra path options when throughput or rearrangeability matters more than minimizing hop count. Check what must be moved when a path is reassigned and whether the physical topology supports enough independent alternatives.

## 4.5 Relate the BBN Butterfly case to traffic concentration

A multistage fabric built from small switching elements provides a practical alternative to all-to-all board wiring. The lesson is to test its access pattern: a collective that repeatedly concentrates requests can exercise shared paths very differently from uniformly distributed independent requests.

## 4.6 Read comparisons using the same definitions

Some papers describe the interstage wiring, others the destination labels, and others the package layout. Record whether stages are unidirectional or used in both directions, and whether a cited result says connectivity, blocking probability, or throughput.

## 4.7 Practice: reachable pairs can still interfere

**Question.** Two routes have different source and destination ports. Can they share an internal channel? **Answer.** Yes. The first routing digits may coincide and some source pairs share switch outputs. Disjoint endpoints are necessary but not sufficient in a unique-path fabric.