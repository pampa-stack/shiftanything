"""Read the CC0 MetaInfo shipped in a Flathub commit, using OSTree archive objects."""

from hashlib import sha256
import re
from xml.etree import ElementTree
import zlib

REPO = "https://dl.flathub.org/repo"
XML_LANG = "{http://www.w3.org/XML/1998/namespace}lang"
HASH = re.compile(r"[0-9a-f]{64}")
MAX_XML = 2 * 1024 * 1024


def object_url(key, suffix):
    if not HASH.fullmatch(key):
        raise ValueError("hash OSTree non valido")
    return f"{REPO}/objects/{key[:2]}/{key[2:]}.{suffix}"


def read_object(read, key, suffix):
    raw = read(object_url(key, suffix))
    if not isinstance(raw, bytes) or sha256(raw).hexdigest() != key:
        raise ValueError("oggetto OSTree non letto o con hash diverso")
    return raw


# GVariant 1.0, sections 2.5.3 and 2.5.4. This reader only needs the framing
# offsets for the commit and dirtree shapes used by the OSTree archive.
def offset_width(length):
    return next(size for size in (1, 2, 4, 8) if length < 1 << (8 * size))


def offset(raw, position, width):
    return int.from_bytes(raw[position:position + width], "little")


def root_tree(raw):
    # Commit (a{sv}aya(say)sstayay): the root tree and its metadata are the
    # last two children, each a 32-byte checksum. Six tuple offsets follow.
    width = offset_width(len(raw))
    end = len(raw) - 6 * width
    if end < 64 or offset(raw, end, width) != end - 32:
        raise ValueError("commit OSTree non valido")
    return raw[end - 64:end - 32].hex()


def directory_entries(raw, checksums):
    if not raw:
        return {}
    width = offset_width(len(raw))
    end = offset(raw, len(raw) - width, width)
    if not 0 < end < len(raw) or (len(raw) - end) % width:
        raise ValueError("array dirtree OSTree non valido")
    entries, start = {}, 0
    for frame in range(end, len(raw), width):
        stop = offset(raw, frame, width)
        if not start < stop <= end:
            raise ValueError("offset di una voce dirtree OSTree non valido")
        item = raw[start:stop]
        item_width = offset_width(len(item))
        payload_end = len(item) - checksums * item_width
        name_end = offset(item, len(item) - item_width, item_width)
        if (name_end < 2 or name_end + 32 * checksums != payload_end
                or item[name_end - 1] != 0
                or checksums == 2 and offset(item, payload_end, item_width) != name_end + 32):
            raise ValueError("voce dirtree OSTree non valida")
        name = item[:name_end - 1].decode("utf-8")
        entries[name] = item[name_end:name_end + 32].hex()
        start = stop
    return entries


def files_and_dirs(read, key):
    # Dirtree (a(say)a(sayay)): file and directory arrays followed by the
    # offset of the end of the file array. All children here are byte-aligned.
    raw = read_object(read, key, "dirtree")
    width = offset_width(len(raw))
    end = len(raw) - width
    split = offset(raw, end, width)
    if not 0 <= split <= end:
        raise ValueError("dirtree OSTree non valido")
    return directory_entries(raw[:split], 1), directory_entries(raw[split:end], 2)


def app_metadata(read, commit, app, summary):
    """Require the catalog summary and the app ID to match the distributed MetaInfo."""
    root = root_tree(read_object(read, commit, "commit"))
    _, dirs = files_and_dirs(read, root)
    _, dirs = files_and_dirs(read, dirs["files"])
    _, dirs = files_and_dirs(read, dirs["share"])
    for directory in ("metainfo", "appdata"):
        if directory not in dirs:
            continue
        files, _ = files_and_dirs(read, dirs[directory])
        for filename in (f"{app}.metainfo.xml", f"{app}.appdata.xml"):
            if filename not in files:
                continue
            url = object_url(files[filename], "filez")
            raw = read(url)
            if not isinstance(raw, bytes) or len(raw) < 8:
                continue
            offset = 8 + int.from_bytes(raw[:4], "big")
            decoder = zlib.decompressobj(wbits=-15)
            xml = decoder.decompress(raw[offset:], MAX_XML + 1)
            if len(xml) > MAX_XML or not decoder.eof:
                continue
            document = ElementTree.fromstring(xml)
            summaries = {item.get(XML_LANG, ""): item.text for item in document.findall("summary")}
            if (document.tag == "component" and document.findtext("id") == app
                    and document.findtext("metadata_license") == "CC0-1.0"
                    and summary and summary == summaries.get("")):
                return {"license": "CC0-1.0", "summary": summary, "it": summaries.get("it"),
                        "commit": commit, "metainfo": url, "sha256": sha256(xml).hexdigest()}
    return {}


def evidence(read, commit, app, summary):
    try:
        return app_metadata(read, commit, app, summary)
    except (ValueError, KeyError, ElementTree.ParseError, zlib.error):
        return {}
