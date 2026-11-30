"""Real CSV/XLSX and pixel transformations; no model or network execution."""

import io
import re
import unittest
import zipfile

from openpyxl import Workbook
from openpyxl.chart import BarChart, Reference
from openpyxl.worksheet._read_only import ReadOnlyWorksheet
from PIL import Image, PngImagePlugin

from mcp.documents import image_worker, worker


def xlsx(book):
    output = io.BytesIO()
    book.save(output)
    book.close()
    return output.getvalue()


class TableDocuments(unittest.TestCase):
    def test_attachment_inspection_keeps_csv_metadata_without_cell_contents(self):
        result = worker.transform(
            {
                "op": "inspect",
                "format": "csv",
                "source_hex": (
                    "ID,Description\r\n" + "00001,private fixture\r\n" * 1000
                )
                .encode()
                .hex(),
            }
        )
        self.assertEqual(
            result,
            {"format": "csv", "columns": ["ID", "Description"], "total_rows": 1000},
        )
        self.assertNotIn("private fixture", str(result))

    def test_xlsx_inspection_leaves_cover_and_data_sheet_selection_to_actor(self):
        book = Workbook()
        sheet = book.active
        if sheet is None:
            self.fail("fixture workbook has no active sheet")
        sheet.title = "Cover"
        sheet.append(["Not a rectangular data table"])
        sheet.append(["Other", "cover content"])
        book.create_sheet("Inventory").append(["ID", "Description"])
        data = xlsx(book)
        result = worker.transform(
            {"op": "inspect", "format": "xlsx", "source_hex": data.hex()}
        )
        self.assertEqual(
            result,
            {
                "format": "xlsx",
                "sheets": ["Cover", "Inventory"],
                "table_data_read": False,
            },
        )
        self.assertNotIn("cover content", str(result))
        self.assertEqual(
            worker.transform(
                {
                    "op": "read",
                    "format": "xlsx",
                    "source_hex": data.hex(),
                    "sheet": "Inventory",
                }
            )["rows"],
            [],
        )

    def test_internal_snapshot_imports_all_records_without_paging_or_model_rewrite(
        self,
    ):
        source = "ID,Description\n" + "00001,same item\n" * 1000
        result = worker.transform(
            {"op": "snapshot", "format": "csv", "source_hex": source.encode().hex()}
        )
        self.assertEqual(len(result["rows"]), 1000)
        self.assertEqual(result["rows"][999]["ID"], "00001")
        self.assertEqual(result["columns"], ["ID", "Description"])

    def test_thousand_csv_rows_keep_physical_identity_duplicates_and_leading_zeros(
        self,
    ):
        source = "ID,Description\n" + "00001,same item\n" * 1000
        result = worker.transform(
            {
                "op": "read",
                "format": "csv",
                "source_hex": source.encode().hex(),
                "offset": 990,
            }
        )
        self.assertEqual(result["total_rows"], 1000)
        self.assertEqual(
            result["rows"], [{"ID": "00001", "Description": "same item"}] * 10
        )
        self.assertEqual(result["source_rows"], list(range(992, 1002)))
        self.assertIsNone(result["next_offset"])

    def test_read_only_workbook_preserves_text_ids_and_returns_formula_as_text(self):
        book = Workbook()
        sheet = book.active
        self.assertIsNotNone(sheet)
        if sheet is None:
            self.fail("fixture workbook has no active sheet")
        sheet.append(["ID", "Description"])
        sheet.append(["00001", "=1+1"])
        sheet.append(["00002"])
        result = worker.transform(
            {"op": "read", "format": "xlsx", "source_hex": xlsx(book).hex()}
        )
        self.assertEqual(
            result["rows"],
            [
                {"ID": "00001", "Description": "=1+1"},
                {"ID": "00002", "Description": None},
            ],
        )

    def test_chart_sheet_is_rejected_explicitly(self):
        book = Workbook()
        sheet = book.active
        if sheet is None:
            self.fail("fixture workbook has no active sheet")
        sheet.append(["ID", "Value"])
        sheet.append(["00001", 1])
        chart = BarChart()
        chart.add_data(
            Reference(sheet, min_col=2, min_row=1, max_row=2), titles_from_data=True
        )
        book.create_chartsheet("chart").add_chart(chart)
        with self.assertRaisesRegex(TypeError, "data worksheet"):
            worker.transform(
                {
                    "op": "read",
                    "format": "xlsx",
                    "source_hex": xlsx(book).hex(),
                    "sheet": "chart",
                }
            )

    def test_inaccurate_worksheet_dimensions_cannot_hide_rows(self):
        book = Workbook()
        sheet = book.active
        if sheet is None:
            self.fail("fixture workbook has no active sheet")
        sheet.append(["ID", "Description"])
        sheet.append(["00001", "actual row"])
        rewritten = io.BytesIO()
        with (
            zipfile.ZipFile(io.BytesIO(xlsx(book))) as source,
            zipfile.ZipFile(rewritten, "w") as destination,
        ):
            for entry in source.infolist():
                data = source.read(entry)
                if entry.filename == "xl/worksheets/sheet1.xml":
                    data = re.sub(
                        rb'<dimension ref="[^"]+"', b'<dimension ref="A1:A1"', data
                    )
                destination.writestr(entry, data)
        result = worker.transform(
            {"op": "read", "format": "xlsx", "source_hex": rewritten.getvalue().hex()}
        )
        self.assertEqual(result["rows"], [{"ID": "00001", "Description": "actual row"}])

    def test_unsafe_and_malformed_xml_are_controlled_errors(self):
        for xml in (
            b'<!DOCTYPE test [<!ENTITY item "value">]><test>&item;</test>',
            b"<test>",
        ):
            archive = io.BytesIO()
            with zipfile.ZipFile(archive, "w") as output:
                output.writestr("xl/workbook.xml", xml)
            with self.assertRaisesRegex(ValueError, "unsafe or malformed"):
                worker.workbook(archive.getvalue())

    def test_xlsx_export_stores_formula_like_text_as_literal_strings(self):
        data, _ = worker.encode(["Text"], [["=1+1"], ["+command"], ["@name"]], "xlsx")
        book = worker.workbook(data)
        try:
            sheet = book.active
            if not isinstance(sheet, ReadOnlyWorksheet):
                self.fail("fixture workbook has no read-only data worksheet")
            rows = iter(sheet.rows)
            next(rows)
            for row in rows:
                self.assertEqual(row[0].data_type, "s")
        finally:
            book.close()

    def test_updates_distinguish_missing_values_from_explicit_null(self):
        result = worker.transform(
            {
                "op": "update_rows",
                "format": "csv",
                "source_hex": b"ID,Description\n00001,kept\n".hex(),
                "changes": [{"row": 0, "values": {"Description": None}}],
            }
        )
        self.assertEqual(
            bytes.fromhex(result["output_hex"]), b"ID,Description\n00001,\n"
        )

    def test_compressible_xlsx_output_still_has_a_logical_cell_byte_budget(self):
        with self.assertRaisesRegex(ValueError, "logical cell byte budget"):
            worker.encode(["Text"], [["x" * 4096]] * 2100, "xlsx")

    def test_invalid_columns_shape_and_page_are_rejected(self):
        for source in (b"ID,ID\n1,2\n", b"ID,Value\n1,2,3\n"):
            with self.assertRaises(ValueError):
                worker.transform(
                    {"op": "read", "format": "csv", "source_hex": source.hex()}
                )
        for options in ({"limit": True}, {"offset": -1}, {"columns": ["missing"]}):
            with self.assertRaises(ValueError):
                worker.transform(
                    {
                        "op": "read",
                        "format": "csv",
                        "source_hex": b"ID\n1\n".hex(),
                        **options,
                    }
                )


