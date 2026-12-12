from itertools import permutations
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples/python"))
from switch_matching import maximum_matching


class MatchingTests(unittest.TestCase):
    def test_all_three_by_three_matrices(self):
        for mask in range(512):
            r = [[bool(mask & (1 << (3*u+v))) for v in range(3)] for u in range(3)]
            got = maximum_matching(r)
            # Extend a partial matching arbitrarily to a permutation, then
            # count only assigned pairs for which a request exists.
            best = max(sum(r[u][v] for u, v in enumerate(order))
                       for order in permutations(range(3)))
            self.assertEqual(len(got), best, mask)
            self.assertEqual(len({u for u, v in got}), best)
            self.assertEqual(len({v for u, v in got}), best)
            self.assertTrue(all(r[u][v] for u, v in got))

    def test_empty_rectangular_and_augmenting_path(self):
        self.assertEqual(maximum_matching([]), [])
        self.assertEqual(maximum_matching([[], []]), [])
        self.assertEqual(maximum_matching([[True], [True]]), [(0, 0)])
        self.assertEqual(maximum_matching([[True, True], [True, False]]), [(0,1), (1,0)])
        with self.assertRaises(ValueError):
            maximum_matching([[True], []])
        with self.assertRaises(ValueError):
            maximum_matching([[1]])
