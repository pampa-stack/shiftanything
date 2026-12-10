"""Own synthetic release/page fixtures; no third-party application source or binary."""
import copy
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import coppie_mac as cm


def release(tag, name=None, **changes):
    name = name or f'Own-{tag}-macos-arm64.dmg'
    return {'tag_name': tag, 'draft': False, 'prerelease': False, 'published_at': '2026-12-01T00:00:00Z',
            'html_url': f'https://github.com/own/app/releases/tag/{tag}', 'body': 'untrusted text ignored',
            'assets': [{'name': name, 'size': 123, 'digest': 'sha256:' + 'a' * 64,
                        'browser_download_url': f'https://github.com/own/app/releases/download/{tag}/{name}'}], **changes}


class Packages(unittest.TestCase):
    def test_api_flags_and_version_text_both_refuse_unstable_releases(self):
        rows = [release('v1.2.3'), release('v1.3.0', prerelease=True), release('v1.4.0', draft=True),
                release('v1.5.0-rc.1'), release('nightly-2026.12.08'), release('v2.0.0-beta.2'),
                release('v3.0.0', prerelease=None)]
        self.assertEqual([p['version'] for p in cm.github_packages('own/app', rows)], ['1.2.3'])

    def test_only_mac_arm_or_universal_dmg_zip_and_exact_official_repo(self):
        accepted = ['Own-1.2.3-macos-arm64.dmg', 'Own-1.2.3-macos-universal.zip']
        refused = ['Own-1.2.3-macos-arm64.pkg', 'Own-1.2.3-macos-x86_64.dmg',
                   'Own-1.2.3-windows-arm64.zip', 'Own-1.2.3-macos-arm64-debug.zip',
                   'Own-1.2.3-universal-i386-x86_64.dmg', 'Own-1.2.3-macos-arm64.tar.gz']
        for name in accepted + refused:
            self.assertEqual(bool(cm.github_packages('own/app', [release('v1.2.3', name)])), name in accepted, name)
        changed = release('v1.2.3')
        changed['assets'][0]['browser_download_url'] = 'https://github.com/foreign/app/releases/download/v1.2.3/Own-macos-arm64.dmg'
        self.assertFalse(cm.github_packages('own/app', [changed]))

    def test_another_component_of_the_same_release_is_not_the_card(self):
        # Synthetic: the shape of #447, two programs in one release.
        row = release('v1.2.3', 'veans-v1.2.3-darwin-10.15-arm64-full.zip')
        row['assets'] += release('v1.2.3', 'own-v1.2.3-darwin-10.15-arm64-full.zip')['assets']
        self.assertEqual([p['name'] for p in cm.github_packages('own/app', [row], 'own')],
                         ['own-v1.2.3-darwin-10.15-arm64-full.zip'])

    def test_unknown_digest_and_bytes_are_unknown_not_invented(self):
        row = release('v1.2.3')
        row['assets'][0].update(size=0, digest='sha256:wrong')
        result = cm.github_packages('own/app', [row])[0]
        self.assertIsNone(result['bytes'])
        self.assertIsNone(result['sha256'])
        exact = cm.github_packages('own/app', [release('v1.2.3')])[0]
        self.assertEqual(exact['bytes'], 123)
        self.assertEqual(exact['sha256'], 'a' * 64)

    def test_variants_and_retags_of_one_version_do_not_become_a_pair(self):
        same = cm.github_packages('own/app', [release('v1.2.3'), release('1.2.3')])
        self.assertFalse(cm.select_pair(same))
        newer = release('v1.2.4', published_at='2026-12-02T00:00:00Z')
        pair = cm.select_pair(same + cm.github_packages('own/app', [newer]))
        self.assertEqual([p['version'] for p in pair], ['1.2.3', '1.2.4'])

    def test_signed_or_credential_urls_are_neither_fetched_nor_kept(self):
        for url in ['http://own.test/a', 'https://user:password@own.test/a',
                    'https://own.test/a?token=own-fixture', 'https://own.test/a?X-Amz-Signature=own-fixture']:
            self.assertFalse(cm.secure_url(url))
        self.assertTrue(cm.secure_url('https://own.test/download?show_all=1'))


