# Start here

A topology describes what connections exist. Routing picks a direction. Flow control decides when a packet is allowed to take that direction. Arbitration decides which requester actually wins this cycle. Keep those decisions separate as you read Dally and Towles’s *Principles and Practices of Interconnection Networks*.

![A two-input switch request matrix. A greedy first choice can leave an output idle; reassignment grants both requests.](diagrams/reassign.svg)

## Reading path

- **Chapters 1–7:** choose a topology for the traffic and packaging budget, not just for its low diameter. Compare wire count and cut capacity.
- **Chapters 8–15:** compare paths, buffers, credits, deadlock conditions and service guarantees. A link’s spare rate does not guarantee progress across a dependency cycle.
- **Chapters 16–22:** move from abstract resources to hardware and interfaces. On a switch, a locally reasonable arbitration decision may produce a globally poor set of grants.
- **Chapters 23–25:** compare models with measurements. Report offered load separately from accepted throughput, and check warm-up and variance.

## Channel dependency lab

Draw an edge from a resource a packet may hold to one it may wait for. In the lab, edges 0→1→2→3 admit a topological order. Adding 3→0 closes the cycle. This **topological order oracle** enumerates all orderings for small graphs, independently of the implementation. Acyclic dependencies rule out circular wait when the abstraction contains every relevant held-and-requested resource. A detected cycle is not proof that all of its waits are jointly reachable in a specific implementation, and absence of a cycle does not establish starvation freedom.

- [Python | channel dependencies](examples/python/channel_dependencies.py)
- [Rust | channel dependencies](examples/rust/channel_dependencies.rs)
- [Independent permutation oracle | Python](tests/test_channel_dependencies.py)

## Switch matching lab

In a single switch slot, grant each input and output at most once. Input 0 asks for outputs 0 and 1; input 1 asks only for output 0. Granting 0→0 greedily is maximal but not maximum: moving input 0 to output 1 frees output 0 for input 1. The lab uses augmenting paths to find a maximum-cardinality matching. That optimization does not account for packet ages, weights, pipelining cost or minimum service guarantees.

- [Python | matching](examples/python/switch_matching.py)
- [Rust | matching](examples/rust/switch_matching.rs)
- [Independent permutation oracle | Python](tests/test_switch_matching.py)

## Round robin RTL

The four-way arbiter offers the first active request at or after the rotating priority pointer. The pointer advances only when a nonempty grant is accepted. It does not consume a turn while the downstream is stalled. For four continuously asserted requests and continuing acceptance, all four receive a turn in four accepted slots. This is a combinational offer, not a held valid/ready contract: requests that change under stall may change the offer. Use a holding register if the interface promises a stable offer until acceptance.

- [SystemVerilog arbiter](examples/systemverilog/rr4.sv)
- [Self-checking testbench](examples/systemverilog/rr4_tb.sv)