class PixelDocuments(unittest.TestCase):
    def source(self):
        source = Image.new("RGB", (3, 2), "blue")
        metadata = PngImagePlugin.PngInfo()
        metadata.add_text("private", "fixture metadata")
        buffer = io.BytesIO()
        source.save(buffer, format="PNG", pnginfo=metadata)
        return buffer.getvalue().hex()

    def test_crop_keeps_actual_pixels_and_strips_metadata(self):
        result = image_worker.transform(
            {
                "op": "crop",
                "source_hex": self.source(),
                "box": {"left": 1, "top": 0, "width": 2, "height": 2},
            }
        )
        with Image.open(io.BytesIO(bytes.fromhex(result["output_hex"]))) as crop:
            self.assertEqual(crop.size, (2, 2))
            self.assertEqual(crop.getpixel((0, 0)), (0, 0, 255, 255))
            self.assertNotIn("private", crop.info)
        self.assertFalse(result["semantic_identity_verified"])
        self.assertEqual(result["model_calls"], 0)

    def test_out_of_bounds_and_boolean_coordinates_are_rejected(self):
        for left in (-1, 3, True):
            with self.assertRaises(ValueError):
                image_worker.transform(
                    {
                        "op": "crop",
                        "source_hex": self.source(),
                        "box": {"left": left, "top": 0, "width": 1, "height": 1},
                    }
                )


class WorkerRejections(unittest.TestCase):
    @staticmethod
    def response(request):
        import json
        import subprocess
        import sys

        completed = subprocess.run(
            [sys.executable, "-I", worker.__file__],
            input=json.dumps(request),
            text=True,
            capture_output=True,
            check=True,
            timeout=5,
            env={"PATH": "/usr/bin:/bin", "PYTHONDONTWRITEBYTECODE": "1"},
        )
        return json.loads(completed.stdout)

    def test_csv_sheet_rejection_has_a_fixed_code_without_input_contents(self):
        response = self.response(
            {
                "op": "read",
                "format": "csv",
                "source_hex": b"ID,Description\n00001,private-cell-sentinel\n".hex(),
                "sheet": "private-sheet-sentinel",
            }
        )
        self.assertEqual(
            response,
            {
                "ok": False,
                "error": "invalid bounded table request, cell or workbook",
                "error_code": "csv_sheet_selector",
            },
        )
        self.assertNotIn("private-cell-sentinel", str(response))
        self.assertNotIn("private-sheet-sentinel", str(response))

    def test_other_invalid_csv_requests_keep_the_existing_generic_response(self):
        response = self.response(
            {
                "op": "read",
                "format": "csv",
                "source_hex": b"ID\n00001,private-cell-sentinel\n".hex(),
            }
        )
        self.assertEqual(
            response,
            {"ok": False, "error": "invalid bounded table request, cell or workbook"},
        )
        self.assertNotIn("private-cell-sentinel", str(response))
