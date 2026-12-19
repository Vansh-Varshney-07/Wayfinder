"""Stage output for the trusted host to publish to the Artifacts library."""

from io import BytesIO
from xml.etree import ElementTree as XML
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo


WORD_NS = "http://schemas.openxmlformats.org/wordprocessingml/2006/main"
XML.register_namespace("w", WORD_NS)


def word_document(text):
    """Preserve source text and add Word outline levels for Markdown headings."""
    # XML 1.0 excludes some control characters even when the text is escaped.
    def xml_character(char):
        code = ord(char)
        return char in "\t\n\r" or 32 <= code <= 0xD7FF or 0xE000 <= code <= 0xFFFD or 0x10000 <= code <= 0x10FFFF

    document = XML.Element(f"{{{WORD_NS}}}document")
    body = XML.SubElement(document, f"{{{WORD_NS}}}body")
    fenced = None
    for line in text.replace("\r\n", "\n").replace("\r", "\n").split("\n"):
        paragraph = XML.SubElement(body, f"{{{WORD_NS}}}p")
        stripped = line.lstrip(" ")
        if fenced:
            if stripped.startswith(fenced) and not stripped[len(fenced):].strip(fenced[0] + " \t"):
                fenced = None
        elif stripped.startswith(("```", "~~~")):
            fenced = stripped[:len(stripped) - len(stripped.lstrip(stripped[0]))]
        level = len(line) - len(line.lstrip("#"))
        heading = not fenced and 1 <= level <= 6 and line[level:].startswith(" ") and line[level:].strip()
        if heading:
            properties = XML.SubElement(paragraph, f"{{{WORD_NS}}}pPr")
            XML.SubElement(properties, f"{{{WORD_NS}}}keepNext")
            XML.SubElement(properties, f"{{{WORD_NS}}}outlineLvl", {f"{{{WORD_NS}}}val": str(level - 1)})
        run = XML.SubElement(paragraph, f"{{{WORD_NS}}}r")
        if heading:
            style = XML.SubElement(run, f"{{{WORD_NS}}}rPr")
            XML.SubElement(style, f"{{{WORD_NS}}}b")
            XML.SubElement(style, f"{{{WORD_NS}}}sz", {f"{{{WORD_NS}}}val": str(36 - 2 * level)})
        for index, segment in enumerate(line.split("\t")):
            if index:
                XML.SubElement(run, f"{{{WORD_NS}}}tab")
            if segment:
                node = XML.SubElement(run, f"{{{WORD_NS}}}t", {"{http://www.w3.org/XML/1998/namespace}space": "preserve"})
                node.text = "".join(char if xml_character(char) else "\ufffd" for char in segment)

    output = BytesIO()
    parts = {
        "[Content_Types].xml": """<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
</Types>""",
        "_rels/.rels": """<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
</Relationships>""",
        "word/document.xml": XML.tostring(document, encoding="utf-8", xml_declaration=True),
    }
    with ZipFile(output, "w") as package:
        for name, content in parts.items():
            package.writestr(ZipInfo(name), content, compress_type=ZIP_DEFLATED)
    return output.getvalue()


def timestamp(milliseconds):
    seconds = milliseconds // 1_000
    return f"{seconds // 3_600:02}:{seconds // 60 % 60:02}:{seconds % 60:02}"


def citation_text(evidence):
    return ", ".join(timestamp(source["start_ms"]) for source in evidence)


def staged_files(job, result):
    """Return filename, media type, and bytes without writing to disk."""
    transcript = "\n".join(
        f'{timestamp(segment["start_ms"])} {segment["speaker"] or "Unknown speaker"}: {segment["text"]}'
        for segment in job["segments"]
    )
    notes = [job["title"], "", result["summary"], "", "Decisions"]
    notes.extend(f'{item["text"]} [{citation_text(item["evidence"])}]' for item in result["decisions"])
    notes.extend(("", "Action items"))
    for task in result["tasks"]:
        owner = task["owner"] or "Owner to confirm"
        deadline = task["due_date"] or "Date to confirm"
        notes.append(f'{task["text"]} | {owner} | {deadline} [{citation_text(task["evidence"])}]')
        if task["clarification"]:
            notes.append(f'  {task["clarification"]}')

    yield "transcript.txt", "text/plain", transcript.encode("utf-8")
    yield "meeting-notes.txt", "text/plain", "\n".join(notes).encode("utf-8")
    for index, follow_up in enumerate(result["follow_ups"], 1):
        if follow_up["kind"] == "document":
            document = f'{follow_up["title"]}\n\n{follow_up["body"]}\n\nSources: {citation_text(follow_up["evidence"])}'
            yield (
                f"document-draft-{index}.docx",
                "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
                word_document(document),
            )
