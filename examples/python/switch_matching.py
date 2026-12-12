"""Compute a maximum-cardinality assignment for one abstract switch cycle."""
from collections import deque


def maximum_matching(requests):
    """Return sorted (input, output) pairs from a rectangular Boolean request matrix."""
    m = len(requests[0]) if requests else 0
    if any(len(row) != m for row in requests):
        raise ValueError("request matrix must be rectangular")
    if any(type(value) is not bool for row in requests for value in row):
        raise ValueError("requests must be Boolean")

    grant = [None] * len(requests)  # output assigned to each input
    owner = [None] * m              # input assigned to each output
    for root in range(len(requests)):
        parent = [None] * m         # input from which BFS reached each output
        todo = deque([root])
        while todo:
            u = todo.popleft()
            for v, request in enumerate(requests[u]):
                if not request or parent[v] is not None:
                    continue
                parent[v] = u
                if owner[v] is not None:
                    todo.append(owner[v])
                    continue
                # Reverse the discovered alternating path from a free output.
                while v is not None:
                    u = parent[v]
                    old = grant[u]
                    owner[v] = u
                    grant[u] = v
                    v = old
                todo.clear()
                break
    return [(u, v) for u, v in enumerate(grant) if v is not None]


if __name__ == "__main__":
    requests = [[True, True], [True, False]]
    print("matching: " + ", ".join(f"{u}->{v}" for u, v in maximum_matching(requests)))
