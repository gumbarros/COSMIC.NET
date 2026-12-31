import os
import unittest
from desktop_benchmark import describe, percentile, usage
from wayland_observer import read_string, wire_string

class StatisticsTests(unittest.TestCase):
    def test_interpolated_percentile(self):
        self.assertEqual(percentile([40, 10, 30, 20], .5), 25)
        self.assertAlmostEqual(percentile([40, 10, 30, 20], .95), 38.5)
        self.assertEqual(percentile([7], .95), 7)

    def test_dispersion_and_all_samples_retained(self):
        result = describe([1, 2, 3, 100])
        self.assertEqual(result['n'], 4)
        self.assertEqual(result['median'], 2.5)
        self.assertEqual(result['maximum'], 100)
        self.assertGreater(result['stdev'], 40)

    def test_wayland_string_encoding(self):
        for value in ('', 'TODO — Cosmic.Net', 'TODO — Avalonia'):
            data = wire_string(value)
            self.assertEqual(len(data) % 4, 0)
            self.assertEqual(read_string(data), value)
        with self.assertRaises(ValueError):
            read_string(b'\x08\x00\x00\x00oops')

    def test_linux_process_metrics(self):
        sample = usage(os.getpid())
        self.assertGreater(sample['rss_kib'], 0)
        self.assertGreater(sample['pss_kib'], 0)
        self.assertGreaterEqual(sample['cpu_seconds'], 0)

if __name__ == '__main__':
    unittest.main()
