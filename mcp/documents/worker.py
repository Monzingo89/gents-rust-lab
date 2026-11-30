"""Bounded deterministic CSV/XLSX byte transformations; no paths or inference.

The trusted host owns confinement, source hashes, process isolation and atomic
publication. This worker receives only bytes/typed options on stdin.
"""

from __future__ import annotations

import csv
import datetime
import io
import json
import math
import resource
import sys
import zipfile
from collections.abc import Sequence
from typing import TypeAlias

Scalar: TypeAlias = str | int | float | bool | None
MAX_BYTES = 8 * 1024 * 1024
MAX_ROWS = 10000
MAX_COLUMNS = 64


class CsvSheetSelectorError(ValueError):
    """A fixed rejection code may cross the worker boundary; input text may not."""


def scalar(value: object) -> Scalar:
    if value is None or isinstance(value, (bool, int)):
        return value
    if isinstance(value, float) and math.isfinite(value):
        return value
    if isinstance(value, str) and len(value) <= 4096:
        return value
    if isinstance(value, (datetime.datetime, datetime.date, datetime.time)):
        return value.isoformat()
    raise ValueError("unsupported or oversized table cell")


def headers(values: list[object]) -> list[str]:
    if not 1 <= len(values) <= MAX_COLUMNS or any(
        not isinstance(value, str) or not value.strip() or len(value) > 200
        for value in values
    ):
        raise ValueError("table requires bounded nonempty text column names")
    names = [str(value) for value in values]
    if len(set(names)) != len(names):
        raise ValueError("duplicate column names are ambiguous")
    return names


def workbook(data: bytes):
    # Validate the archive before allocating workbook objects.
    from xml.etree.ElementTree import ParseError

    from defusedxml import ElementTree
    from defusedxml.common import DefusedXmlException

    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        entries = archive.infolist()
        names = [entry.filename for entry in entries]
        if (
            not 1 <= len(entries) <= 2048
            or len(names) != len(set(names))
            or sum(entry.file_size for entry in entries) > 64 * 1024 * 1024
            or any(".." in name.split("/") or name.startswith("/") for name in names)
            or any(
                "vbaproject" in name.lower() or "externallinks/" in name.lower()
                for name in names
            )
            or any(entry.flag_bits & 1 for entry in entries)
        ):
            raise ValueError("unsupported workbook archive or expansion budget")
        for entry in entries:
            if entry.filename.endswith((".xml", ".rels")):
                try:
                    ElementTree.fromstring(archive.read(entry), forbid_dtd=True)
                except (DefusedXmlException, ParseError) as error:
                    raise ValueError("unsafe or malformed workbook XML") from error
    # openpyxl selects its defusedxml parser when installed; do not fall back.
    import openpyxl
    from openpyxl.xml import DEFUSEDXML

    if not DEFUSEDXML:
        raise ValueError("safe XML parser unavailable")
    return openpyxl.load_workbook(
        io.BytesIO(data), read_only=True, data_only=False, keep_links=False
    )


def decode(data: bytes, format: str, sheet: str | None):
    if not data or len(data) > MAX_BYTES:
        raise ValueError("table input exceeds byte budget")
    if format == "csv":
        if sheet is not None:
            raise CsvSheetSelectorError("CSV has no sheet selector")
        csv.field_size_limit(8192)
        table = csv.reader(
            io.StringIO(data.decode("utf-8-sig"), newline=""), strict=True
        )
        try:
            columns = headers(list(next(table)))
        except StopIteration as error:
            raise ValueError("table header is missing") from error
        rows: list[list[Scalar]] = []
        for values in table:
            if len(rows) >= MAX_ROWS or (values and len(values) != len(columns)):
                raise ValueError("table row shape/count exceeds bounds")
            rows.append(
                [scalar(value) for value in values] if values else [""] * len(columns)
            )
        return (
            columns,
            rows,
            None,
            ["CSV cells are text; leading zeros and duplicate rows are preserved"],
        )
    if format != "xlsx":
        raise ValueError("only UTF-8 CSV and macro-free XLSX are supported")
    from openpyxl.worksheet._read_only import ReadOnlyWorksheet

    book = workbook(data)
    try:
        if not book.sheetnames:
            raise ValueError("workbook has no worksheets")
        chosen = sheet or book.sheetnames[0]
        if chosen not in book.sheetnames:
            raise ValueError("selected sheet does not exist")
        selected = book[chosen]
        if not isinstance(selected, ReadOnlyWorksheet):
            raise TypeError("selected sheet must be a data worksheet")
        if (selected.max_row or 0) > MAX_ROWS + 1 or (
            selected.max_column or 0
        ) > MAX_COLUMNS:
            raise ValueError("worksheet used range exceeds row/column bounds")
        # Worksheet dimension metadata can understate the real used range.
        # Scan the actual cells and bound every row instead of silently dropping it.
        selected.reset_dimensions()
        worksheet_values = iter(selected.values)
        try:
            columns = headers(list(next(worksheet_values)))
        except StopIteration as error:
            raise ValueError("worksheet header is missing") from error
        rows = []
        for row in worksheet_values:
            if len(rows) >= MAX_ROWS or len(row) > len(columns):
                raise ValueError("actual worksheet row shape/count exceeds bounds")
            rows.append(
                [scalar(value) for value in row] + [None] * (len(columns) - len(row))
            )
        return (
            columns,
            rows,
            chosen,
            [
                "Formulas are returned as unexecuted text; derived outputs are data tables, not layout-preserving workbook edits",
                "Cells are raw values; display-only numeric formatting is not applied",
            ],
        )
    finally:
        book.close()


