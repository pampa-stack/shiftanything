"""Every AI card has an offline image and auditable provenance (#272).

Normalization and the generated-initials fallback need Pillow; without it those
checks are skipped with a reason instead of erroring (#338, AX42).
"""
import copy
import hashlib
import json
from io import BytesIO
from pathlib import Path
import shutil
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

    @unittest.skipUnless(HAS_PILLOW and shutil.which('convert'),
                         'Serve convert di ImageMagick per la prova SVG (#338)')
    def test_normalizzazione_svg_geometrico_su_canvas_quadrata(self):
        from PIL import Image
        # Fixture geometrica propria: nessun riferimento esterno, script o entità.
        svg = ('<svg xmlns="http://www.w3.org/2000/svg" width="100" height="40">'
               '<rect width="100" height="40" fill="#3279cb"/>'
               '<circle cx="20" cy="20" r="10" fill="#ffffff"/></svg>').encode('utf-8')
        with Image.open(BytesIO(ai_icone.normalize(svg))) as result:
            self.assertEqual(result.width, result.height)
            self.assertEqual(result.width, ai_icone.SIZE)

    @unittest.skipUnless(HAS_PILLOW, NEEDS_PILLOW)
    def test_ripiego_rigenerabile_senza_font_o_servizi(self):
        first = ai_icone.initials('Example')
        self.assertEqual(hashlib.sha256(first).digest(), hashlib.sha256(ai_icone.initials('Example')).digest())
        self.assertNotEqual(first, ai_icone.initials('Other'))

    def _finto_acquire(self, work, coppie, errore_avatar=None, solleva=None):
        """Voci di catalogo, manifest registrato e download finto (#338).

        coppie: [(colore registrato, colore scaricato)] per voce, con
        proprietari distinti; errore_avatar: fallimento del download avatar;
        solleva: {frammento di URL: eccezione} per interrompere la prova a metà.
        """
        from PIL import Image

        def raster(colore):
            liquido = BytesIO()
            Image.new('RGBA', (100, 40), colore).save(liquido, 'PNG')
            return liquido.getvalue()

        controllo = {'errore_avatar': errore_avatar, 'solleva': dict(solleva or {})}
        radice = Path(work) / 'radice'
        (radice / 'crates' / 'core').mkdir(parents=True)
        voci, registrati = [], []
        for indice, (registrato, scaricato) in enumerate(coppie):
            proprietario = f'testowner-{indice}'
            voci.append({'id': 'ai-test--demo' if indice == 0 else f'ai-test--demo-{indice + 1}',
                         'name': 'Demo', 'author': 'proprietario',
                         'repo': f'https://github.com/{proprietario}/testrepo',
                         'license': {'spdx': 'MIT', 'declared': True}})
            registrati.append((raster(registrato), raster(scaricato)))
        (radice / 'crates' / 'core' / 'ai.json').write_text(json.dumps({'entries': voci}))
        icone = Path(work) / 'icone'
        icone.mkdir()
        manifest = icone / 'SOURCES.json'
        pagine = {voce['repo'] for voce in voci}
        avatar = {f'https://github.com/testowner-{indice}.png': registrati[indice][1] for indice in range(len(voci))}
        schede, file_icone, grezzi = [], [], []
        for indice, voce in enumerate(voci):
            avatar_url = f'https://github.com/testowner-{indice}.png'
            grezzo_registrato = registrati[indice][0]
            grezzi.append(registrati[indice][1])
            icona = icone / (voce['id'] + '.png')
            icona.write_bytes(ai_icone.normalize(grezzo_registrato))
            file_icone.append(icona)
            schede.append({'id': voce['id'], 'title': voce['name'], 'author': 'proprietario',
                           'repo': voce['repo'], 'retrieved_at': '2026-01-01T00:00:00+00:00',
                           'attempts': [{'url': voce['repo'], 'purpose': 'README image metadata', 'error': 'HTTP 404'},
                                        {'url': avatar_url, 'purpose': 'owner-avatar', 'error': None}],
                           'license': None, 'license_note': 'Image licence not declared.',
                           'use': 'test', 'commit': None, 'logo_discovery': 'none',
                           'project_license': voce['license'], 'kind': 'owner-avatar', 'source': avatar_url,
                           'source_sha256': ai_icone.digest(grezzo_registrato),
                           'file': f'assets/ai-icons/{voce["id"]}.png',
                           'sha256': ai_icone.digest(icona.read_bytes()),
                           'bytes': len(icona.read_bytes()), 'size': [64, 64], 'transform': 'test'})

        def finta_richiesta(url, pausa):
            for frammento, eccezione in controllo['solleva'].items():
                if frammento in url:
                    raise eccezione
            if url in pagine:
                return None, 'HTTP 404'
            if controllo['errore_avatar'] is not None and url in avatar:
                return None, controllo['errore_avatar']
            if url in avatar:
                return avatar[url], None
            raise AssertionError(f'richiesta imprevista: {url}')

        manifest.write_text(json.dumps({'format': 1, 'total_bytes': sum(s['bytes'] for s in schede), 'icons': schede}))
        return radice, icone, manifest, voci, file_icone, grezzi, finta_richiesta, controllo

    def _esegui_acquire(self, radice, icone, manifest, finta_richiesta, lavoro, accetta=False):
        cache = Path(lavoro) / 'cache'
        with patch.object(ai_icone, 'ROOT', radice), patch.object(ai_icone, 'ASSETS', icone), \
                patch.object(ai_icone, 'MANIFEST', manifest), \
                patch.object(ai_icone, 'request_once', side_effect=finta_richiesta):
            return ai_icone.acquire(cache, 0.5, accept_avatar_change=accetta), cache

    @unittest.skipUnless(HAS_PILLOW, NEEDS_PILLOW)
    def test_avatar_uguale_nulla_cambia(self):
        with tempfile.TemporaryDirectory() as lavoro:
            radice, icone, manifest, voci, file_icone, _, finta, _ = self._finto_acquire(lavoro, [('#3279cb', '#3279cb')])
            prima = file_icone[0].read_bytes()
            cambiati, _ = self._esegui_acquire(radice, icone, manifest, finta, lavoro)
            self.assertEqual(cambiati, [])
            self.assertEqual(file_icone[0].read_bytes(), prima)

    @unittest.skipUnless(HAS_PILLOW, NEEDS_PILLOW)
    def test_avatar_diverso_segnalato_e_icona_invariata(self):
        with tempfile.TemporaryDirectory() as lavoro:
            radice, icone, manifest, voci, file_icone, grezzi, finta, _ = self._finto_acquire(lavoro, [('#3279cb', '#cb3279')])
            prima = file_icone[0].read_bytes()
            scheda_prima = json.loads(manifest.read_text())['icons'][0]['sha256']
            cambiati, cache = self._esegui_acquire(radice, icone, manifest, finta, lavoro)
            self.assertEqual(cambiati, [voci[0]['id']])
            self.assertEqual(file_icone[0].read_bytes(), prima)
            scheda = json.loads(manifest.read_text())['icons'][0]
            self.assertEqual(scheda['sha256'], scheda_prima)
            self.assertEqual(scheda['avatar_change_held']['source_sha256'], ai_icone.digest(grezzi[0]))
            self.assertFalse((cache / (voci[0]['id'] + '.json')).exists())

    @unittest.skipUnless(HAS_PILLOW, NEEDS_PILLOW)
    def test_avatar_diverso_con_opzione_esplicita_aggiornata(self):
        with tempfile.TemporaryDirectory() as lavoro:
            radice, icone, manifest, voci, file_icone, grezzi, finta, _ = self._finto_acquire(lavoro, [('#3279cb', '#cb3279')])
            prima = file_icone[0].read_bytes()
            cambiati, _ = self._esegui_acquire(radice, icone, manifest, finta, lavoro, accetta=True)
            self.assertEqual(cambiati, [voci[0]['id']])
            self.assertNotEqual(file_icone[0].read_bytes(), prima)
            self.assertEqual(file_icone[0].read_bytes(), ai_icone.normalize(grezzi[0]))
            scheda = json.loads(manifest.read_text())['icons'][0]
            self.assertEqual(scheda['source_sha256'], ai_icone.digest(grezzi[0]))

    @unittest.skipUnless(HAS_PILLOW, NEEDS_PILLOW)
    def test_ritratto_escluso_anche_con_cache_o_accettazione_esplicita(self):
        for cache_popolata in (False, True):
            with self.subTest(cache_popolata=cache_popolata), tempfile.TemporaryDirectory() as lavoro:
                radice, icone, manifest, voci, file_icone, _, finta, controllo = self._finto_acquire(
                    lavoro, [('#3279cb', '#3279cb')])
                if cache_popolata:
                    self._esegui_acquire(radice, icone, manifest, finta, lavoro)
                voce = voci[0]
                documento = json.loads(manifest.read_text())
                esclusioni = {voce['id']: 'photographic'}
                documento['owner_avatar_exclusions'] = esclusioni
                manifest.write_text(json.dumps(documento))
                controllo['solleva'] = {'.png': AssertionError('Avatar escluso richiesto')}

                for _ in range(2):
                    cambiati, _ = self._esegui_acquire(radice, icone, manifest, finta, lavoro, accetta=True)
                    risultato = json.loads(manifest.read_text())
                    self.assertEqual(cambiati, [])
                    self.assertEqual(risultato['owner_avatar_exclusions'], esclusioni)
                    self.assertEqual(risultato['icons'][0]['kind'], 'generated-initials')
                    self.assertEqual(file_icone[0].read_bytes(), ai_icone.initials(voce['name']))

    @unittest.skipUnless(HAS_PILLOW, NEEDS_PILLOW)
    def test_ritratto_escluso_puo_usare_il_logo_del_progetto(self):
        with tempfile.TemporaryDirectory() as lavoro:
            radice, icone, manifest, voci, file_icone, grezzi, finta, controllo = self._finto_acquire(
                lavoro, [('#3279cb', '#cb3279')])
            voce = voci[0]
            documento = json.loads(manifest.read_text())
            documento['owner_avatar_exclusions'] = {voce['id']: 'photographic'}
            manifest.write_text(json.dumps(documento))
            controllo['solleva'] = {'github.com/testowner-0.png': AssertionError('Avatar escluso richiesto')}
            commit = 'c' * 40
            url_logo = f'https://raw.githubusercontent.com/testowner-0/testrepo/{commit}/logo.png'
            metadati = {'currentOid': commit, 'contentType': 'file', 'path': 'logo.png'}
            pagina = '<script type="application/json">' + json.dumps(metadati, separators=(',', ':')) + '</script>'

            def finta_con_logo(url, pausa):
                if url == voce['repo']:
                    return pagina.encode(), None
                if url == url_logo:
                    return grezzi[0], None
                return finta(url, pausa)

            self._esegui_acquire(radice, icone, manifest, finta_con_logo, lavoro)
            self.assertEqual(file_icone[0].read_bytes(), ai_icone.normalize(grezzi[0]))
            self.assertEqual(json.loads(manifest.read_text())['icons'][0]['source'], url_logo)
            self._esegui_acquire(radice, icone, manifest, finta, Path(lavoro) / 'cache-vuota')
            self.assertEqual(json.loads(manifest.read_text())['icons'][0]['source'], url_logo)

    @unittest.skipUnless(HAS_PILLOW, NEEDS_PILLOW)
    def test_errore_download_conserva_icona_fissata(self):
        with tempfile.TemporaryDirectory() as lavoro:
            radice, icone, manifest, voci, file_icone, _, finta, _ = self._finto_acquire(
                lavoro, [('#3279cb', '#cb3279')], errore_avatar='TimeoutError')
            prima = file_icone[0].read_bytes()
            scheda_prima = json.loads(manifest.read_text())['icons'][0]['sha256']
            cambiati, cache = self._esegui_acquire(radice, icone, manifest, finta, lavoro)
            self.assertEqual(cambiati, [])
            self.assertEqual(file_icone[0].read_bytes(), prima)
            scheda = json.loads(manifest.read_text())['icons'][0]
            self.assertEqual(scheda['sha256'], scheda_prima)
            self.assertFalse((cache / (voci[0]['id'] + '.json')).exists())

    @unittest.skipUnless(HAS_PILLOW, NEEDS_PILLOW)
    def test_scrittura_interrotta_del_manifest_conserva_le_esclusioni(self):
        with tempfile.TemporaryDirectory() as lavoro:
            radice, icone, manifest, voci, _, _, finta, _ = self._finto_acquire(
                lavoro, [('#3279cb', '#3279cb')])
            documento = json.loads(manifest.read_text())
            documento['owner_avatar_exclusions'] = {voci[0]['id']: 'photographic'}
            manifest.write_text(json.dumps(documento))
            prima = manifest.read_bytes()
            scrivi = Path.write_text

            def scrittura_interrotta(path, testo, *args, **kwargs):
                if path.name == manifest.name:
                    scrivi(path, testo[:10], *args, **kwargs)
                    raise OSError('scrittura interrotta')
                return scrivi(path, testo, *args, **kwargs)

            with patch.object(Path, 'write_text', scrittura_interrotta):
                with self.assertRaisesRegex(OSError, 'scrittura interrotta'):
                    self._esegui_acquire(radice, icone, manifest, finta, lavoro)
            self.assertEqual(manifest.read_bytes(), prima)

    @unittest.skipUnless(HAS_PILLOW, NEEDS_PILLOW)
    def test_interruzione_non_perde_il_confronto_alla_ripresa(self):
        with tempfile.TemporaryDirectory() as lavoro:
            coppie = [('#3279cb', '#3279cb'), ('#2279cb', '#cb2279')]
            radice, icone, manifest, voci, file_icone, _, finta, controllo = self._finto_acquire(lavoro, coppie)
            manifest_prima = manifest.read_text()
            prima_seconda = file_icone[1].read_bytes()
            controllo['solleva'] = {'testowner-1': RuntimeError('interruzione')}
            with self.assertRaises(RuntimeError):
                self._esegui_acquire(radice, icone, manifest, finta, lavoro)
            self.assertEqual(manifest.read_text(), manifest_prima)
            controllo['solleva'] = {}
            cambiati, _ = self._esegui_acquire(radice, icone, manifest, finta, lavoro)
            self.assertEqual(cambiati, [voci[1]['id']])
            self.assertEqual(file_icone[1].read_bytes(), prima_seconda)


if __name__ == '__main__':
    unittest.main()