class Grouping(unittest.TestCase):
    def test_precise_permission_receipt_separates_sandbox_tcc_and_installer(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            receipt = root / 'docs/verification/cicli-mac-026/parte-5/own.json'
            receipt.parent.mkdir(parents=True)
            row = {'current_obstacle': 'permessi TCC/AppleEvents/App Sandbox rilevati', 'receipt': 'own.json'}
            for permission, group in [('PERMISSION com.apple.security.app-sandbox', 'sandbox'),
                                      ('PERMISSION NSMicrophoneUsageDescription', 'TCC'),
                                      ('PERMISSION Contents/Library/LoginItems', 'installatore')]:
                receipt.write_text(json.dumps({'attempts': [{'checks': {'permissions': permission}}]}))
                self.assertEqual(cm.first_group(row, root), group)
        self.assertEqual(cm.first_group({'current_obstacle': 'firma Developer ID valida assente'}), 'firma')
        self.assertEqual(cm.first_group({'current_obstacle': 'download richiede consenso; firma/notarizzazione non lette'}), 'altro')

    def test_notarized_success_is_not_a_signature_failure_when_sandbox_blocks(self):
        self.assertEqual(cm.first_group({'current_obstacle': '7.5.0: Developer ID notarizzato; App Sandbox, container personale'}), 'sandbox')
        self.assertEqual(cm.first_group({'current_obstacle': '2.5.0: nessun Developer ID; AppleEvents/input monitoring'}), 'firma')


class Readers(unittest.TestCase):
    def test_github_cache_drops_body_and_prevents_repeated_requests(self):
        with tempfile.TemporaryDirectory() as temp:
            reader = cm.Reader(temp, api_budget=1)
            answer = subprocess.CompletedProcess([], 0, json.dumps([release('v1.2.3')]).encode(), b'')
            with patch.object(cm.subprocess, 'run', return_value=answer) as run:
                self.assertEqual(reader.api('own/app', 1), reader.api('own/app', 1))
                self.assertEqual(run.call_count, 1)
                with self.assertRaisesRegex(cm.Refused, 'Budget'):
                    reader.api('own/app', 2)
            self.assertNotIn('untrusted text', next(Path(temp).glob('*.json')).read_text())

    def test_rate_limit_stops_without_a_retry_or_successful_empty_result(self):
        with tempfile.TemporaryDirectory() as temp:
            answer = subprocess.CompletedProcess([], 1, b'', b'HTTP 403 rate limit exceeded')
            with patch.object(cm.subprocess, 'run', return_value=answer) as run:
                with self.assertRaisesRegex(cm.Refused, 'Limite API'):
                    cm.Reader(temp).api('own/app', 1)
                self.assertEqual(run.call_count, 1)

    def test_offline_missing_cache_cannot_trigger_a_network_request(self):
        with tempfile.TemporaryDirectory() as temp:
            with patch.object(cm.subprocess, 'run', side_effect=AssertionError('no network')):
                with self.assertRaisesRegex(cm.Refused, 'Cache incompleta'):
                    cm.Reader(temp, offline=True).api('own/app', 1)

    def test_non_html_response_is_not_read_as_application_bytes(self):
        class Binary:
            headers = {'Content-Type': 'application/octet-stream'}
            def __enter__(self): return self
            def __exit__(self, *_): pass
            def read(self, _): raise AssertionError('must not download a binary')
        with tempfile.TemporaryDirectory() as temp:
            with patch.object(cm.urllib.request, 'build_opener') as opener:
                opener.return_value.open.return_value = Binary()
                result = cm.Reader(temp).page('https://own.test/download', {'own.test'})
            self.assertIn('Non HTML', result['error'])

    def test_official_web_pairs_keep_unknown_receipts_and_do_not_follow_sources(self):
        class Fake:
            def page(self, url, hosts):
                self_url = 'https://own.test/download'
                self.assertion = url == self_url
                if not self.assertion: raise AssertionError('unexpected page fetch')
                return {'resolved': url, 'error': '', 'links': [
                    'https://own.test/Own-1.2.3-macos-arm64.dmg',
                    'https://own.test/Own-1.2.4-macos-arm64.zip',
                    'https://own.test/Own-2.0.0-beta-macos-arm64.dmg',
                    'https://own.test/tree/source/releases',
                    'https://foreign.test/Own-4.0.0-macos-arm64.dmg']}
        row = {'id': 'own', 'repo': 'https://own.test/repo', 'website': 'https://own.test/download',
               'sources': [], 'current_obstacle': 'download non disponibile'}
        result = cm.scan(row, Fake())
        self.assertEqual([p['version'] for p in result['pair']], ['1.2.3', '1.2.4'])
        self.assertTrue(all(p['bytes'] is None and p['sha256'] is None for p in result['pair']))

    def test_partial_report_is_not_marked_complete_or_qualified(self):
        with tempfile.TemporaryDirectory() as temp:
            doc = cm.write_report([], temp, complete=False, api_calls=0)
            self.assertFalse(doc['complete'])
            self.assertEqual(doc['qualified_apps'], 0)


if __name__ == '__main__':
    unittest.main()