def encode(
    columns: list[str], rows: list[list[Scalar]], format: str
) -> tuple[bytes, list[str]]:
    records: list[Sequence[Scalar]] = [columns, *rows]
    logical_bytes = 0
    for record in records:
        for value in record:
            logical_bytes += len(str(value).encode("utf-8"))
            if logical_bytes > MAX_BYTES:
                raise ValueError("table output exceeds logical cell byte budget")
    if format == "csv":
        output = io.StringIO(newline="")
        writer = csv.writer(output, lineterminator="\n")
        escaped = 0
        for values in records:
            safe = []
            for value in values:
                text = "" if value is None else str(value)
                if isinstance(value, str) and text.lstrip().startswith(
                    ("=", "+", "-", "@", "\t", "\r")
                ):
                    text = "'" + text
                    escaped += 1
                safe.append(text)
            writer.writerow(safe)
        data = output.getvalue().encode("utf-8")
        notes = [
            f"CSV export protected {escaped} formula-like text cells with an apostrophe"
        ]
    elif format == "xlsx":
        from openpyxl import Workbook

        book = Workbook()
        selected = book.active
        if selected is None:
            raise ValueError("workbook has no active sheet")
        for values in records:
            selected.append(list(values))
        # New exports must not convert untrusted text into executable formulas.
        for row in selected:
            for cell in row:
                if isinstance(cell.value, str):
                    cell.data_type = "s"
        buffer = io.BytesIO()
        book.save(buffer)
        book.close()
        data, notes = (
            buffer.getvalue(),
            ["All text cells are exported as literal strings, never formulas"],
        )
    else:
        raise ValueError("unsupported output format")
    if len(data) > MAX_BYTES:
        raise ValueError("table output exceeds byte budget")
    return data, notes


