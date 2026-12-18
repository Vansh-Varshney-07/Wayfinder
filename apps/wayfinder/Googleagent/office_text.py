"""Local OOXML text preview. No filesystem extraction, macros or linked resources."""
import base64
from io import BytesIO
import json
import re
import sys
import xml.etree.ElementTree as ET
from zipfile import ZipFile, ZIP_DEFLATED, ZIP_STORED
from artifacts import word_document
from web_source import saved_page


class PreviewError(ValueError):
    pass


def xml(archive, path):
    raw = archive.read(path)
    if b"\0" in raw or b"<!DOCTYPE" in raw or b"<!ENTITY" in raw:
        raise PreviewError("Unsupported XML encoding or document declarations.")
    return ET.fromstring(raw.decode("utf-8-sig"))


def text_runs(node):
    controls = {"tab": "\t", "br": "\n", "cr": "\n"}
    parts = []
    for run in node.iter():
        tag = run.tag.split("}")[-1]
        if tag == "t":
            parts.append(run.text or "")
        elif tag in controls and not any(k.split("}")[-1] == "pos" for k in run.attrib):
            parts.append(controls[tag])
    return "".join(parts)


def numbered_parts(archive, pattern):
    matches = [(int(m[1]), name) for name in archive.namelist()
               if (m := re.fullmatch(pattern, name))]
    if not matches or len(matches) > 100:
        raise PreviewError("Expected 1–100 slides or worksheets.")
    return sorted(matches)


def ordered_parts(archive, slides=False):
    if slides:
        root, manifest, selector = "ppt", "presentation.xml", "{*}sldIdLst/{*}sldId"
        pattern = r"ppt/slides/slide(\d+)\.xml"
    else:
        root, manifest, selector = "xl", "workbook.xml", "{*}sheets/{*}sheet"
        pattern = r"xl/worksheets/sheet(\d+)\.xml"
    available = {path: number for number, path in numbered_parts(archive, pattern)}
    index = f"{root}/{manifest}"
    if index not in archive.namelist():
        for path, number in available.items():
            yield number, path, ""
        return
    rels = f"{root}/_rels/{manifest}.rels"
    if rels not in archive.namelist():
        raise PreviewError("Missing Office relationships.")
    targets = {}
    for rel in xml(archive, rels).findall("{*}Relationship"):
        key = rel.get("Id")
        if not key or key in targets:
            raise PreviewError("Invalid Office relationship ID.")
        target = rel.get("Target", "")
        path = target[1:] if target.startswith("/") else f"{root}/{target}"
        targets[key] = path if rel.get("TargetMode", "Internal") == "Internal" else None
    for entry in xml(archive, index).findall(selector):
        if entry.get("state", "visible") != "visible":
            continue
        ids = [v for k, v in entry.items() if k.endswith("}id")]
        path = targets.get(ids[0]) if len(ids) == 1 else None
        if path not in available:
            raise PreviewError("Missing, external or duplicate Office part.")
        yield available.pop(path), path, entry.get("name", "")


def spreadsheet(archive):
    strings = []
    if "xl/sharedStrings.xml" in archive.namelist():
        strings = [text_runs(item) for item in xml(archive, "xl/sharedStrings.xml").findall("{*}si")]
    for number, path, name in ordered_parts(archive):
        heading = f"### Worksheet part {number}" + (f" — {name}" if name else "")
        rows = xml(archive, path).iterfind(".//{*}sheetData/{*}row")
        for cell in (c for row in rows if row.get("hidden") not in ("1", "true")
                     for c in row.iterfind("{*}c")):
            value = cell.findtext("{*}v", "")
            if cell.find("{*}f") is not None:
                value = "[Formula omitted]"
            elif cell.get("t") == "s":
                index = int(value)
                if not 0 <= index < len(strings):
                    raise PreviewError("Invalid spreadsheet text reference.")
                value = strings[index]
            elif cell.get("t") == "inlineStr":
                value = text_runs(cell)
            if value:
                if heading:
                    yield heading
                    heading = None
                yield f"{cell.get('r', '?')}: {value}"


