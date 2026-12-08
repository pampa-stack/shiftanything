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

    def test_subject_alone_is_sufficient_but_ambiguous_roles_stop(self):
        attribution = 'AUTHREQ_ATTRIBUTION: msgID=1.1, responsible={TCCDProcess: identifier=org.own.application, },'
        self.assertTrue(permission_evidence(request(), {'org.own.application'}, {'1.1'})['complete'])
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

    def test_subject_only_grant_is_not_dropped_next_to_non_granted_attributed_request(self):
        reader = TccPermissions(Path('/own/login'))
        log = request() + 'AUTHREQ_ATTRIBUTION: msgID=1.1, responsible={TCCDProcess: identifier=org.own.application, },\n'
        log += request(message='2.1', auth='2')  # No ATTRIBUTION line for this grant.
        with patch.object(reader, 'read', return_value=log):
            self.assertFalse(reader({'org.own.application'}, Path('/own/login/Library/Mail')))

    def test_path_or_observed_pid_in_subject_and_responsible_or_accessing_also_identify_grants(self):
        root = Path('/own/private/Applications')
        for subject in (str(root / 'Own App.app/Contents/MacOS/Own App'), 'unknown, pid=42'):
            evidence = permission_evidence(request(subject=subject, auth='2'), {'org.own.application'}, application_root=root, process_ids={42})
            self.assertTrue(evidence['complete']); self.assertTrue(evidence['granted'])
        for role in ('responsible', 'accessing'):
            log = request(subject='other.apple.helper', auth='2')
            log += 'AUTHREQ_ATTRIBUTION: msgID=1.1, ' + role + '={TCCDProcess: pid=42, binary_path=/own/private/Applications/Own.app/main, },'
            evidence = permission_evidence(log, {'org.own.application'}, application_root=root)
            self.assertTrue(evidence['complete']); self.assertTrue(evidence['granted'])
        unrelated = permission_evidence(request(subject='/own/private/Applications-similar/main', auth='2'), {'org.own.application'}, application_root=root)
        self.assertFalse(unrelated['complete'])

    def test_pid_learned_from_a_named_actor_covers_later_pid_only_subject(self):
        log = request() + 'AUTHREQ_ATTRIBUTION: msgID=1.1, responsible={TCCDProcess: identifier=org.own.application, pid=42, },\n'
        log += request(message='2.1', subject='unknown, pid=42', auth='2')
        evidence = permission_evidence(log, {'org.own.application'})
        self.assertEqual(evidence['granted'], ['2.1'])

    def test_process_metadata_only_remembers_pids_under_the_private_applications_root(self):
        from types import SimpleNamespace
        reader = TccPermissions(Path('/own/login'), Path('/own/private'))
        result = SimpleNamespace(stdout='42 /own/private/Applications/Own App.app/main\n43 /own/private/Applications-similar/main\n44 /Applications/Other.app/main\n', stderr='')
        with patch('tcc_permissions.subprocess.run', return_value=result): reader.observe_processes()
        self.assertEqual(reader.process_ids, {42})

    def test_live_reader_reads_every_tcc_line_for_the_full_interval_without_an_identity_prefilter(self):
        reader = TccPermissions(Path('/own/login'))
        directory = Path('/own/login/Library/Application Support/com.apple.sharedfilelist')
        for log, allowed in ((request(), True), (request(auth='2'), False),
                             (request() + 'PROMPT: msgID=1.1, displayed=yes,', False), ('', False)):
            with self.subTest(log=log), patch.object(reader, 'read', return_value=log) as read:
                self.assertEqual(reader({'org.own.application'}, directory), allowed)
                read.assert_called_once_with('TRUEPREDICATE')
        with patch.object(reader, 'read', side_effect=RuntimeError('STOP unavailable')):
            with self.assertRaises(RuntimeError): reader({'org.own.application'}, directory)


if __name__ == '__main__':
    unittest.main()
