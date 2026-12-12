# Appendix C. Using a network simulator as a controlled experiment

Pick a topology, routing function, buffers, virtual channels, arbitration and offered workload before running. The source's appendix provides a companion simulator orientation; this guide does not repackage the original simulator or claim equivalence to newer implementations.

**Why / when:** Start with a one-packet trace for latency accounting, a two-input single-output fixture for arbitration, and a full-buffer fixture for credit timing. Once those agree with a hand calculation, change only one control variable to investigate a behavior.

**Check:** During a 100-cycle measurement, 40 flits are admitted and 33 leave; four are present initially, and there are no losses. **Answer:** Final occupancy is 11. If a simulator says 7, check whether it mixed system and link scope or ignored the initial inventory.
