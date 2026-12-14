"""Le categorie delle schede Repo si leggono da descrizione e argomenti GitHub (issue #680).

Ogni caso riporta descrizione e argomenti di GitHub letti il 14 dicembre 2026 e le categorie accettabili: un'etichetta che
descrive lo scopo del progetto. La categoria sbagliata che la regola «vince la prima parola che combacia» dava è nei
commenti. Il mutante `first_match` rimette quella regola e deve far fallire i casi."""
import re
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import schede_repo

TAXONOMY = list(schede_repo.taxa())

# (repository, descrizione, argomenti, categorie accettabili)
CASI_DELLA_ISSUE = (
    ("kejilion/sh", "KEJILION.SH 一款全功能的Linux管理脚本！An all-in-one Linux management script!",
     "automation backup bbr devops docker linux lnmp nginx redis script shell vps lemp ssh waf web ldnmp sh tools", {"sistema", "infra"}),  # backup
    ("rileytestut/Delta", "Delta is an all-in-one classic video game emulator for non-jailbroken iOS devices.", "", {"design"}),  # sistema
    ("browser-use/macos-harness", "The simplest, thinnest harness that gives an LLM complete freedom to control a Mac.",
     "accessibility agent automation cdp computer-use macos python", {"agenti"}),  # accessibilita
    ("KittyKatt/screenFetch", "Fetches system/theme information in terminal for Linux desktop screenshots.",
     "shell bash desktop information-retrieval", {"sistema"}),  # design
    ("nornir-automation/nornir", "Pluggable multi-threaded framework with inventory management to help operate collections of devices",
     "", {"sviluppo", "infra", "rete"}),  # ecommerce
    ("xcp-ng/xcp", "Entry point for issues and wiki. Also contains some scripts and sources.",
     "xcp-ng xapi xenserver xcp virtualization xen-cloud-platform virtualization-platform xen-source citrix", {"sistema", "infra"}),  # note
    ("aiekick/ImGuiFileDialog", "Full featured file Dialog for Dear ImGui",
     "imgui dialog filter-coloring pane dlg custom-pane macos linux multi-selection windows cross-platform filedialog free-library "
     "directory-chooser custom-filter bookmark filter-collections icons cimgui emscripten", {"sviluppo"}),  # note
    ("jamisonderek/flipper-zero-tutorials", "See README.md for link to Discord & YouTube. I will use this repository for my Flipper Zero projects & wiki.",
     "electronics flipper gpio subghz", {"didattica", "sistema"}),  # note
    ("Kosinkadink/ComfyUI-AnimateDiff-Evolved", "Improved AnimateDiff for ComfyUI and Advanced Sampling Support", "", {"video"}),  # foto
    ("PHP-FFMpeg/PHP-FFMpeg", "An object oriented PHP driver for FFMpeg binary", "", {"sviluppo", "video"}),  # sistema
    ("JuanBindez/pytubefix", "Python3 library for downloading YouTube Videos. ", "pytube youtube-downloader pytubefix", {"video", "sviluppo"}),
    ("AAndyProgram/SCrawler", "Media downloader from any sites, including Twitter, Reddit, Instagram, BlueSky, TikTok, Threads, Facebook, YouTube, Pinterest etc.",
     "reddit twitter crawler downloader pictures photo video media download image instagram manager youtube", {"video", "foto"}),
    ("o-gs/dji-firmware-tools", "Tools for handling firmwares of DJI products, with focus on quadcopters.",
     "firmware dji elf ambarella phantom inspire modding tools reverse-engineering mavic spark", {"re", "sistema"}),
    ("corna/me_cleaner", "Tool for partial deblobbing of Intel ME/TXE firmware images", "", {"sistema", "sic", "re"}),
    ("ilya-zlobintsev/LACT", "Linux GPU Configuration And Monitoring Tool", "amdgpu linux rust gpu hactoberfest nvidia", {"sistema", "infra"}),
)
# Schede del campione a mano del 14 dicembre 2026 (seme 680): categoria sbagliata che avevano nel feed.
CASI_DEL_CAMPIONE = (
    ("NVlabs/LongLive", "Agentic, Robotic, Transferable, Infra-native, Interactive Long Video Gen",
     "real-time infra long nvfp4 parallel video-generation robotics", {"video"}),  # sistema
    ("n00mkrad/flowframes", "Flowframes Windows GUI for video interpolation using DAIN (NCNN) or RIFE (CUDA/NCNN)",
     "video-interpolation pytorch ncnn dain rife gui", {"video"}),  # sistema
    ("Kav-K/GPTDiscord", "A robust, all-in-one GPT interface for Discord. ChatGPT-style conversations, image generation, AI-moderation, and more!",
     "artificial-intelligence asyncio gpt3 help-wanted openai openai-api python", {"agenti", "comm"}),  # foto
    ("Aider-AI/aider", "aider is AI pair programming in your terminal", "chatgpt cli command-line gpt-4 openai gpt-3 gpt-35-turbo", {"agenti", "sviluppo"}),  # dati
    ("vbauerster/mpb", "multi progress bar for Go cli applications", "go progress-bar terminal cli spinner actor", {"sviluppo"}),  # sistema
    ("Lambada10/SongSync", "Android app to download lyrics for songs in your music library.", "android-app jetpack-compose synced-lyrics kotlin-android lrc", {"video"}),  # sistema
    ("clusterzx/paperless-ai", "The next-gen AI DMS & Paperless-ngx companion. Auto-titles, tags, and files documents.", "ai automation paperless paperless-ngx ollama ocr", {"ufficio"}),  # infra
    ("microsoft/waza", "CLI for testing and evaluating AI agent workflows, custom agents, and skills with repeatable scenarios", "", {"agenti", "sviluppo"}),  # sistema
    ("KwaiMmu/KwaiMind", "KwaiMind, an image editing model for general-purpose and e-commerce editing.", "", {"foto"}),  # ecommerce
    ("piskelapp/piskel", "A simple web-based tool for Spriting and Pixel art.", "javascript pixel-art gif canvas spritesheet", {"design"}),  # sistema
    ("mssun/passforios", "Pass for iOS - an iOS client compatible with Pass command line application", "password-manager ios-app swift password-store pgp", {"sic"}),  # sistema
    ("igdmapps/igdm", "Desktop application for Instagram DMs", "electron-app electron instagram instagram-client desktop-app instagram-dm", {"comm"}),  # sistema
    ("Munter/subfont", "Command line tool to optimize your webfont loading. Aggressive subsetting based on your font use", "", {"sviluppo"}),  # sistema
    ("whyisdifficult/jiratui", "A Textual User Interface for interacting with Atlassian Jira from your shell", "cli developer-tool jira task-management python tui", {"progetti"}),  # sistema
    ("bootdotdev/bootdev", "CLI used to complete coding challenges and lessons on Boot.dev", "", {"didattica"}),  # sistema
    ("Gedsh/InviZible", "Android application for online privacy and security", "dnscrypt tor i2p internet-privacy android android-application", {"vpn", "sic"}),  # sistema
    ("hetznercloud/cli", "A command-line interface for Hetzner Cloud", "hetzner hetzner-cloud hcloud cli command-line command-line-tool", {"infra"}),  # sistema
    ("lektor/lektor", "The lektor static file content management system", "static-site-generator cms", {"sviluppo"}),  # ecommerce
    ("farhanashrafdev/90DaysOfCyberSecurity", "This repository contains a 90-day cybersecurity study plan, along with resources and materials", "cybersecurity ethical-hacking learn", {"didattica", "sic"}),
    ("nteract/semiotic", "React data visualization library for streaming, networks, and AI-assisted development", "nteract visualization d3 react data-visualization ai", {"sviluppo", "dati"}),
)
# Casi già giusti che devono restare giusti.
CASI_GIUSTI = (
    ("psf/requests", "A simple, yet elegant, HTTP library.", "python http forhumans requests python-requests client", {"sviluppo"}),
    ("kubernetes/kubernetes", "Production-Grade Container Scheduling and Management", "kubernetes go cncf containers", {"infra"}),
    ("ahmetoner/whisper-asr-webservice", "OpenAI Whisper ASR Webservice API", "automatic-speech-recognition speech-recognition speech-to-text openai-whisper docker asr", {"voce"}),
    ("AUTOMATIC1111/stable-diffusion-webui", "Stable Diffusion web UI", "deep-learning diffusion image-generation image2image img2img text2image", {"foto"}),
    ("tensorflow/tensorflow", "An Open Source Machine Learning Framework for Everyone", "machine-learning deep-learning tensorflow", {"dati"}),
    ("platers/obsidian-linter", "An Obsidian plugin that formats and styles your notes with a focus on configurability and extensibility.", "linter obsidian-plugin obsidian-md", {"note"}),
    ("Lightricks/LTX-Video", "Official repository for LTX-Video", "diffusion-models dit image-to-video image-to-video-generation text-to-video text-to-video-generation", {"video"}),
    ("cinnyapp/cinny", "Yet another matrix client", "matrix client reactjs matrix-org cinny cinnyapp", {"comm"}),
    ("sqlkata/querybuilder", "SQL query builder, written in c#, helps you build complex queries easily", "sql-query-builder sql-server postgresql mysql c-sharp database", {"dati", "sviluppo"}),
    ("influxdata/telegraf", "Agent for collecting, processing, aggregating, and writing metrics, logs, and other arbitrary data.", "telegraf monitoring time-series metrics golang influxdb json", {"infra"}),
    ("Radarr/Radarr", "Movie organizer/manager for usenet and torrent users.", "movies couchpotato nzb torrent movie usenet bittorrent", {"video", "rete"}),
    ("hexo-theme-solitude", "A beautiful, powerful, and efficient Hexo theme developed by everfu.", "hexo hexo-theme design heo simple pjax pwa", {"design", "sviluppo"}),
    ("Klipper3d/klipper", "Klipper is a 3d-printer firmware", "", {"sistema"}),
)


