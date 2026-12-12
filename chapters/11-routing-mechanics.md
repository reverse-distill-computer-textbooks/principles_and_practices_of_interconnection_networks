# 11. Turn a path rule into router logic

A route proof is not an implementation. Budget lookup latency, route metadata, reconfiguration consistency, reset initialization, and the difference between returning one port and returning a set of valid ports.

## 11.1 Store paths or local actions in tables

Tables allow route behavior to change without redesigning the datapath. Two implementations with the same path set can differ sharply in header cost and where the memory lives. A table lookup can produce a port, mask, next resource class, or action. Before choosing RAM or associative lookup, quantify entries, valid bits, update rules, and conflicts between old and new route generations.

### 11.1.1 Encode the route at the source

The endpoint looks up a full route, attaches it, and each switch consumes its local instruction. A path of eight hops with eight possible ports needs at least 24 raw port bits, excluding termination and lengths. The router need not know how paths were chosen. This is attractive in small fabrics with relatively stable topology; longer paths and larger destination tables increase overhead, and a stale injected header cannot be fixed simply by rewriting another node’s table.

### 11.1.2 Look up the next hop at each node

Every hop indexes local information by destination, sometimes also by ingress, class, or phase. A crude 512-destination table using a five-bit port mask costs 2,560 bits per router before flags or replication. Grouping destinations by region compresses entries that share a next action. Independent updates can transiently disagree, so coordinated update, versioning, or a drain interval belongs in the design.

## 11.2 Compute legal ports from a compact formula

Regular topologies often admit simple coordinate compare and wrap arithmetic instead of general route memory. A 2D mesh can compute sign of the X difference and, only when zero, compute sign of the Y difference. Keep this cheap port computation independent of arbitration priorities. Algorithmic logic is usually attractive for standard meshes; tolerating irregular disabled ports may require remap, bypass, or supplementary tables.

## 11.3 The IBM Vulcan/Switch fabric as source-routing hardware

The IBM SP case illustrates route instructions chosen before injection and consumed by source-routing switches in a multistage fabric. This separates topology-aware path selection at the endpoints from a regular switch core. On a 32-frame fabric, ask how many alternate route choices remain after a failed link, how the source learns the permissible set, and whether a formerly issued path must drain before replacement. The historical dimensions are not required for the lesson: where the path is encoded determines who must know the topology.

## 11.4 What counts as a table-compression win

Compare explicit RAM, shared masks, aggregated regions, interval rules, and associative lookup without comparing a single metric in isolation. For example, reducing entry count at the cost of a longer priority-encoder path may lose a cycle in route compute. Use each cited architecture as a workload for the chosen encoding, rather than assuming compact addressing is universal.

## 11.5 Practice with original checks

**Q. Two routers have the same deterministic path behavior. Which one must append route data to each packet?** Only the implementation that expects the packet to carry its own hop instructions. The behavior does not fix the representation.

**Q. A node-table update yields correct next hops after convergence. Is verification finished?** No. Check what partially installed updates allow, including temporary loops, inaccessible endpoints, and illegal resource-class transitions.
