# Appendix B. Terms that are easy to confuse

- **Packet / flit:** A packet is a message-bearing transfer; a flit is a unit of flow control. A 128-byte packet split into 16-byte flits occupies eight flits before any extra overhead.
- **Route / arbitration / allocation:** A route describes legal next steps. Arbitration selects among competing requests; allocation pairs or assigns resources while enforcing constraints.
- **Deadlock / livelock / starvation:** A resource cycle can prevent all members' progress; livelocked traffic remains active without completing; a starved requester is delayed indefinitely while others may make progress.
- **Bandwidth / goodput:** Nominal link capability is distinct from payload delivered after accounting for idle slots, metadata, or retries.

**Check:** A packet that moves forever but never reaches its destination shows what problem? **Answer:** Livelock, not simply a blocked dependency cycle. Inspect progress toward completion rather than link activity.
