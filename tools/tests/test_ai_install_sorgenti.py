"""`tools/ai_install_sorgenti.py`: il token GitHub va solo verso `api.github.com` (#696)."""
import sys
import unittest
import urllib.request
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import ai_install_sorgenti as sorgenti


class Token(unittest.TestCase):
    def test_il_token_va_solo_verso_api_github_mai_verso_codeload_ne_sui_redirect(self):
        with mock.patch.object(sorgenti, "_TOKEN", "segreto"):
            aperti = []

            class FintaRisposta:
                def __enter__(self):
                    return self

                def __exit__(self, *a):
                    return False

            def finto_open(req, timeout=None):
                aperti.append(req)
                return FintaRisposta()

            with mock.patch.object(sorgenti._APRITORE, "open", side_effect=finto_open):
                sorgenti.richiesta("https://api.github.com/repos/o/r")
                self.assertEqual(aperti[-1].get_header("Authorization"), "Bearer segreto")
                sorgenti.richiesta("https://codeload.github.com/o/r/tar.gz/refs/tags/v1")
                self.assertIsNone(aperti[-1].get_header("Authorization"))
                sorgenti.apri_senza_token("https://codeload.github.com/o/r/tar.gz/refs/tags/v1", "*/*")
                self.assertIsNone(aperti[-1].get_header("Authorization"))

            # Su redirect fuori da api.github.com il token si toglie.
            gestore = sorgenti._TogliTokenRedirect()
            req = urllib.request.Request(
                "https://api.github.com/x", headers={"Authorization": "Bearer segreto"}
            )
            redir = gestore.redirect_request(req, None, 302, "x", {}, "https://codeload.github.com/y")
            self.assertIsNone(redir.get_header("Authorization"))
            req2 = urllib.request.Request(
                "https://api.github.com/x", headers={"Authorization": "Bearer segreto"}
            )
            redir2 = gestore.redirect_request(req2, None, 302, "x", {}, "https://api.github.com/y")
            self.assertEqual(redir2.get_header("Authorization"), "Bearer segreto")


if __name__ == "__main__":
    unittest.main()