def first_match(description, topics, taxonomy):
    """Il mutante: la regola di prima, vince la regola citata prima nel testo (descrizione e argomenti insieme)."""
    text = " ".join([description, *topics])
    matches = []
    for pattern, category, what, who, *tier in taxonomy:
        fallback = bool(tier and tier[0])
        if match := pattern.search(description if fallback else text):
            matches.append((fallback, match.start(), category))
    return min(matches)[2] if matches else None


def category(description, topics):
    chosen = schede_repo.classify(description, topics, TAXONOMY)
    return chosen and chosen[0]


class CategorieTest(unittest.TestCase):
    cases = CASI_DELLA_ISSUE + CASI_DEL_CAMPIONE + CASI_GIUSTI

    def test_issue_cases_and_sample_cases_get_a_category_that_describes_them(self):
        for repo, description, topics, accepted in self.cases:
            with self.subTest(repo):
                self.assertIn(category(description, topics.split()), accepted)

    def test_the_old_first_match_rule_fails_these_cases(self):
        wrong = [repo for repo, description, topics, accepted in self.cases
                 if first_match(description, topics.split(), TAXONOMY) not in accepted]
        # Con le regole di oggi il mutante sbaglia ancora una parte dei casi (le regole nuove ne correggono alcuni anche con la vecchia scelta).
        self.assertGreaterEqual(len(wrong), 5)
        self.assertFalse({repo for repo, *_ in CASI_GIUSTI} & set(wrong) - {"Radarr/Radarr", "hexo-theme-solitude"})

    def test_a_topic_about_the_technology_does_not_outweigh_the_declared_purpose(self):
        stack = "docker docker-compose dockerfile docker-image kubernetes"
        self.assertEqual(category("Notes app with synced markdown editor", stack.split()), "note")

    def test_the_first_sentence_beats_features_listed_at_the_end(self):
        self.assertEqual(category("An AI chat bot for Discord with ChatGPT conversations, and image generation", ["openai"]), "agenti")

    def test_a_library_for_a_language_is_a_development_tool_even_if_it_names_another_domain(self):
        self.assertEqual(category("A PHP library for image processing", []), "sviluppo")
        self.assertEqual(category("Image processing app for macOS", []), "foto")

    def test_hyphenated_topics_match_rules_written_with_spaces(self):
        self.assertEqual(category("", ["text-to-video"]), "video")

    def test_a_language_model_is_not_enough_to_leave_a_card_without_a_category_rule(self):
        self.assertIsNone(category("Our team's lunch menu", []))


if __name__ == "__main__":
    unittest.main()