def transform(request: dict) -> dict:
    op, format = request.get("op"), request.get("format")
    if not isinstance(format, str) or format not in {"csv", "xlsx"}:
        raise ValueError("table format must be csv or xlsx")
    if op not in {
        "read",
        "inspect",
        "snapshot",
        "create",
        "update_rows",
        "delete_rows",
    }:
        raise ValueError("unsupported table operation")
    if op == "inspect" and format == "xlsx":
        data = bytes.fromhex(request["source_hex"])
        if not data or len(data) > MAX_BYTES:
            raise ValueError("table input exceeds byte budget")
        book = workbook(data)
        try:
            names = book.sheetnames
            if not 1 <= len(names) <= 64 or any(len(name) > 200 for name in names):
                raise ValueError("workbook sheet metadata exceeds bounds")
            # Inspect only the archive and sheet names. A cover sheet need not
            # be a table; the approved actor selects the actual data worksheet.
            return {"format": format, "sheets": names, "table_data_read": False}
        finally:
            book.close()
    if op == "create":
        columns = headers(request.get("columns", []))
        items = request.get("rows", [])
        if not isinstance(items, list) or len(items) > MAX_ROWS:
            raise ValueError("bounded rows required")
        rows = []
        for item in items:
            if not isinstance(item, dict) or set(item) - set(columns):
                raise ValueError("row contains unknown columns")
            rows.append([scalar(item.get(name)) for name in columns])
        selected, notes = None, []
    else:
        columns, rows, selected, notes = decode(
            bytes.fromhex(request["source_hex"]), format, request.get("sheet")
        )
    if op == "inspect":
        return {"format": format, "columns": columns, "total_rows": len(rows)}
    if op == "snapshot":
        # Internal host import: the native batch tool, not model JSON, selects
        # this operation. Public table_document schemas expose only paged reads.
        records = [dict(zip(columns, row, strict=True)) for row in rows]
        result = {
            "columns": columns,
            "rows": records,
            "sheet": selected,
            "notes": notes,
        }
        if len(json.dumps(result, ensure_ascii=True).encode()) > MAX_BYTES:
            raise ValueError("inventory snapshot exceeds byte budget")
        if any(
            len(json.dumps(record, ensure_ascii=True).encode()) > 12000
            for record in records
        ):
            raise ValueError("one inventory row exceeds the packet budget")
        return result
    if op == "read":
        offset, limit = request.get("offset", 0), request.get("limit", 32)
        if (
            type(offset) is not int
            or not 0 <= offset <= len(rows)
            or type(limit) is not int
            or not 1 <= limit <= 64
        ):
            raise ValueError("invalid page offset or limit")
        chosen = request.get("columns", columns)
        if (
            not isinstance(chosen, list)
            or not chosen
            or len(set(chosen)) != len(chosen)
            or any(name not in columns for name in chosen)
        ):
            raise ValueError("invalid selected columns")
        positions = [columns.index(name) for name in chosen]
        output: list[dict[str, Scalar]] = []
        for row in rows[offset : offset + limit]:
            item = dict(
                zip(chosen, (row[position] for position in positions), strict=True)
            )
            if len(json.dumps([*output, item], ensure_ascii=True).encode()) > 12000:
                break
            output.append(item)
        if offset < len(rows) and not output:
            raise ValueError("one row exceeds the packet budget; select fewer columns")
        end = offset + len(output)
        return {
            "columns": chosen,
            "rows": output,
            "offset": offset,
            "next_offset": end if end < len(rows) else None,
            "total_rows": len(rows),
            "sheet": selected,
            "source_rows": list(range(offset + 2, end + 2)),
            "notes": notes,
        }
    if op == "update_rows":
        changes = request.get("changes", [])
        if not isinstance(changes, list) or not 1 <= len(changes) <= 64:
            raise ValueError("provide 1..64 row changes")
        seen = set()
        for change in changes:
            index, values = change["row"], change["values"]
            if (
                type(index) is not int
                or not 0 <= index < len(rows)
                or index in seen
                or not isinstance(values, dict)
                or not values
                or set(values) - set(columns)
            ):
                raise ValueError("invalid or duplicate row change")
            seen.add(index)
            for name, value in values.items():
                rows[index][columns.index(name)] = scalar(value)
    if op == "delete_rows":
        indices = request.get("indices", [])
        if (
            not isinstance(indices, list)
            or not 1 <= len(indices) <= 64
            or any(
                type(index) is not int or not 0 <= index < len(rows)
                for index in indices
            )
            or len(set(indices)) != len(indices)
        ):
            raise ValueError("invalid or duplicate row deletion")
        removed = set(indices)
        rows = [row for index, row in enumerate(rows) if index not in removed]
    output_format = request.get("output_format", format)
    if not isinstance(output_format, str):
        raise TypeError("table output format must be text")
    data, export_notes = encode(columns, rows, output_format)
    return {
        "output_hex": data.hex(),
        "total_rows": len(rows),
        "columns": columns,
        "notes": notes + export_notes,
        "source_unchanged": True,
        "layout_preserved": False,
    }


if __name__ == "__main__":
    resource.setrlimit(resource.RLIMIT_CPU, (10, 10))
    resource.setrlimit(resource.RLIMIT_NOFILE, (64, 64))
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
    resource.setrlimit(resource.RLIMIT_FSIZE, (64 * 1024 * 1024, 64 * 1024 * 1024))
    try:
        raw = sys.stdin.buffer.read(18 * 1024 * 1024 + 1)
        if len(raw) > 18 * 1024 * 1024:
            raise ValueError("document request exceeds byte budget")
        result = transform(json.loads(raw))
        print(
            json.dumps(
                {"ok": True, "result": result}, ensure_ascii=True, allow_nan=False
            )
        )
    except (
        ValueError,
        KeyError,
        TypeError,
        OSError,
        csv.Error,
        zipfile.BadZipFile,
    ) as error:
        failure = {
            "ok": False,
            "error": "invalid bounded table request, cell or workbook",
        }
        if isinstance(error, CsvSheetSelectorError):
            failure["error_code"] = "csv_sheet_selector"
        print(json.dumps(failure))
