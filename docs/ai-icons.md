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
