# 12. Account for interconnect resources

Routing proposes allowed moves. Flow control decides where transfer state is held and when bandwidth or storage may be used. A simulation that asserts delivery while bypassing these allocations can drastically overestimate a router’s sustainable performance.

## 12.1 Choose what is allocated and at what granularity

Physical bandwidth, buffer slots, and per-flow or per-packet control state are separate scarce resources. A message may be broken into packets; a flit is a flow-control unit, while a phit is a physical transfer unit. A 96-bit flit on a 24-bit data link takes four phits if no other overhead applies. Reserving a VC for a packet does not reserve the wire for all four phits of every flit simultaneously. State lifetimes and physical timings before deriving an occupancy bound.

## 12.2 When waiting in the switch is impossible

A bufferless stage cannot simply accept a flit and hold it until the preferred output frees. Alternatives at design time include scheduling permissions before admission, using an allowed deflection output, or forcing recovery by a higher layer if the design drops. If two flits want the same output and cannot wait, perfect destination matching is impossible that cycle; a correct design makes the alternative explicit. Deflection designs need eventual progress under stated arbitration and capacity assumptions, not only collision freedom.

## 12.3 Reserve the path for an interval

Circuit switching sets up a sequence of resources and sends after reservation succeeds; teardown returns them. A four-cycle setup followed by a 20-cycle burst spends 20/24 cycles carrying payload if setup cannot overlap other operation, versus 2/6 for a two-cycle burst. This can make long predictable transfers attractive, but reservation can hold idle bandwidth with bursty arrivals and can block competing paths. Feasibility depends on which slots or channels are held during setup, not just the chosen route.

## 12.4 Compare controls under equivalent assumptions

A circuit’s reserved capacity and a packet system’s average statistical sharing do not describe the same service contract. Compare setup latency, burst duration, occupancy, and fairness at the same offered load. Bufferless and buffered approaches also move requirements elsewhere, such as endpoint buffering or stronger age priority.

## 12.5 Practice with original checks

**Q. If a packet uses one VC, does it own the physical output for its entire lifetime?** Not necessarily. Multiple VCs can arbitrate each opportunity on the same physical connection.

**Q. How does cutting phit width affect one-hop serialization?** Holding flit size and clock fixed, reducing width from 24 to 12 bits doubles the transfers per 96-bit flit from four to eight.
