"""Every AI card has an offline image and auditable provenance (#272)."""
import copy
import hashlib
import json
from io import BytesIO
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import ai_icone
import ai_scheda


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

    def test_ripiego_rigenerabile_senza_font_o_servizi(self):
        first = ai_icone.initials('Example')
        self.assertEqual(hashlib.sha256(first).digest(), hashlib.sha256(ai_icone.initials('Example')).digest())
        self.assertNotEqual(first, ai_icone.initials('Other'))


if __name__ == '__main__':
    unittest.main()
