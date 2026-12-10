"""Every AI card has an offline image and auditable provenance (#272).

Normalization and the generated-initials fallback need Pillow; without it those
checks are skipped with a reason instead of erroring (#338, AX42).
"""
import copy
import hashlib
import json
from io import BytesIO
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import ai_icone
import ai_scheda

try:
    from PIL import Image  # noqa: F401
    HAS_PILLOW = True
except ImportError:
    HAS_PILLOW = False

NEEDS_PILLOW = 'Pillow assente (AX42): normalizzazione non verificabile'


class IconeAI(unittest.TestCase):
    def test_catalogo_completo_provenienza_e_copie_locali(self):
        ai_icone.verify()

    def test_schede_repo_mcp_skill_usano_i_file_verificati(self):
        records = {r['id']: r for r in json.loads(ai_icone.MANIFEST.read_text())['icons']}
        catalog, programs, _ = ai_scheda.carica()
        for entry in catalog['entries']:
            for language in ('it', 'en'):
                app = ai_scheda.come_app(entry, language, programs)
                self.assertEqual(app['logo'], 'media/ai-icons/' + Path(records[entry['id']]['file']).name)
                self.assertTrue((ai_icone.FRONTEND / app['logo']).is_file())

    def test_un_file_senza_provenienza_non_passa(self):
        document = json.loads(ai_icone.MANIFEST.read_text())
        broken = copy.deepcopy(document)
        broken['icons'][0]['source'] = ''
        original = Path.read_text

        def read(path, *args, **kwargs):
            if path == ai_icone.MANIFEST:
                return json.dumps(broken)
            return original(path, *args, **kwargs)
        with patch.object(Path, 'read_text', read):
            with self.assertRaisesRegex(ValueError, 'Incomplete provenance'):
                ai_icone.verify()

    def test_logo_readme_viene_fissato_al_commit_della_repo(self):
        commit = 'a' * 40
        metadata = {'currentOid': commit, 'richText': '<img alt="logo" src="https://github.com/ours/project/raw/main/docs/logo.png">'}
        # Own minimal GitHub-shaped fixture; no upstream HTML or source code copied.
        page = '<script type="application/json">' + json.dumps(metadata, separators=(',', ':')) + '</script>'
        self.assertEqual(ai_icone.page_metadata(page, 'https://github.com/ours/project'),
                         (commit, f'https://raw.githubusercontent.com/ours/project/{commit}/docs/logo.png'))
        metadata['richText'] = '<img alt="logo" src="https://example.org/logo.png">'
        page = '<script type="application/json">' + json.dumps(metadata, separators=(',', ':')) + '</script>'
        self.assertEqual(ai_icone.page_metadata(page, 'https://github.com/ours/project'), (commit, None))

    def test_un_logo_con_spazi_usa_un_url_valido(self):
        commit = 'b' * 40
        metadata = {'currentOid': commit, 'richText': '<img alt="logo" src="https://raw.githubusercontent.com/ours/project/main/a%20logo.png">'}
        page = '<script type="application/json">' + json.dumps(metadata, separators=(',', ':')) + '</script>'
        self.assertEqual(ai_icone.page_metadata(page, 'https://github.com/ours/project')[1],
                         f'https://raw.githubusercontent.com/ours/project/{commit}/a%20logo.png')

    @unittest.skipUnless(HAS_PILLOW, NEEDS_PILLOW)
    def test_normalizzazione_non_deforma_il_logo(self):
        from PIL import Image
        # Original raster input generated here, no third-party fixture or font.
        source = BytesIO()
        Image.new('RGBA', (100, 40), '#3279cb').save(source, 'PNG')
        with Image.open(BytesIO(ai_icone.normalize(source.getvalue()))) as result:
            bounds = result.getchannel('A').getbbox()
            self.assertGreater(bounds[2] - bounds[0], bounds[3] - bounds[1])
            self.assertGreater(bounds[1], 0)
            self.assertLess(bounds[3], result.height)
            self.assertLessEqual(result.width, ai_icone.SIZE)

    @unittest.skipUnless(HAS_PILLOW, NEEDS_PILLOW)
    def test_ripiego_rigenerabile_senza_font_o_servizi(self):
        first = ai_icone.initials('Example')
        self.assertEqual(hashlib.sha256(first).digest(), hashlib.sha256(ai_icone.initials('Example')).digest())
        self.assertNotEqual(first, ai_icone.initials('Other'))

    def _finto_acquire(self, work, registrato, scaricato):
        """Una voce di catalogo, un manifest registrato e un download finto (#338)."""
        from PIL import Image

        def raster(colore):
            liquido = BytesIO()
            Image.new('RGBA', (100, 40), colore).save(liquido, 'PNG')
            return liquido.getvalue()

        grezzo_registrato = raster(registrato)
        grezzo_scaricato = raster(scaricato)
        radice = Path(work) / 'radice'
        (radice / 'crates' / 'core').mkdir(parents=True)
        voce = {'id': 'ai-test--demo', 'name': 'Demo', 'author': 'proprietario',
                'repo': 'https://github.com/testowner/testrepo',
                'license': {'spdx': 'MIT', 'declared': True}}
        (radice / 'crates' / 'core' / 'ai.json').write_text(json.dumps({'entries': [voce]}))
        icone = Path(work) / 'icone'
        icone.mkdir()
        manifest = icone / 'SOURCES.json'
        avatar = 'https://github.com/testowner.png'
        icona = icone / (voce['id'] + '.png')
        icona.write_bytes(ai_icone.normalize(grezzo_registrato))
        scheda = {'id': voce['id'], 'title': voce['name'], 'author': 'proprietario',
                  'repo': voce['repo'], 'retrieved_at': '2026-01-01T00:00:00+00:00',
                  'attempts': [{'url': voce['repo'], 'purpose': 'README image metadata', 'error': 'HTTP 404'},
                               {'url': avatar, 'purpose': 'owner-avatar', 'error': None}],
                  'license': None, 'license_note': 'Image licence not declared.',
                  'use': 'test', 'commit': None, 'logo_discovery': 'none',
                  'project_license': voce['license'], 'kind': 'owner-avatar', 'source': avatar,
                  'source_sha256': ai_icone.digest(grezzo_registrato),
                  'file': f'assets/ai-icons/{voce["id"]}.png',
                  'sha256': ai_icone.digest(icona.read_bytes()),
                  'bytes': len(icona.read_bytes()), 'size': [64, 64], 'transform': 'test'}

        def finta_richiesta(url, pausa):
            if url == voce['repo']:
                return None, 'HTTP 404'
            if url == avatar:
                return grezzo_scaricato, None
            raise AssertionError(f'richiesta imprevista: {url}')

        manifest.write_text(json.dumps({'format': 1, 'total_bytes': scheda['bytes'], 'icons': [scheda]}))
        return radice, icone, manifest, voce, icona, grezzo_scaricato, finta_richiesta

    def _esegui_acquire(self, radice, icone, manifest, finta_richiesta, lavoro, accetta=False):
        cache = Path(lavoro) / 'cache'
        with patch.object(ai_icone, 'ROOT', radice), patch.object(ai_icone, 'ASSETS', icone), \
                patch.object(ai_icone, 'MANIFEST', manifest), \
                patch.object(ai_icone, 'request_once', side_effect=finta_richiesta):
            return ai_icone.acquire(cache, 0.5, accept_avatar_change=accetta), cache

    @unittest.skipUnless(HAS_PILLOW, NEEDS_PILLOW)
    def test_avatar_uguale_nulla_cambia(self):
        with tempfile.TemporaryDirectory() as lavoro:
            radice, icone, manifest, voce, icona, _, finta = self._finto_acquire(lavoro, '#3279cb', '#3279cb')
            prima = icona.read_bytes()
            cambiati, _ = self._esegui_acquire(radice, icone, manifest, finta, lavoro)
            self.assertEqual(cambiati, [])
            self.assertEqual(icona.read_bytes(), prima)

    @unittest.skipUnless(HAS_PILLOW, NEEDS_PILLOW)
    def test_avatar_diverso_segnalato_e_icona_invariata(self):
        with tempfile.TemporaryDirectory() as lavoro:
            radice, icone, manifest, voce, icona, grezzo, finta = self._finto_acquire(lavoro, '#3279cb', '#cb3279')
            prima = icona.read_bytes()
            scheda_prima = json.loads(manifest.read_text())['icons'][0]['sha256']
            cambiati, cache = self._esegui_acquire(radice, icone, manifest, finta, lavoro)
            self.assertEqual(cambiati, [voce['id']])
            self.assertEqual(icona.read_bytes(), prima)
            scheda = json.loads(manifest.read_text())['icons'][0]
            self.assertEqual(scheda['sha256'], scheda_prima)
            self.assertEqual(scheda['avatar_change_held']['source_sha256'], ai_icone.digest(grezzo))
            self.assertFalse((cache / (voce['id'] + '.json')).exists())

    @unittest.skipUnless(HAS_PILLOW, NEEDS_PILLOW)
    def test_avatar_diverso_con_opzione_esplicita_aggiornata(self):
        with tempfile.TemporaryDirectory() as lavoro:
            radice, icone, manifest, voce, icona, grezzo, finta = self._finto_acquire(lavoro, '#3279cb', '#cb3279')
            prima = icona.read_bytes()
            cambiati, _ = self._esegui_acquire(radice, icone, manifest, finta, lavoro, accetta=True)
            self.assertEqual(cambiati, [voce['id']])
            self.assertNotEqual(icona.read_bytes(), prima)
            self.assertEqual(icona.read_bytes(), ai_icone.normalize(grezzo))
            scheda = json.loads(manifest.read_text())['icons'][0]
            self.assertEqual(scheda['source_sha256'], ai_icone.digest(grezzo))


if __name__ == '__main__':
    unittest.main()
