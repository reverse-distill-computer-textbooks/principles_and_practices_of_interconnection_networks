# 18. Deciding who wins one resource

An arbiter grants at most one of several eligible requests. Define when a grant commits, what happens during backpressure, and how fairness is measured.

## 18.1 Meet the decision deadline

Account for readiness propagation, priority selection and grant fanout in the critical path. Pipelining arbitration may require speculative eligibility or a reservation to keep a later grant valid.

## 18.2 Make fairness conditional and testable

State that a continuously eligible request is served within a bounded number of successful grants only if service continues. Fairness across transactions does not imply equal transferred bytes.

## 18.3 Encode static priority

A priority encoder is simple and useful for short exceptional requests with separately controlled load. With A always valid above B, B can wait forever; use a test with persistent high-priority traffic.

## 18.4 Rotate or update priority

[Simulate a four-input round-robin arbiter](../start.md#round-robin-rtl).

Changing priority after a committed service spreads grants under repeated contention. If the pointer advances every clock through stalls, it need not enforce fairness among actual transfers.

### 18.4.1 Pick independently of past requests

An oblivious rotating schedule can be cheap, but empty slots may be wasted unless a work-conserving fallback takes a ready request. Periodic demand can correlate with a fixed schedule.

### 18.4.2 Choose the next eligible requester cyclically

With active {A,C} and priorities initially A,B,C, a work-conserving round robin issues A,C,A,C. Advance after the accepted winner; skip inactive requests, not active ones.

### 18.4.3 Hold an offered grant during a stall

If a receiver requires valid and payload stability until ready, keep the selected sender until it accepts. Do not count the held grant again each cycle.

### 18.4.4 Weight the allocation

Give higher-share requesters more service while retaining slots or credits for smaller shares. Weights 2:1 can yield two A transfers for each B under persistence, but batching the two A wins changes B's jitter.

## 18.5 Track relative priority with a matrix

Keep pairwise priority state and update the winner below others. This can encode an orderly recency discipline at the cost of roughly quadratic pair state; assert antisymmetry and one grant.

## 18.6 Serve by arrival order

Queue request events to preserve their order under contention, with a defined tie break for same-cycle arrivals. Prevent duplicate enqueues from a level-held request and size overflow handling.

## 18.7 Audit backpressure fairness

A parked grant is observed for five cycles before one acceptance. How many services occurred? One. Scoring fairness based on visible grant cycles would overcount the stalled requester.

