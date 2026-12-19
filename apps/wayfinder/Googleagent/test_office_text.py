import io
import unittest
import zipfile
import xml.etree.ElementTree as ET

from office_text import extract, PreviewError, word_copy


def package(parts):
    stream = io.BytesIO()
    with zipfile.ZipFile(stream, "w", zipfile.ZIP_DEFLATED) as archive:
        archive.writestr("[Content_Types].xml", "<Types/>")
        for path, content in parts.items():
            archive.writestr(path, content)
    return stream.getvalue()


class OfficeTextTests(unittest.TestCase):
    def test_table_review(self):
        self.assertEqual(extract(b'a,"b,c"\n=1,002', 'csv'),
                         'Row 1 ["a", "b,c"]\nRow 2 ["=1", "002"]')
        self.assertEqual(extract(b'a\tb', 'tsv'), 'Row 1 ["a", "b"]')
        for data in [b'"unterminated', b'\xff', b'\x00', b',' * 256, b'a\n' * 10001]:
            with self.assertRaises(PreviewError):
                extract(data, 'csv')

    def test_word_round_trip(self):
        text = "# Summary\n\nA & B < C · 東京"
        self.assertEqual(extract(word_copy(text), "docx"), text)
        with self.assertRaises(PreviewError):
            word_copy(" " * 2)

    def test_word_outline_and_tabs_preserve_source(self):
        source = "# Report\n## Details\nA\t\t東京\n~~~python\n# comment\n~~~\n### End\n#tag"
        exported = word_copy(source)
        self.assertEqual(extract(exported, "docx"), source)
        with zipfile.ZipFile(io.BytesIO(exported)) as archive:
            root = ET.fromstring(archive.read("word/document.xml"))
        levels = root.findall(".//{*}outlineLvl")
        self.assertEqual([next(iter(node.attrib.values())) for node in levels], ["0", "1", "2"])
        self.assertEqual(len(root.findall(".//{*}tab")), 2)

    def test_saved_page_skips_active_content(self):
        page = b'<link rel="canonical" href="https://example.org/story?private=1"><script>bad()</script><p>Safe &amp; local</p>'
        self.assertEqual(extract(page, "html"), "Declared URL (unverified): https://example.org/story\n\nSafe & local")

    def test_document_runs_and_slide_parts(self):
        paragraph = '<p xmlns="urn:fixture"><r><t>One </t><t>two</t></r></p>'
        data = package({"word/document.xml": f"<body>{paragraph}</body>"})
        self.assertEqual(extract(data, "docx"), "One two")
        slides = package({f"ppt/slides/slide{i}.xml": f"<slide>{paragraph}</slide>" for i in (10, 2)})
        self.assertEqual(extract(slides, "pptx"), "### Slide part 2\nOne two\n### Slide part 10\nOne two")

    def test_cell_references_and_formulas(self):
        data = package({
            "xl/sharedStrings.xml": "<sst><si><t>Shared</t></si></sst>",
            "xl/worksheets/sheet1.xml": '<worksheet><sheetData><row><c r="A1" t="s"><v>0</v></c>'
                '<c r="B1"><f>SUM(C1)</f><v>13</v></c></row></sheetData></worksheet>',
        })
        self.assertEqual(extract(data, "xlsx"), "### Worksheet part 1\nA1: Shared\nB1: [Formula omitted]")

    def test_word_controls(self):
        body = '<p><t>A</t><tab/><t>B</t><br/><t>C</t><cr/><t>D</t></p>'
        self.assertEqual(extract(package({"word/document.xml": f"<body>{body}</body>"}), "docx"),
                         "A\tB\nC\nD")

    def test_workbook_metadata(self):
        parts = {
            "xl/workbook.xml": '<workbook xmlns:r="urn:rel"><sheets><sheet r:id="a" name="Costs"/>'
                '<sheet state="veryHidden" r:id="b"/></sheets></workbook>',
            "xl/_rels/workbook.xml.rels": '<Relationships><Relationship Id="a" Target="/xl/worksheets/sheet2.xml"/>'
                '<Relationship Id="b" Target="worksheets/sheet1.xml"/></Relationships>',
            "xl/worksheets/sheet1.xml": "<invalid",
            "xl/worksheets/sheet2.xml": '<worksheet><sheetData><row hidden="1"><c><v>99</v></c></row>'
                '<row><c r="A2"><v>12</v></c></row></sheetData></worksheet>',
        }
        self.assertEqual(extract(package(parts), "xlsx"), "### Worksheet part 2 — Costs\nA2: 12")

    def test_slide_order_and_relationship_validation(self):
        rels = "ppt/_rels/presentation.xml.rels"
        parts = {
            "ppt/presentation.xml": '<presentation xmlns:r="urn:rel"><sldIdLst>'
                '<sldId id="1" r:id="b"/><sldId r:id="c"/><sldId r:id="a"/></sldIdLst></presentation>',
            rels: "<Relationships>" + "".join(
                f'<Relationship Id="{key}" Target="slides/slide{i}.xml"/>'
                for i, key in enumerate("abc", 1)) + "</Relationships>",
            "ppt/slides/slide1.xml": "<slide><p><t>Last</t></p></slide>",
            "ppt/slides/slide2.xml": "<slide><p><t>First</t></p></slide>",
            "ppt/slides/slide3.xml": '<slide show="0"><p><t>Hidden</t></p></slide>',
        }
        self.assertEqual(extract(package(parts), "pptx"), "### Slide part 2\nFirst\n### Slide part 1\nLast")
        for target in ('TargetMode="External" Target="slides/slide2.xml"', 'Target="slides/slide1.xml"',
                       'Target="slides/slide4.xml"'):
            broken = parts[rels].replace('Target="slides/slide2.xml"', target)
            with self.assertRaises(PreviewError):
                extract(package({**parts, rels: broken}), "pptx")

    def test_unsupported_packages(self):
        for data in [
            {"word/document.xml": "<!DOCTYPE x><x/>"},
            {"word/document.xml": "<body/>", "word/vbaProject.bin": "macro"},
            {"word/document.xml": "x" * 8_000_001},
        ]:
            with self.assertRaises(PreviewError):
                extract(package(data), "docx")
