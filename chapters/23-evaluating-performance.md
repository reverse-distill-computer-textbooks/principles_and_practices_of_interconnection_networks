# 23. Measuring and modeling a fabric

## 23.1 Choose observable metrics

Record offered and admitted traffic, delivered goodput, latency distribution and any drop behavior. The appropriate unit depends on whether you are sizing links, evaluating service quality, or checking a specific application's completion time.

### 23.1.1 Count delivered work per interval

Count mutually agreed payload units at sinks, not speculative grants. With deliveries of 800 flits over 1,000 cycles across four nodes, aggregate delivery is .8 flits/cycle and the per-node mean is .2.

### 23.1.2 Specify the latency interval

An injection-to-delivery time may exclude a long source-queue wait. Suppose a packet spends 20 cycles queued, 5 crossing and 2 reassembling: network-only time is 5, application-facing time is 27 under those boundaries.

### 23.1.3 Measure with a fault present

Report remaining reachability and delivered throughput after a specific fault class, not only latency over routes that still work. A failed link may leave all endpoints reachable yet shift several flows to one bottleneck.

### 23.1.4 Watch for misleading measurements

Do not compute steady-state latency from only early, completed packets while an external queue grows. Plot backlog, completions, and admissions; distinguish cut bounds from a continuously measured throughput plateau.

## 23.2 Predict before simulating

Start with a bottleneck or queue model to find which variable should matter. Separate hard bounds from predictions that depend on stationary arrivals and service assumptions.

### 23.2.1 Relate backlog, rate and delay

Little's law L=λW applies to a stable population with matched counting boundaries. With 12 packets in scope and three entering per cycle, mean residence is four cycles. Do not mix offered arrivals with accepted arrivals if drops occur.

### 23.2.2 Estimate collisions probabilistically

For four independent contenders that each request with probability .25, the chance of at least one is 1−.75⁴≈.684; the chance of exactly one is 4·.25·.75³≈.422. Neither independence nor memorylessness can be assumed for synchronized programs.

## 23.3 Validate layer by layer

Use empty-network latency, a one-bottleneck fixture, and invariants such as packet conservation before comparing realistic curves. When an analytic estimate diverges, identify both modeling simplifications and possible simulator mistakes.

## 23.4 Historical design: Monarch measurements

The BBN Monarch case is a reminder to measure efficiency and loss separately. A fabric may operate near its carried-load limit while a rising share of offered packets fails to arrive. The distinction matters when applications retry.

## 23.5 Read the comparison conditions

Read throughput claims with their topology, traffic distribution, packet size, buffer model, and error bars. A useful comparison identifies which assumptions differ and reruns a common baseline.

## 23.6 Review: rate and output counts

**Q:** A stable network delivers .6 units/cycle at mean time 20 cycles. What population belongs to those metrics? **A:** About 12 units on average in the same measured boundary. If the run is not stable, first inspect its backlog trend.
