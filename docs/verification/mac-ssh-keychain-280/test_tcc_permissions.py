"""Own TCC log fixtures, never the personal database."""
import unittest
from unittest.mock import patch

from pathlib import Path

from tcc_permissions import TccPermissions, permission_evidence, opaque_notice_allowed


def request(message='1.1', subject='org.own.application', auth='1', service='kTCCServiceSystemPolicyAllFiles'):
    return (f'AUTHREQ_CTX: msgID={message}, service={service}, preflight=yes,\n'
            f'AUTHREQ_SUBJECT: msgID={message}, subject={subject},\n'
            f'AUTHREQ_RESULT: msgID={message}, authValue={auth},\n')


class TccPermissionsTests(unittest.TestCase):
    def test_denied_or_undetermined_results_are_not_grants_but_allowed_and_limited_are(self):
        for auth in ('0', '1', '2', '3', '9'):
            with self.subTest(auth=auth):
                evidence = permission_evidence(request(auth=auth), {'org.own.application'})
                self.assertEqual(evidence['complete'], auth != '9')
                self.assertEqual(bool(evidence['granted']), auth in ('2', '3'))

    def test_app_in_attribution_does_not_inherit_the_observers_granted_accessibility(self):
        lines = request() + request(message='2.1', subject='test.own.observer', auth='2', service='kTCCServiceAccessibility')
        lines += 'AUTHREQ_ATTRIBUTION: msgID=2.1, responsible={TCCDProcess: identifier=test.own.observer, }, accessing={TCCDProcess: identifier=test.own.observer, }, requesting={TCCDProcess: identifier=org.own.application, },'
        evidence = permission_evidence(lines, {'org.own.application'})
        self.assertTrue(evidence['complete']); self.assertFalse(evidence['granted'])
        self.assertEqual([r['msgID'] for r in evidence['requests']], ['1.1'])

    def test_prompt_anywhere_in_the_attributed_requests_and_missing_or_ambiguous_evidence_block(self):
        for lines in ('', request().replace('AUTHREQ_RESULT:', 'MISSING:'),
                      request().replace('AUTHREQ_CTX:', 'MISSING:'),
                      request().replace('subject=org.own.application,', 'subject=,'),
                      request() + 'AUTHREQ_SUBJECT: msgID=1.1, subject=other.app.subject,\n'):
            with self.subTest(lines=lines):
                self.assertFalse(permission_evidence(lines, {'org.own.application'})['complete'])
        self.assertFalse(permission_evidence(request(), {'org.own.application'}, {'1.1', 'missing.2'})['complete'])
        evidence = permission_evidence(request() + 'PROMPT: msgID=1.1, displayed=yes,', {'org.own.application'})
        self.assertTrue(evidence['prompted'])

    def test_entitled_helper_with_the_app_responsible_is_a_grant_even_without_subject(self):
        lines = request(auth='2', service='kTCCServiceAddressBook').replace('AUTHREQ_SUBJECT: msgID=1.1, subject=org.own.application,\n', '')
        lines += 'AUTHREQ_ATTRIBUTION: msgID=1.1, attribution={responsible={TCCDProcess: identifier=org.own.application, }, requesting={TCCDProcess: identifier=com.apple.Helper, }, },'
        evidence = permission_evidence(lines, {'org.own.application'})
        self.assertTrue(evidence['complete']); self.assertTrue(evidence['granted'])

    def test_service_grants_block_their_folders_broad_grants_and_unknown_folders_fail_closed(self):
        login = Path('/own/login')
        for service, directory in (
                ('AddressBook', 'Library/Application Support/AddressBook/deeper'),
                ('Calendar', 'Library/Calendars'), ('Reminders', 'Library/Reminders'),
                ('Photos', 'Library/Photos'), ('PhotosAdd', 'Library/Containers/com.apple.Photos/Data'),
                ('FileProviderDomain', 'Library/Application Support/CloudDocs'),
                ('SystemPolicyAllFiles', 'Library/Mail'), ('SystemPolicyAppData', 'Library/Messages'),
                ('SystemPolicyAllFiles', 'Library/Safari')):
            with self.subTest(service=service, directory=directory):
                evidence = permission_evidence(request(auth='2', service='kTCCService' + service), {'org.own.application'})
                self.assertFalse(opaque_notice_allowed(evidence, login / directory, login))
        grant = permission_evidence(request(auth='2', service='kTCCServiceAddressBook'), {'org.own.application'})
        for directory in ('Library/Application Support/com.apple.sharedfilelist',
                          'Library/Group Containers/group.com.apple.loginwindow.persistent-apps',
                          'Library/Application Support/CloudDocs'):
            self.assertTrue(opaque_notice_allowed(grant, login / directory, login))
        for directory in ('Library/Unknown', 'Library/Application Support/AddressBook-similar'):
            self.assertFalse(opaque_notice_allowed(grant, login / directory, login))
        no_grant = permission_evidence(request(), {'org.own.application'})
        self.assertTrue(opaque_notice_allowed(no_grant, login / 'Library/Unknown', login))
        unknown_grant = permission_evidence(request(auth='2', service='kTCCServiceFutureService'), {'org.own.application'})
        self.assertFalse(opaque_notice_allowed(unknown_grant, login / 'Library/Safari', login))

    def test_full_request_query_must_recover_attribution_and_unambiguous_roles(self):
        attribution = 'AUTHREQ_ATTRIBUTION: msgID=1.1, responsible={TCCDProcess: identifier=org.own.application, },'
        self.assertFalse(permission_evidence(request(), {'org.own.application'}, {'1.1'})['complete'])
        self.assertTrue(permission_evidence(request() + attribution, {'org.own.application'}, {'1.1'})['complete'])
        ambiguous = attribution.replace('org.own.application', 'other.app.subject')
        self.assertFalse(permission_evidence(request() + attribution + '\n' + ambiguous, {'org.own.application'}, {'1.1'})['complete'])

    def test_log_reader_diagnostics_or_excessive_output_stop_instead_of_granting_notice(self):
        from types import SimpleNamespace
        reader = TccPermissions(Path('/own/login'))
        for result in (SimpleNamespace(stdout='', stderr='log unavailable'),
                       SimpleNamespace(stdout='x' * (4 * 1024 * 1024 + 1), stderr='')):
            with self.subTest(diagnostic=bool(result.stderr)), patch('tcc_permissions.subprocess.run', return_value=result):
                with self.assertRaises(RuntimeError): reader.read('own predicate')

    def test_live_reader_requires_attribution_and_rechecks_full_interval(self):
        reader = TccPermissions(Path('/own/login'))
        directory = Path('/own/login/Library/Application Support/com.apple.sharedfilelist')
        attribution = 'AUTHREQ_ATTRIBUTION: msgID=1.1, responsible={TCCDProcess: identifier=org.own.application, },'
        attributed_request = request() + attribution
        for log, allowed in ((attributed_request, True), (request(auth='2') + attribution, False),
                             (request() + 'PROMPT: msgID=1.1, displayed=yes,', False), ('', False)):
            with self.subTest(log=log), patch.object(reader, 'read', side_effect=[attribution, log]) as read:
                self.assertEqual(reader({'org.own.application'}, directory), allowed)
                self.assertEqual(read.call_count, 2)
        with patch.object(reader, 'read', return_value=''):
            self.assertFalse(reader({'org.own.application'}, directory))
        with patch.object(reader, 'read', side_effect=RuntimeError('STOP unavailable')):
            with self.assertRaises(RuntimeError): reader({'org.own.application'}, directory)


if __name__ == '__main__':
    unittest.main()
