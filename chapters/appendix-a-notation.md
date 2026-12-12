# Appendix A. Notation and units

Spell out whether a rate counts packets, flits, raw bits or payload bytes, and whether the denominator is per port, node or whole fabric. For a 64-bit link at 800 MHz, one flit per cycle yields 51.2 Gb/s raw, or 6.4 GB/s before overhead. An 80% payload fraction gives 5.12 GB/s. Do not confuse bits and bytes.

**Why / when:** A bisection links a partition of nodes; its bandwidth also needs a direction and number of channels. Use the same scope on both sides of a utilization ratio.

**Check:** If there are four independently operating links with the rate above, what is the one-direction aggregate payload rate? **Answer:** 20.48 GB/s, provided each is independently fed and drained at the stated rate.
