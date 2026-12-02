"""What the page generator hands to the Doop design: the catalog as the design can read it."""


def without_null_release(apps):
    """Doop reads `release.date`; a `"release": null` (VideoX-Fun) means no release, so the key is dropped."""
    for app in apps:
        if app.get("release") is None:
            app.pop("release", None)
    return apps
