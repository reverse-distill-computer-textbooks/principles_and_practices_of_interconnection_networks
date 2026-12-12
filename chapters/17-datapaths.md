# 17. Building storage and switching datapaths

Independent control decisions only help if the datapath has enough ports and routes for the granted traffic.

## 17.1 Organize input storage

Decode which logical queue receives each flit, how it is stored, and how eligible heads are presented. The number of buffers is not the number of simultaneous accesses.

### 17.1.1 Choose a partitioning policy

Dedicated partitions guarantee per-VC capacity, while a shared pool increases occupancy flexibility. Preserve minimum reservations when progress depends on a class retaining an available slot.

### 17.1.2 Store the queues efficiently

Circular buffers use simple pointers for fixed partitions. Linked slots can implement variable queue depths in a pool, but require correct free-list and next-pointer updates under simultaneous insertion and removal.

### 17.1.3 Allocate slots and ports together

Two VCs can have unused logical space and still contend for one bank's write port. Model bank mapping and exercises that provoke aliases; count failed grants separately from full slots.

## 17.2 Select a switching fabric

Compare bandwidth and reachable simultaneous connections at the offered access pattern, not just number of gates.

### 17.2.1 Start from a shared bus

A single bus supports one transfer per slot even if requests target different outputs. It can be a good small design if cheap arbitration and wiring outweigh parallelism.

### 17.2.2 Use a crossbar when conflicts are endpoint-bound

An N×M crossbar allows independent pairs when inputs and outputs are distinct, with roughly NM crosspoints. A 4×4 allows four independent one-to-one pairs, subject to ports and scheduler performance.

### 17.2.3 Factor the switching stages

A multistage fabric can save wiring area and load, but two disjoint endpoint requests may compete internally. Test path feasibility under a representative workload before replacing a full crossbar.

## 17.3 Organize output-side storage

Buffers near the egress decouple arbitration and link timing and may absorb temporary bursts. Pure output queueing under N simultaneous arrivals may require N writes per output slot unless restricted, replicated, or speeded up.

## 17.4 IBM Colony as a datapath case

Use the Colony study to distinguish nominal fabric capacity from the number of input buffers, internal datapaths and output services actually available in one cycle.

## 17.5 Read physical implementation evidence

Compare register bits, mux fanout, wire span and queue port count. A smaller abstract switch fabric may not translate into a faster floorplan.

## 17.6 Size a test fabric

Four inputs all request the same output. How many independent datapath transfers can a basic one-flit/slot crossbar make? One. Adding internal wires does not increase the sole output's service rate.

