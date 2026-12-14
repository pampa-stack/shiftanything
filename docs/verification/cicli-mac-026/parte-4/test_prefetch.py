"""Own package bytes only; no app, network request or macOS API."""
import hashlib
import importlib.util
from pathlib import Path
import tempfile
import unittest

spec = importlib.util.spec_from_file_location('cycle', Path(__file__).with_name('native-cycle.py'))
cycle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cycle)


class PrefetchTests(unittest.TestCase):
    def prepare(self, root, app_id='grass-gis'):
        source = root / 'prefetch' / app_id
        source.mkdir(parents=True)
        home = root / 'profile'
        (home / 'Library/Caches/ShiftAnything').mkdir(parents=True)
        packages = []
        for version in ['1.0.0', '1.0.1']:
            name = 'own-' + version + '.dmg'
            data = ('own synthetic bytes ' + version).encode()
            (source / name).write_bytes(data)
            packages.append([version, name, str(len(data)), hashlib.sha256(data).hexdigest(), 'https://own.invalid/' + name])
        return source, home, packages

    def test_both_reviewed_packages_are_copied_without_consuming_the_predownload(self):
        for app_id in ('grass-gis', 'wireshark', 'labplot'):
            with self.subTest(app_id=app_id), tempfile.TemporaryDirectory() as temporary:
                root = Path(temporary).resolve()
                source, home, packages = self.prepare(root, app_id)
                cycle.seed_downloads(root, home, app_id, packages)
                for _, name, *_ in packages:
                    self.assertEqual((source / name).read_bytes(), (home / 'Library/Caches/ShiftAnything/downloads' / name).read_bytes())

    def test_labplot_proof_requires_prefetched_images(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary).resolve()
            with self.assertRaisesRegex(RuntimeError, 'reviewed DMGs'):
                cycle.seed_downloads(root, root / 'profile', 'labplot', [])

    def test_changed_second_package_stops_before_copying_the_first(self):
        for field in ['bytes', 'size']:
            with self.subTest(field=field), tempfile.TemporaryDirectory() as temporary:
                root = Path(temporary).resolve()
                source, home, packages = self.prepare(root)
                second = source / packages[1][1]
                data = second.read_bytes()
                second.write_bytes(data + b'changed' if field == 'size' else b'x' * len(data))
                with self.assertRaisesRegex(RuntimeError, 'STOP predownload'):
                    cycle.seed_downloads(root, home, 'grass-gis', packages)
                self.assertFalse((home / 'Library/Caches/ShiftAnything/downloads').exists())

    def test_links_traversal_and_existing_destination_are_never_overwritten(self):
        for kind in ['directory-link', 'file-link', 'traversal', 'destination']:
            with self.subTest(kind=kind), tempfile.TemporaryDirectory() as temporary:
                root = Path(temporary).resolve()
                source, home, packages = self.prepare(root)
                if kind == 'directory-link':
                    source.rename(source.with_name('own-original'))
                    source.symlink_to(source.with_name('own-original'), target_is_directory=True)
                elif kind == 'file-link':
                    package = source / packages[0][1]
                    package.rename(source / 'own-original')
                    package.symlink_to(source / 'own-original')
                elif kind == 'traversal':
                    packages[0][1] = '../own-original'
                else:
                    destination = home / 'Library/Caches/ShiftAnything/downloads'
                    destination.mkdir()
                    (destination / 'own-existing').write_bytes(b'preserve')
                with self.assertRaisesRegex(RuntimeError, 'STOP'):
                    cycle.seed_downloads(root, home, 'grass-gis', packages)
                if kind == 'destination':
                    self.assertEqual((destination / 'own-existing').read_bytes(), b'preserve')


if __name__ == '__main__':
    unittest.main()
