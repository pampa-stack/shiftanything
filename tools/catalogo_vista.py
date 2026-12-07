"""What the page generator hands to the Doop design: the catalog as the design can read it."""

import re
from html import unescape


def stable_provider_options(select):
    """Keep case variants in a stable order, preserving option attributes and labels."""
    options = re.findall(r'<option\b[^>]*>.*?</option>', select, re.S)

    def key(option):
        value = unescape(re.search(r'\bvalue="([^"]*)"', option)[1])
        return value.casefold(), value

    opening = select[:select.index('>') + 1]
    return opening + ''.join(sorted(options, key=key)) + '</select>'


def without_null_release(apps):
    """Doop reads `release.date`; a `"release": null` (VideoX-Fun) means no release, so the key is dropped."""
    for app in apps:
        if app.get("release") is None:
            app.pop("release", None)
    return apps
