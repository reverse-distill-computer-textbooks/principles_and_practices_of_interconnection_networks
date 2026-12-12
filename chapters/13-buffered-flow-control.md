# 13. Buffer, signal space, and schedule flits

Buffering decouples the time a flit occupies the input link from the time it obtains the desired output. It does not eliminate the output bottleneck. The design question is how to advertise downstream space and reuse a slot without ever promising it to two flits.

## 13.1 Allocate enough storage for a whole packet

Store-and-forward receives the whole packet before forwarding; virtual cut-through may forward the head promptly but reserves enough space downstream to buffer the entire packet if blocked. For three stages and a five-flit packet on one-flit/cycle links, serializing the whole packet at every stage costs roughly 15 cycles ignoring fixed delays, versus 5+2=7 cycles with cut-through if the head can advance a stage each cycle and there are no stalls. Full-packet buffering is useful for decoupling links and making the next receiver’s capacity explicit, but requires a known or bounded packet size. Cut-through reduces no-load latency without eliminating the packet-sized storage commitment.

## 13.2 Allocate storage a transfer unit at a time

A flit-buffered router does not need a free packet-sized downstream region before starting. It forwards each eligible flit only when the next stage can store it. This creates tight backpressure, yet a long packet may occupy resources across several routers while its head waits. Forecast not only the number of slots but also how long blocked packets may retain them.

### 13.2.1 Let a wormhole packet occupy a chain of small buffers

The head establishes the route; body flits follow the established state; the tail releases the designated packet resources. When the head is blocked at a busy output, its body can fill the occupied chain back toward the source. Two-flit buffers can carry a nine-flit packet without ever storing all nine at one hop, but the packet may block unrelated traffic behind it. Use the scheme to reduce buffer requirements when downstream dependence and blocking are understood.

### 13.2.2 Give independent packets separate virtual queues

A physical link carries at most its normal service rate, but separately buffered VCs let a ready packet win it while another VC waits for downstream space. For example, a blocked northbound packet on VC0 need not stop an eastbound packet waiting in VC1. Conversely, four VCs with fixed capacity shares may strand space while one needs it; shared pools improve utilization but must preserve admission rules and reserved escape capacity. VCs enable but do not prove fairness or deadlock freedom.

## 13.3 Feed downstream state back to the sender

A sender cannot infer free receiver storage from its own queue. Credit, threshold, and acknowledgment feedback are different contracts about in-flight traffic. Verify the implementation after reset, while delayed control messages are in flight, and on a coincident send and return. The model needs a definition of exactly when a downstream slot becomes reusable.

### 13.3.1 Track a finite number of downstream slots with credits

Consume one credit per authorized send and add one on a returned credit; a return represents a specific released slot, not merely arrival. For a simple link with one flit/cycle and effective round trip of five cycles from send through reusable credit, five initial credit tokens are needed for sustained operation if the receiver drains immediately and timing permits a return to be used that cycle. Three tokens bound long-run rate by 3/5 in that model. For one VC under reliable signaling, check free credits + data in flight + occupied slots + returning credits = configured slots.

### 13.3.2 Send pause and resume signals at different thresholds

On/off control can use fewer control events than individual credits. If as many as three more flits can arrive after pause is asserted, an eight-slot receiver should assert pause no later than occupancy five under that timing convention. Resume at a lower threshold to avoid toggling on every departure. Budget detection, feedback, transmission, and any already committed work before sizing the slack.

### 13.3.3 Confirm reception and retry on rejection

An acknowledgment can confirm admission; a negative acknowledgment can tell a sender to retry when a receiver cannot accept. This can avoid tracking exact occupancy in advance, but the sender needs retained data, retry state, and a rule for handling delayed feedback. Example: a six-flit replay buffer supports at most six unresolved flits if each must be retained, even with an otherwise idle wire. Avoid equating a retry with end-to-end correction or oblivious loss recovery; this is a local flow-control contract.

## 13.4 Separate early control from arriving data

A reservation control flit precedes its associated data and carries a relative arrival time. The router tries to find a future transfer opportunity and downstream storage before the payload arrives. This overlaps control latency with transmission without assuming every reservation succeeds immediately. Under contention, payload may still need to wait. Use the method when predictable timing exists and the added control path costs less than bubbles and buffer uncertainty.

### 13.4.1 Route control first and associate the following data

A control head selects an output and records packet state; body control flits inherit the association and carry additional data offsets. The datapath can later move a payload by consulting the reservation rather than repeating route computation. Example: control arriving at cycle 20 with offset 5 announces payload at cycle 25; if forwarded control reaches the next hop at 23 and the payload will arrive there at 29, the downstream offset is 6. Keep these offsets tied to a clear clock/event convention.

### 13.4.2 Reserve both a channel slot and downstream space

A future slot is usable only if the output is free *and* downstream storage can be committed consistently with reservations already made. For an arrival eligible to depart at or after cycle 32, an idle wire at 32 is useless if the receiver has no reservable slot; a receiver slot at 33 is useless if the wire is booked. Use cycle 34 if both constraints hold, then debit predicted availability through the time at which space is known to return. Never make plans based on an unpromised downstream departure.

### 13.4.3 Schedule the input buffer around arrival and departure

The input reservation table ties a time of arrival, local storage, chosen output, and booked departure together. Once departure is booked, a timed return can tell the prior router when the slot can be reused instead of waiting for the slot release to be observed at the source. Example: a flit is stored at 40 and leaves at 43; a following flit cannot claim the same slot at 42. Whether it can claim it at 43 depends on the implementation’s same-cycle read/write contract.

## 13.5 Compare schemes on the whole loop

A fair comparison uses the same channel width, packet arrival process, downstream drain policy, and credit timing. Then report link utilization, occupied storage, tail latency, and metadata/control cost separately. Link-level storage guarantees are inputs to global deadlock analysis, not a replacement for it.

## 13.6 Practice with original checks

**Q. What happens when the only downstream credit is returning but not yet processed?** The sender cannot spend it until its protocol permits, even if physical storage is already free; the token is still in the response path.

**Q. Does VC isolation give two simultaneous transmissions on a one-flit/cycle link?** No. It permits the scheduler to choose ready work without increasing link capacity.

**Q. Why is a reservation for a wire alone not enough?** It prevents two transfers on the same wire in that slot but says nothing about room for the arriving flit.