def table_preview(data, fmt):
    import csv
    try:
        text = data.decode("utf-8-sig")
        if "\0" in text:
            raise PreviewError("Binary table content is unsupported.")
        rows = csv.reader(text.splitlines(keepends=True),
                          delimiter="," if fmt == "csv" else "\t", strict=True)
        result = []
        size = 0
        for number, row in enumerate(rows, 1):
            if number > 10000 or len(row) > 256:
                raise PreviewError("Table exceeds 10,000 rows or 256 columns.")
            line = f"Row {number} " + json.dumps(row, ensure_ascii=False)
            size += len(line) + 1
            if size > 300000:
                raise PreviewError("Table exceeds the review limit.")
            result.append(line)
        if not result:
            raise PreviewError("Empty table.")
        return "\n".join(result)
    except (UnicodeError, csv.Error) as error:
        raise PreviewError("Choose a valid UTF-8 table with quoted fields.") from error


def extract(data, fmt):
    if fmt in ("csv", "tsv"):
        if len(data) > 1_000_000:
            raise PreviewError("Table exceeds 1 MB.")
        return table_preview(data, fmt)
    if fmt in ("htm", "html"):
        try:
            return saved_page(data)
        except ValueError as error:
            raise PreviewError("Choose a saved UTF-8 webpage with readable text.") from error
    if len(data) > 1_000_000:
        raise PreviewError("Office file exceeds 1 MB.")
    with ZipFile(BytesIO(data)) as archive:
        entries = archive.infolist()
        if (len(entries) > 1000 or len(set(archive.namelist())) != len(entries)
                or sum(entry.file_size for entry in entries) > 8_000_000
                or any(entry.flag_bits & 1 or entry.compress_type not in (ZIP_STORED, ZIP_DEFLATED)
                       or entry.filename.lower().endswith("vbaproject.bin") for entry in entries)):
            raise PreviewError("Encrypted, macro-enabled or oversized Office package.")
        if "[Content_Types].xml" not in archive.namelist():
            raise PreviewError("Missing Office document metadata.")
        lines = []
        length = 0

        def append(line):
            nonlocal length
            length += len(line) + 1
            if length > 300_000:
                raise PreviewError("Office text exceeds the review limit.")
            lines.append(line)

        if fmt == "docx":
            for paragraph in xml(archive, "word/document.xml").iterfind(".//{*}p"):
                append(text_runs(paragraph))
        elif fmt == "pptx":
            for number, path, _ in ordered_parts(archive, slides=True):
                slide = xml(archive, path)
                if slide.get("show") in ("0", "false"):
                    continue
                append(f"### Slide part {number}")
                for paragraph in slide.iterfind(".//{*}p"):
                    append(text_runs(paragraph))
        elif fmt == "xlsx":
            for line in spreadsheet(archive):
                append(line)
        else:
            raise PreviewError("Unsupported document type.")
        if not any(line.strip() and (fmt != "pptx" or not re.fullmatch(r"### Slide part \d+", line)) for line in lines):
            raise PreviewError("No readable Office text.")
        return "\n".join(lines).strip()


def word_copy(text):
    if not text.strip() or len(text.encode("utf-8")) > 90_000 or text.count("\n") > 5000:
        raise PreviewError("Word exports need 1–90,000 bytes of text and up to 5,001 lines.")
    normalized = text.replace("\r\n", "\n").replace("\r", "\n")
    raw = word_document(normalized)
    if extract(raw, "docx") != normalized.strip():
        raise PreviewError("The Word document failed text verification.")
    return raw


def main():
    try:
        request = json.loads(sys.stdin.buffer.read(1_340_000))
        if request["operation"] == "word_copy":
            result = {"bytes": list(word_copy(request["text"]))}
        else:
            data = base64.b64decode(request["encoded"], validate=True)
            result = {"text": extract(data, request["format"])}
    except PreviewError as error:
        result = {"error": str(error)}
    except Exception:
        result = {"error": "Could not read this Office file. Check its format and contents."}
    raw = json.dumps({"version": 1, **result}, ensure_ascii=False).encode("utf-8")
    if len(raw) > 510_000:
        raw = b'{"version":1,"error":"Office text exceeds the review limit."}'
    sys.stdout.buffer.write(raw)


if __name__ == "__main__":
    main()
