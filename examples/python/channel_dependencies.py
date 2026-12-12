"""Check whether a finite channel-dependency digraph contains a directed cycle."""
from collections import deque


def has_cycle(n, edges):
    """Vertices are 0..n-1. Each edge u -> v models a held-u, needed-v dependency."""
    if type(n) is not int or n < 0:
        raise ValueError("vertex count must be a nonnegative integer")
    successors = [set() for _ in range(n)]
    incoming = [0] * n
    for u, v in edges:
        if any(type(x) is not int or not 0 <= x < n for x in (u, v)):
            raise ValueError("edge endpoint outside graph")
        if v not in successors[u]:
            successors[u].add(v)
            incoming[v] += 1
    ready = deque(v for v, d in enumerate(incoming) if d == 0)
    removed = 0
    while ready:
        u = ready.popleft()
        removed += 1
        for v in successors[u]:
            incoming[v] -= 1
            if incoming[v] == 0:
                ready.append(v)
    return removed != n


if __name__ == "__main__":
    path = [(0, 1), (1, 2)]
    for label, edges in [("path", path), ("closed path", path + [(2, 0)])]:
        print(f"{label}: cycle={str(has_cycle(3, edges)).lower()}")
