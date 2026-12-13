# AI catalog icons (#272)

The AI cards use the same `logo` field and local image renderer as app cards.
Sources, retrieval dates, pinned repository commits, image hashes and declared
licences are recorded in `assets/ai-icons/SOURCES.json`. The ticket explicitly
authorizes repository logos and owner avatars solely to identify their projects.
An undeclared image licence is recorded as such; the code licence is not assumed
to cover the logo or avatar. Generated initials are original work under this
repository's MIT OR Apache-2.0 licence.

Images are normalized to 64 × 64 optimized PNG. No remote request occurs while
rendering the catalog. Acquisition is a separate, explicit operation, without
GitHub API calls, retries or polling. Repository pages are used only to locate
README images and pin their commit; source files are never read.

Run `python3 tools/ai_icone.py install` to refresh the frontend copies, and
`python3 tools/ai_icone.py verify` to check catalog coverage, image size, hashes,
source ownership, commit pinning and matching frontend bytes. The normal
`export_tauri_proof.py` generator also copies and maps these images, using the
existing app-card, table-row and detail components. Acquisition requires
`python3 tools/ai_icone.py acquire --cache <directory inside worktree>` and is
never part of a build or test. A 0.5-second pause precedes each source request.
Each repository page is read once for metadata, then each needed image source
is attempted once; failed sources are recorded rather than retried.

Owner avatars are pinned by hash (#338): the avatar URL is not versioned, so a
fresh acquisition compares the downloaded bytes with the `source_sha256`
registered in `SOURCES.json`. When they differ, the run reports the id, keeps
the registered icon and its manifest entry, and stores nothing in the cache, so
the next run checks that avatar again. Pass `--accept-avatar-change` to replace
the registered icon with the newly downloaded avatar instead. When no download
succeeds, the registered icon is kept rather than degrading to generated
initials. `SOURCES.json` is rewritten once at the end, so an interrupted run
leaves the full baseline for the resume to compare against.

## Owner portraits (#338)

The visual review covered all 428 owner avatars in the 459-icon catalog at
`d1ff805f`. The [`owner_avatar_exclusions` inventory](../assets/ai-icons/SOURCES.json)
lists the affected card IDs and how each image appeared at 64 × 64 pixels.
It records 82 photographs, 27 illustrated human portraits, and 11 uncertain
images. The last group includes photo-like artwork and scenes in which the
person is hard to make out. The review did not determine anyone's identity.

Cards with these 120 avatars now use generated initials. The author credit
remains in the card text. The other 308 avatars (including marks, animals and
non-human mascots) are still eligible for display. The 30 project logos and one
previously generated icon are part of the same 459-icon catalog.

Acquisition still tries a pinned repository logo first. For an excluded card,
it skips the owner avatar and disregards cached or previously registered owner
avatars, including with `--accept-avatar-change`. If no project logo is
available, it generates initials. `verify` rejects a manifest that pairs an
excluded ID with an owner avatar. Review new or changed owner avatars before
committing them and add any new portrait to the same inventory.

The replacement uses the repository's original letter forms and the catalog
title; generated PNGs and their frontend copies are MIT OR Apache-2.0. The
icon payload went from 2,399,679 to 1,384,445 bytes, or 2,768,890 bytes with
the frontend copies.

## Browser checks

`node --test tools/tests/test_sezioni_ai.mjs` checks that every card image can be
decoded offline at 1440 and 900 pixels. To capture the app viewport on Linux,
run under Xvfb with `AI_ICONS_XVFB=1` and `AI_ICON_CAPTURE_DIR` set to a directory
inside the worktree; the test saves both PNGs and their accessibility trees.

When Chrome cannot open a local DevTools socket in the execution sandbox,
`AI_ICONS_PIPE=1` selects Chrome's supported CDP pipe transport. Test responses
are still produced by the same local HTTP fixture server and fulfilled through
CDP before the browser makes a connection. This does not change application
code or sandbox permissions. `TMPDIR=.cache-272/tmp` keeps Chrome's Unix socket
paths short; `XDG_CONFIG_HOME` and `XDG_CACHE_HOME` should point inside the
worktree as well. The screenshot run uses headed Chrome on Xvfb.

## Initial catalog (#272)

The initial #272 set contains 460 images: 30 pinned repository logos and 430
GitHub owner avatars, with no generated fallback required. The PNG payload is
2,406,873 bytes (2.30 MiB); including the identical frontend copies it is
4,813,746 bytes (4.59 MiB). The provenance JSON and verification screenshots are
additional documentation. Each source's retrieval and conversion result is in
the manifest; unavailable or unusable logos fall through to the owner avatar.

After merging main c6341d74, Hindsight uses its new hindsightai owner. Only
that entry was acquired again; the previous owner avatar and both local copies
were replaced, with the new source and retrieval time in the same manifest.
