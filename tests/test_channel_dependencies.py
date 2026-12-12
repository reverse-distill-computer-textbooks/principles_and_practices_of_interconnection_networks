from itertools import permutations
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples/python"))
from channel_dependencies import has_cycle


class DependencyTests(unittest.TestCase):
    def test_all_four_node_simple_digraphs(self):
        options = [(u, v) for u in range(4) for v in range(4) if u != v]
        ranks = list(permutations(range(4)))
        for mask in range(1 << len(options)):
            edges = [e for i, e in enumerate(options) if mask & (1 << i)]
            possible_order = any(all(r[u] < r[v] for u, v in edges) for r in ranks)
            self.assertEqual(has_cycle(4, edges), not possible_order, mask)

    def test_empty_duplicate_self_and_invalid_edges(self):
        self.assertFalse(has_cycle(0, []))
        self.assertFalse(has_cycle(2, [(0, 1), (0, 1)]))
        self.assertTrue(has_cycle(1, [(0, 0)]))
        with self.assertRaises(ValueError):
            has_cycle(2, [(2, 0)])
        with self.assertRaises(ValueError):
            has_cycle(-1, [])
