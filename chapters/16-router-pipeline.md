# 16. Organizing the router pipeline

The router must make forwarding, buffer and crossbar choices consistently enough to sustain flit transfer. Draw identity and ownership alongside the payload.

## 16.1 Identify the shared state

Trace a head flit from input storage through route selection, virtual channel assignment and crossbar transfer. Body flits generally reuse stored routing and ownership.

### 16.1.1 Separate payload and control blocks

Input queues retain data, route logic produces candidate outputs, allocators choose resources, and the crossbar moves winners. A returned credit changes capacity state, not route state.

### 16.1.2 Schedule stages with their true dependencies

Routing, VC allocation, switch allocation, traversal and link traversal can be staged or overlapped. Count cycles from a stated arrival boundary and distinguish pipeline latency from one-flit-per-cycle throughput.

## 16.2 Hold state correctly under stalls

When an output cannot accept data, retain the flit and its metadata. On a ready/valid interface, retire exactly on ready AND valid; changes in an integer wait counter are not transfers.

## 16.3 Close the credit loop

Initialize sender credits to actual receive capacity, decrement on sends and replenish only when receive storage is freed. A five-cycle turnaround needs roughly five outstanding slots for one flit/cycle in steady state under the model; check cycle conventions.

## 16.4 Reassign only safely released channels

A VC cannot be reassigned based merely on a new header appearing. Identify when the old tail and associated ownership are retired and avoid accepting stale frees for new ownership.

## 16.5 Overlap work with a fallback

A speculative grant can overlap VC and switch allocation, but a losing prerequisite invalidates the transfer; it must not decrement credits. Lookahead computes route information earlier at the cost of coordination or sideband state.

## 16.6 Encode the events unambiguously

Separate flit type, VC identity, and valid/error status or define an unambiguous compact encoding. Count credit bits from the number of possible return events per cycle, not only the number of VCs.

## 16.7 Alpha 21364 case study

Read this integrated processor-router example by separating the cache/coherence endpoint from network forwarding stages. Compare unloaded hop count and sustained link efficiency without treating them as equivalent.

## 16.8 Read pipeline comparisons carefully

Normalize clock, physical link width, topology, and offered traffic before comparing latency in cycles or delivered bandwidth.

## 16.9 Find the accounting bug

A header wins the switch but loses VC allocation. Can the credit count fall? No; there was no committed send. Assert a credit decrement corresponds to an actual accepted flit.

