"""Accounting and report checks only. No Windows performance estimates."""
from pathlib import Path
from types import SimpleNamespace
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import benchmark


class Process:
    def __init__(self, name, working_set, children=()):
        self.image = name
        self.working_set = working_set
        self.descendants = children

    def name(self):
        return self.image

    def exe(self):
        return "Application/test-version/" + self.image

    def memory_info(self):
        return SimpleNamespace(rss=self.working_set * 2**20, private=self.working_set * 2**19)

    def children(self, recursive):
        assert recursive
        return self.descendants


class Accounting(unittest.TestCase):
    def test_scope(self):
        host = Process("Vale.exe", 1, [Process("msedgewebview2.exe", 2),
                                     Process("other.exe", 100), Process("MSEDGEWEBVIEW2.EXE", 3)])
        data, workers, version = benchmark.snapshot(host)
        self.assertEqual((data["host_ws_mib"], data["engine_ws_mib"], data["total_ws_mib"]), (1, 5, 6))
        self.assertEqual(data["private_commit_mib"], 3)
        self.assertEqual((len(workers), version), (2, "test-version"))

    def test_missing_engine_fails(self):
        with self.assertRaises(RuntimeError):
            benchmark.snapshot(Process("Vale.exe", 1))

    def test_report_keeps_workloads_separate(self):
        data, _, _ = benchmark.snapshot(Process("Vale.exe", 1, [Process("msedgewebview2.exe", 2)]))
        rows = [dict(data, workload="New tab", profile="Fresh", toolbar_ms=n, page_ms=None, runtime="test")
                for n in (9, 2, 1)]
        rows.append(dict(rows[0], workload="Local page", profile="Reused", page_ms=21))
        summary = benchmark.report(rows, dict(os="test", cpu_count=1, sha256="fixture"))
        self.assertIn("New tab | Fresh | 3 | 2.00 | — |", summary)
        self.assertIn("Local page | Reused | 1 | 9.00 | 21.00 |", summary)


if __name__ == "__main__":
    unittest.main()
