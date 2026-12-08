"""Own TCC log fixture; no macOS API or app operation."""
import importlib.util
from pathlib import Path
import unittest
import sys
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'mac-ssh-keychain-280'))

spec = importlib.util.spec_from_file_location('native_cycle_tcc', Path(__file__).with_name('native-cycle.py'))
m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m)


class NativeTccTests(unittest.TestCase):
    def test_subject_only_permission_prompt_stops_even_when_another_attributed_request_is_clear(self):
        log = """AUTHREQ_ATTRIBUTION: msgID=1.1, responsible={TCCDProcess: identifier=org.own.application, },
AUTHREQ_CTX: msgID=1.1, service=kTCCServiceDeveloperTool,
AUTHREQ_SUBJECT: msgID=1.1, subject=org.own.application,
AUTHREQ_RESULT: msgID=1.1, authValue=0,
AUTHREQ_CTX: msgID=2.1, service=kTCCServiceScreenCapture,
AUTHREQ_SUBJECT: msgID=2.1, subject=org.own.application,
AUTHREQ_RESULT: msgID=2.1, authValue=1,
PROMPT: msgID=2.1, displayed=yes,
"""
        with self.assertRaises(RuntimeError):
            m.check_tcc_evidence(log, 'org.own.application', Path('/own/private/Applications'), ['42'], 'own-open')


if __name__ == '__main__': unittest.main()
