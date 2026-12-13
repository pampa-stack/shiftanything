"""Own synthetic receipts; no publisher executable or app source."""
import importlib.util
from pathlib import Path
import unittest

spec = importlib.util.spec_from_file_location('pairs', Path(__file__).with_name('static-pairs.py'))
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)


class StaticPairs(unittest.TestCase):
    def test_published_digest_mismatch_cannot_pass_even_with_good_native_metadata(self):
        result = m.published_receipt({'static_pass': True, 'bytes': 8, 'sha256': 'wrong'}, {'bytes': 8, 'sha256': 'published'})
        self.assertFalse(result['static_pass'])
        self.assertIn('sha256', result['stop'])

    def test_unknown_published_receipt_remains_unknown_and_does_not_invent_a_match(self):
        result = m.published_receipt({'static_pass': True, 'bytes': 8, 'sha256': 'measured'}, {'bytes': None, 'sha256': None})
        self.assertTrue(result['static_pass'])
        self.assertEqual({'bytes': None, 'sha256': None}, result['published_receipt'])

    def test_singbox_records_the_verified_release_version_even_when_bundle_versions_match(self):
        identity = {'CFBundleShortVersionString': '1.0.0', 'CFBundleVersion': '1.0.0'}
        for version in ('1.28.1', '1.29.0'):
            with self.subTest(version=version):
                package = {'version': version, 'tag': 'v' + version, 'bytes': 8, 'sha256': 'published'}
                measured = {'app_id': 'gui-for-singbox', 'bytes': 8, 'sha256': 'published',
                            'checks': {'bundle_checks': [{'identity': identity}]}, 'stop': 'firma Developer ID valida assente'}
                result = m.published_receipt(measured.copy(), package)
                self.assertEqual(version, result['tested_version'])
                self.assertEqual(package['tag'], result['tested_version_source'])
                self.assertEqual(identity, result['checks']['bundle_checks'][0]['identity'])
                self.assertEqual(measured['stop'], result['stop'])
                self.assertNotIn('tested_version', m.published_receipt({**measured, 'sha256': 'other'}, package))
                self.assertNotIn('tested_version', m.published_receipt(measured.copy(), {**package, 'sha256': None}))
                self.assertNotIn('tested_version', m.published_receipt({**measured, 'app_id': 'other'}, package))

    def test_both_versions_are_scheduled_including_previously_rejected_signatures(self):
        rows = [{'id': str(i), 'first_filter_group': 'firma' if i == 63 else 'altro', 'pair': [{'version': '1'}, {'version': '2'}]} for i in range(64)]
        document = {'complete': True, 'cards_scanned': 142, 'candidate_pairs': 64, 'rows': rows}
        tasks = list(m.tasks(document))
        self.assertEqual(128, len(tasks))
        self.assertEqual('firma', tasks[0][0]['first_filter_group'])
        self.assertEqual([0, 1], [t[1] for t in tasks[:2]])
        self.assertEqual([('31', 0), ('31', 1)], [(r['id'], i) for r, i, _ in m.tasks(document, app='31')])


if __name__ == '__main__':
    unittest.main()
