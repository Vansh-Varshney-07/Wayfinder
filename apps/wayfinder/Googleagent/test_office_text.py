import io
import unittest
import zipfile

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

    def test_unsupported_packages(self):
        for data in [
            {"word/document.xml": "<!DOCTYPE x><x/>"},
            {"word/document.xml": "<body/>", "word/vbaProject.bin": "macro"},
            {"word/document.xml": "x" * 8_000_001},
        ]:
            with self.assertRaises(PreviewError):
                extract(package(data), "docx")
