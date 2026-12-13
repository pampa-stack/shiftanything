"""Read the Developer ID team declared by an embedded Mach-O CMS signature.

Mach-O File Format Reference: mach_header, fat_header and fat_arch.
Apple TN3126: LC_CODE_SIGNATURE, CodeDirectory and CMS.
OpenSSL cms(1): detached content verification and signer extraction.
"""

import re
import struct
import tempfile
from pathlib import Path

MAX_BLOB = 8 * 1024**2
THIN = {
    b"\xce\xfa\xed\xfe": ("<", 28), b"\xcf\xfa\xed\xfe": ("<", 32),
    b"\xfe\xed\xfa\xce": (">", 28), b"\xfe\xed\xfa\xcf": (">", 32),
}
FAT = {
    b"\xca\xfe\xba\xbe": (">", "IIIII"), b"\xca\xfe\xba\xbf": (">", "IIQQII"),
    b"\xbe\xba\xfe\xca": ("<", "IIIII"), b"\xbf\xba\xfe\xca": ("<", "IIQQII"),
}


def read_at(stream, offset, length, end):
    if offset < 0 or not 0 <= length <= MAX_BLOB or offset + length > end:
        raise ValueError("invalid Mach-O region")
    stream.seek(offset)
    data = stream.read(length)
    if len(data) != length:
        raise ValueError("truncated Mach-O")
    return data


def slices(stream, end):
    magic = read_at(stream, 0, 4, end)
    if magic not in FAT:
        return [(0, end)]
    order, fields = FAT[magic]
    layout = struct.Struct(order + fields)
    count, = struct.unpack(order + "I", read_at(stream, 4, 4, end))
    if not 0 < count <= 32:
        raise ValueError("invalid Mach-O slice count")
    table = read_at(stream, 8, count * layout.size, end)
    regions = sorted((offset, offset + size) for _, _, offset, size, *_ in layout.iter_unpack(table))
    previous = 8 + len(table)
    for start, stop in regions:
        if not previous <= start < stop <= end:
            raise ValueError("invalid Mach-O slice")
        previous = stop
    return regions


def embedded_signature(stream, start, end):
    order, header_size = THIN[read_at(stream, start, 4, end)]
    count, length = struct.unpack(order + "II", read_at(stream, start + 16, 8, end))
    commands = read_at(stream, start + header_size, length, end)
    cursor = 0
    signature = None
    for _ in range(count):
        command, size = struct.unpack_from(order + "II", commands, cursor)
        if size < 8 or cursor + size > length:
            raise ValueError("invalid Mach-O load command")
        if command == 0x1D:
            if size != 16 or signature is not None:
                raise ValueError("invalid LC_CODE_SIGNATURE")
            offset, length_signature = struct.unpack_from(order + "II", commands, cursor + 8)
            if offset < header_size + length:
                raise ValueError("overlapping LC_CODE_SIGNATURE")
            signature = read_at(stream, start + offset, length_signature, end)
        cursor += size
    if cursor != length or signature is None:
        raise ValueError("missing code signature")
    return signature


def signature_parts(signature):
    magic, length, count = struct.unpack_from(">III", signature)
    table_end = 12 + count * 8
    if magic != 0xFADE0CC0 or not table_end <= length <= len(signature):
        raise ValueError("invalid code signature SuperBlob")
    slots = {}
    for kind, offset in struct.iter_unpack(">II", signature[12:table_end]):
        if kind in (0, 0x10000):
            if kind in slots or not table_end <= offset <= length - 8:
                raise ValueError("invalid code signature slot")
            magic, size = struct.unpack_from(">II", signature, offset)
            expected = 0xFADE0C02 if kind == 0 else 0xFADE0B01
            if magic != expected or not 8 < size <= length - offset:
                raise ValueError("invalid code signature blob")
            slots[kind] = signature[offset:offset + size]
    return slots[0], slots[0x10000][8:]


def signer_team(directory, cms, scratch, sandbox):
    version, = struct.unpack_from(">I", directory, 8)
    offset, = struct.unpack_from(">I", directory, 48)
    if version < 0x20200 or not 52 <= offset < len(directory):
        return None
    match = re.match(rb"([A-Z0-9]{10})\x00", directory[offset:offset + 11])
    if not match:
        return None
    team = match[1].decode("ascii")
    (scratch / "directory").write_bytes(directory)
    (scratch / "signature").write_bytes(cms)
    # Verify the CMS-to-CodeDirectory binding and select the actual signer.
    # Certificate trust and the validity of the app itself are checked on macOS.
    output = scratch / "output"
    output.mkdir(exist_ok=True)
    signer = output / "signer.pem"
    signer.unlink(missing_ok=True)
    code, _ = sandbox(
        ["openssl", "cms", "-verify", "-binary", "-inform", "DER", "-in", "/input/signature",
         "-content", "/input/directory", "-noverify", "-out", "/dev/null", "-signer", "/output/signer.pem"],
        scratch, output,
    )
    if code or not signer.is_file() or signer.stat().st_size > MAX_BLOB:
        return None
    pem = signer.read_text(encoding="ascii")
    certs = re.findall(r"-----BEGIN CERTIFICATE-----\n.*?-----END CERTIFICATE-----\n", pem, re.S)
    if len(certs) != 1:
        return None
    cert = scratch / "signer.pem"
    cert.write_text(certs[0], encoding="ascii")
    code, details = sandbox(
        ["openssl", "x509", "-in", "/input", "-noout", "-subject", "-nameopt", "sep_multiline", "-text"], cert,
    )
    subject = details.split("Certificate:", 1)[0]
    ous = re.findall(r"^\s*OU\s*=\s*(.*?)\s*$", subject, re.M)
    developer_id = re.search(r"^\s+1\.2\.840\.113635\.100\.6\.1\.13:", details, re.M)
    return team if not code and ous == [team] and developer_id else None


def read_team(executable, sandbox):
    """Return one team only when every slice agrees on its CMS signer."""
    try:
        # Keep parser inputs away from any archive-controlled path.
        with executable.open("rb") as stream, tempfile.TemporaryDirectory() as temp:
            end = stream.seek(0, 2)
            teams = {signer_team(*signature_parts(embedded_signature(stream, start, stop)), Path(temp), sandbox)
                     for start, stop in slices(stream, end)}
        return teams.pop() if len(teams) == 1 else None
    except (KeyError, ValueError, struct.error):
        return None
