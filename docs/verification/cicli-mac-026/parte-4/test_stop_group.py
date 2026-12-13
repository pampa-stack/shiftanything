"""EPERM from killpg on the proof group. Runs on any OS: system calls are simulated."""
import importlib.util
from pathlib import Path
import signal
from types import SimpleNamespace
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location('cycle', Path(__file__).with_name('native-cycle.py'))
cycle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cycle)

LEADER, WORKER = 4100, 4101


class FakeProcess(SimpleNamespace):
    def poll(self):
        return 0

    def wait(self, timeout=None):
        return 0


def run_group(alive):
    """killpg refuses with EPERM; os.kill(pid, 0) succeeds only for PIDs in alive."""
    def killpg(group, sig):
        raise PermissionError(1, 'Operation not permitted')

    def kill(pid, sig):
        if pid not in alive:
            raise ProcessLookupError(3, 'No such process')

    with patch.object(cycle.os, 'killpg', killpg), patch.object(cycle.os, 'kill', kill), \
            patch.object(cycle, 'proof_group_pids', return_value={LEADER, WORKER}), \
            patch.object(cycle.time, 'sleep'), \
            patch.object(cycle.time, 'monotonic', side_effect=iter(range(0, 1000, 3))):
        cycle.stop_preference_proof_group(FakeProcess(pid=LEADER))


class StopGroupTests(unittest.TestCase):
    def test_eperm_with_no_live_member_is_not_a_stop(self):
        run_group(alive=set())

    def test_eperm_with_a_live_member_is_still_a_stop(self):
        with self.assertRaisesRegex(RuntimeError, 'survived shutdown'):
            run_group(alive={WORKER})

    def test_member_owned_by_another_user_is_not_ours(self):
        def kill(pid, sig):
            raise PermissionError(1, 'Operation not permitted')
        with patch.object(cycle.os, 'kill', kill):
            self.assertFalse(cycle.recorded_pids_alive({WORKER}))


if __name__ == '__main__':
    unittest.main()
