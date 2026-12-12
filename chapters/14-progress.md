# 14. Keeping packets moving

A network can stop even with working links and clocks. Diagnose resource deadlock, starvation under an unfair grant rule, and livelock separately: the first is a circular inability to advance, the second is denial to an eligible agent, and the third can involve constant movement.

## 14.1 Diagnose permanent blocking

Begin with an actual system state. An occupied queue alone proves nothing: ask what must happen before it drains and whether those events can happen independently.

### 14.1.1 Name the agents and resources

A packet may own a virtual channel until its tail departs, while a circuit holds physical links. In store-and-forward, a complete packet buffer is the unit. Count what stays held during blocking, not what a flit merely traverses.

### 14.1.2 Draw waiting and ownership separately

Draw a blocked packet pointing to a required resource and an owned resource pointing to its owner. With A owning X and waiting for Y, and B owning Y and waiting for X, the directed cycle is A→Y→B→X→A. Check alternatives before concluding that the cycle is unavoidable.

### 14.1.3 Derive dependencies between reusable resources

[Run the channel-dependency lab](../start.md#channel-dependency-lab).

Add X→Y if a legal transaction can hold X while waiting for Y. An acyclic complete graph excludes circular wait under the model; a cycle in a conservative graph is a lead to investigate, not necessarily a reachable deadlocked state.

### 14.1.4 Compare abstract cycles with reachable occupancy

If the model shows A→B→C→A but the design always guarantees a free resource at some point on the cycle, the same cycle need not be realizable. Verify that invariant for all allowed injection and release transitions.

### 14.1.5 Include protocol-level waits

A memory endpoint that consumes an incoming request only when it can send the reply connects request ingress to reply egress. Separate traffic classes only help when they also separate or safely order the actual blocking resources, including endpoint queues.

## 14.2 Break every blocking cycle by construction

A rank invariant is useful because an alleged cycle would have to strictly increase rank and return to its starting value. Endpoint progress and correct resource release remain distinct obligations.

### 14.2.1 Order resource classes

Assign phases to virtual channels and allow progression only into later classes (or acyclic dependencies within each class). Extra queues cost storage and allocator state; choose them when preserving routing freedom is valuable.

### 14.2.2 Restrict the physical turns

In a mesh, route to the correct X coordinate before beginning Y moves. For example, (0,0)→(2,1) consumes two X hops before any Y hop. The proof relies on no wraparound within a dimension as well as the absence of Y→X turns.

### 14.2.3 Mix turn restrictions with class ordering

Rather than adding a class for every potential cycle, restrict cheap-to-avoid turns and use class transitions where essential connectivity would otherwise disappear. Enumerate the resulting resource graph, not just the topology.

## 14.3 Preserve useful adaptive choices

Alternative legal outputs can reduce congestion, but the collection of all possible turns can look cyclic even if a guaranteed escape is available. Eligibility and continued access to the escape matter as much as its existence.

### 14.3.1 Include dependencies induced by route changes

Build the dependency relation for each subfunction and account for paths which can leave and reconnect to those resources. Checking only one nominal path per source and destination omits waits that can arise under adaptation.

### 14.3.2 Analyze a connected escape routing subfunction

A Duato-style construction retains an escape subfunction that can reach destinations and meets its dependency conditions; adaptive choices do not get to prevent its progress. A physically connected spare network is insufficient if blocked packets cannot acquire its channels or if shared resources add unmodeled waits.

## 14.4 Recover only with explicit semantics

Recovery can trade normal-path area for machinery on rare paths, but needs trustworthy detection or a safe trigger, a mechanism to free resources, and defined effects on partially completed transactions.

### 14.4.1 Retreat and retry

Abort or roll back a carefully selected transaction to release resources, then retry after contention clears. Use only when duplicate effects are prevented or operations can be undone. A timeout alone may mistake severe congestion for deadlock.

### 14.4.2 Continue through a recovery path

Redirect a blocked agent into guaranteed-progress resources instead of discarding work. Reserve enough space for this case, and show the recovery path itself cannot join the dependency cycle.

## 14.5 Bound useless motion

If deflections can move packets farther away, a distance argument alone fails. Give an age-prioritized packet eventual access to a path or bound the number of nonproductive moves; give the exact assumptions on arbitration.

## 14.6 Cray T3E progress case

Read the T3E as a case where topology, adaptivity, and virtual channel policy must be evaluated together. Reproduce the dependency relation in a small cyclic topology before extrapolating the result to a changed network.

## 14.7 Reading strategy

Compare a routing proof based on a globally acyclic dependency graph with one based on escape resources. List the extra assumptions before deciding they offer the same guarantees.

## 14.8 Practice the distinction

Three packets each hold one distinct buffer and require the next buffer in a three-node loop. Are they deadlocked? Yes if all waits are mandatory and no release is possible. With a separately eligible free path, the graph warrants checking arbitration and reachability rather than claiming a deadlock.

