"""Render agent-authored JSON pages. Contains no task content or model calls."""

import hashlib
import json
import math
import re
import sys
import tempfile
import textwrap
from pathlib import Path


def number(value, lower=0, upper=516):
    if (
        isinstance(value, bool)
        or not isinstance(value, (int, float))
        or not math.isfinite(value)
        or not lower <= value <= upper
    ):
        raise ValueError(f"drawing number must be finite and within {lower}..{upper}")
    return value


def text(value, limit):
    if not isinstance(value, str) or len(value) > limit:
        raise ValueError(f"text must be a string up to {limit} characters")
    # The built-in PDF font uses WinAnsi; fail rather than silently lose glyphs.
    value.encode("cp1252")
    return value


def color(value):
    if value is not None and (
        not isinstance(value, str) or not re.fullmatch(r"#[0-9a-fA-F]{6}", value)
    ):
        raise ValueError("colors must be #RRGGBB or null")
    return value


def validate(spec):
    if not isinstance(spec, dict) or set(spec) - {"title", "pages"}:
        raise ValueError("document requires title and pages, with no extra fields")
    text(spec.get("title"), 160)
    pages = spec.get("pages")
    if not isinstance(pages, list) or not 1 <= len(pages) <= 100:
        raise ValueError("pages must contain 1..100 authored pages")
    for page in pages:
        if not isinstance(page, dict) or set(page) - {"title", "text", "drawing"}:
            raise ValueError(
                "page fields: title, text (paragraph strings), drawing (shape objects)"
            )
        text(page.get("title"), 100)
        paragraphs = page.get("text", [])
        if not isinstance(paragraphs, list) or len(paragraphs) > 20:
            raise ValueError("text must be an array of at most 20 paragraph strings")
        lines = sum(
            max(1, len(textwrap.wrap(text(p, 2000), 88))) + 1 for p in paragraphs
        )
        shapes = page.get("drawing", [])
        if not isinstance(shapes, list) or len(shapes) > 2000:
            raise ValueError("drawing must be an array of at most 2000 shapes")
        if lines > (19 if shapes else 43):
            raise ValueError("page text would overflow; split it into another page")
        for shape in shapes:
            validate_shape(shape)
    return spec


def normalize_legacy_page_spec(spec):
    """Adapt the original single-page authoring shape to the current schema.

    Early local agents emitted ``{"page": {"title", "description", "steps",
    "materials"}}`` before the renderer's document contract was exposed to
    them.  A later prompt used ``step_number`` and ``notes`` instead of
    ``id``/``materials`` and added bounded per-step/source metadata. Preserve
    either authored spelling as paragraphs, but only accept the narrow legacy
    field set and types; all other shapes continue through the strict
    validator unchanged.
    """
    if (
        isinstance(spec, dict)
        and set(spec) == {"title", "pages"}
        and isinstance(spec.get("title"), str)
        and isinstance(spec.get("pages"), list)
    ):
        normalized_pages = []
        for entry in spec["pages"]:
            if (
                isinstance(entry, dict)
                and {"description", "steps"}.issubset(entry)
                and set(entry)
                <= {"page_id", "description", "steps", "uncertainty_note"}
                and isinstance(entry.get("description"), str)
                and isinstance(entry.get("steps"), list)
                and all(isinstance(step, str) for step in entry["steps"])
                and (
                    entry.get("page_id") is None
                    or (
                        isinstance(entry.get("page_id"), str)
                        and len(entry["page_id"]) <= 100
                    )
                    or (
                        isinstance(entry.get("page_id"), int)
                        and not isinstance(entry.get("page_id"), bool)
                    )
                )
                and (
                    entry.get("uncertainty_note") is None
                    or isinstance(entry.get("uncertainty_note"), str)
                )
            ):
                paragraphs = [entry["description"], *entry["steps"]]
                if entry.get("uncertainty_note"):
                    paragraphs.append("Uncertainty: " + entry["uncertainty_note"])
                page_id = entry.get("page_id")
                page_title = (
                    f"Page {page_id}"
                    if isinstance(page_id, int) and not isinstance(page_id, bool)
                    else page_id or spec["title"]
                )
                normalized_pages.append(
                    {
                        "title": page_title,
                        "text": paragraphs,
                        "drawing": [],
                    }
                )
                continue
            if not isinstance(entry, dict) or set(entry) != {"page"}:
                return spec, False
            normalized, changed = normalize_legacy_page_spec(entry)
            if not changed or not isinstance(normalized, dict):
                return spec, False
            pages = normalized.get("pages")
            if not isinstance(pages, list):
                return spec, False
            normalized_pages.extend(pages)
        if not normalized_pages:
            return spec, False
        return {"title": spec["title"], "pages": normalized_pages}, True
    if (
        isinstance(spec, dict)
        and "page" not in spec
        and {
            "page_id",
            "title",
            "description",
            "steps",
            "image_reference",
            "uncertainty_note",
        }.issuperset(spec)
        and {"title", "description", "steps"}.issubset(spec)
    ):
        page_id = spec.get("page_id")
        title = spec.get("title")
        description = spec.get("description")
        steps = spec.get("steps")
        image_reference = spec.get("image_reference")
        uncertainty = spec.get("uncertainty_note")
        if (
            (page_id is not None and not isinstance(page_id, str))
            or not isinstance(title, str)
            or not isinstance(description, str)
            or not isinstance(steps, list)
            or (image_reference is not None and not isinstance(image_reference, str))
            or (uncertainty is not None and not isinstance(uncertainty, str))
            or any(
                not isinstance(step, dict)
                or set(step) - {"id", "step_number", "description", "visual_reference"}
                or not isinstance(step.get("id", step.get("step_number")), int)
                or isinstance(step.get("id", step.get("step_number")), bool)
                or not isinstance(step.get("description"), str)
                or (
                    step.get("visual_reference") is not None
                    and not isinstance(step.get("visual_reference"), str)
                )
                for step in steps
            )
        ):
            return spec, False
        paragraphs = [description]
        if image_reference:
            paragraphs.append("Reference image: " + image_reference)
        paragraphs.extend(
            (
                f"Step {step.get('id', step.get('step_number'))}: {step['description']}"
                + (
                    f" (Reference: {step['visual_reference']})"
                    if step.get("visual_reference")
                    else ""
                )
            )
            for step in steps
        )
        if uncertainty:
            paragraphs.append("Uncertainty: " + uncertainty)
        return {
            "title": title,
            "pages": [{"title": title, "text": paragraphs, "drawing": []}],
        }, True
    if (
        isinstance(spec, dict)
        and "page" not in spec
        and {
            "title",
            "description",
            "steps",
        }.issubset(spec)
        and set(spec)
        <= {
            "page_id",
            "title",
            "description",
            "elements",
            "steps",
            "uncertainty",
        }
    ):
        # Some local workers emit the page fields at the document root and
        # include element colors/structured step numbers. Reuse the checked
        # page adapter below instead of weakening the strict current schema.
        flat_page = {key: value for key, value in spec.items() if key != "page_id"}
        normalized, changed = normalize_legacy_page_spec({"page": flat_page})
        if changed:
            return normalized, True
        return spec, False
    if not isinstance(spec, dict) or set(spec) != {"page"}:
        return spec, False
    page = spec.get("page")
    if not isinstance(page, dict) or set(page) - {
        "title",
        "description",
        "steps",
        "materials",
        "elements",
        "instructions",
        "notes",
        "estimated_time",
        "uncertainty",
        "dimensions",
        "lego_instruction_notes",
    }:
        return spec, False
    title = page.get("title")
    description = page.get("description")
    steps = page.get("steps", [])
    materials = page.get("materials", [])
    elements = page.get("elements", [])
    instructions = page.get("instructions", [])
    notes = page.get("notes")
    estimated_time = page.get("estimated_time")
    uncertainty = page.get("uncertainty")
    dimensions = page.get("dimensions")
    lego_instruction_notes = page.get("lego_instruction_notes")
    if (
        not isinstance(title, str)
        or not isinstance(description, str)
        or not isinstance(steps, list)
        or not isinstance(materials, list)
        or not isinstance(elements, list)
        or not isinstance(instructions, list)
        or (notes is not None and not isinstance(notes, str))
        or (estimated_time is not None and not isinstance(estimated_time, str))
        or (uncertainty is not None and not isinstance(uncertainty, str))
        or (
            dimensions is not None
            and (
                not isinstance(dimensions, dict)
                or set(dimensions) - {"width", "height", "aspect_ratio"}
                or any(not isinstance(value, str) for value in dimensions.values())
            )
        )
        or (
            lego_instruction_notes is not None
            and (
                not isinstance(lego_instruction_notes, dict)
                or set(lego_instruction_notes) - {"notes"}
                or not isinstance(lego_instruction_notes.get("notes"), str)
            )
        )
        or any(
            not isinstance(step, dict)
            or set(step) - {"id", "step_number", "description", "visual_reference"}
            or not isinstance(step.get("id", step.get("step_number")), int)
            or isinstance(step.get("id", step.get("step_number")), bool)
            or not isinstance(step.get("description"), str)
            or (
                step.get("visual_reference") is not None
                and not isinstance(step.get("visual_reference"), str)
            )
            for step in steps
        )
        or any(not isinstance(material, str) for material in materials)
        or any(
            not isinstance(element, dict)
            or set(element) - {"id", "type", "description", "color"}
            or not isinstance(element.get("id"), str)
            or not isinstance(element.get("type"), str)
            or not isinstance(element.get("description"), str)
            or (
                element.get("color") is not None
                and not isinstance(element.get("color"), str)
            )
            for element in elements
        )
        or any(not isinstance(instruction, str) for instruction in instructions)
    ):
        return spec, False
    paragraphs = [description]
    paragraphs.extend(
        (
            f"Step {step.get('id', step.get('step_number'))}: {step['description']}"
            + (
                f" (Reference: {step['visual_reference']})"
                if step.get("visual_reference")
                else ""
            )
        )
        for step in steps
    )
    if materials:
        paragraphs.append("Materials: " + ", ".join(materials))
    paragraphs.extend(
        f"Element {element['id']}: {element['type']}"
        + (f" ({element['color']})" if element.get("color") else "")
        + f" — {element['description']}"
        for element in elements
    )
    paragraphs.extend(instructions)
    if notes:
        paragraphs.append(notes)
    if estimated_time:
        paragraphs.append("Estimated time: " + estimated_time)
    if uncertainty:
        paragraphs.append("Uncertainty: " + uncertainty)
    if dimensions:
        paragraphs.append(
            "Dimensions: "
            + "; ".join(f"{key}: {dimensions[key]}" for key in sorted(dimensions))
        )
    if lego_instruction_notes and lego_instruction_notes.get("notes"):
        paragraphs.append("LEGO instruction notes: " + lego_instruction_notes["notes"])
    return {
        "title": title,
        "pages": [{"title": title, "text": paragraphs, "drawing": []}],
    }, True


def validate_shape(shape):
    fields = {
        "rect": {"x", "y", "width", "height"},
        "ellipse": {"x", "y", "width", "height"},
        "line": {"x", "y", "x2", "y2"},
        "polygon": {"points"},
        "label": {"x", "y", "text", "size"},
    }
    if not isinstance(shape, dict) or shape.get("kind") not in fields:
        raise ValueError("shape kind must be rect, ellipse, line, polygon, or label")
    kind = shape["kind"]
    if set(shape) - (fields[kind] | {"kind", "fill", "stroke", "line_width"}):
        raise ValueError("unknown drawing field")
    color(shape.get("fill"))
    color(shape.get("stroke", "#263238"))
    number(shape.get("line_width", 1), 0, 10)
    if kind == "polygon":
        points = shape.get("points")
        if not isinstance(points, list) or not 3 <= len(points) <= 80:
            raise ValueError("polygon requires 3..80 [x,y] points")
        for point in points:
            if not isinstance(point, list) or len(point) != 2:
                raise ValueError("polygon point requires [x,y]")
            number(point[0])
            number(point[1], 0, 360)
        return
    x, y = number(shape.get("x")), number(shape.get("y"), 0, 360)
    if kind in {"rect", "ellipse"}:
        width, height = number(shape.get("width")), number(shape.get("height"), 0, 360)
        if x + width > 516 or y + height > 360:
            raise ValueError("shape extends beyond the 516 x 360 drawing area")
    elif kind == "line":
        number(shape.get("x2"))
        number(shape.get("y2"), 0, 360)
    else:
        text(shape.get("text"), 200)
        number(shape.get("size", 10), 6, 24)


def render(source, output):
    import reportlab.lib.colors
    import reportlab.pdfgen.canvas
    from reportlab.pdfbase.pdfmetrics import stringWidth

    source, output = Path(source), Path(output)
    if (
        source.is_symlink()
        or output.is_symlink()
        or source.suffix != ".json"
        or output.suffix != ".pdf"
    ):
        raise ValueError(
            "source must be a JSON file and output a PDF, without symlinks"
        )
    raw = source.read_bytes()
    if len(raw) > 2_000_000:
        raise ValueError("page specification exceeds 2 MB")
    spec, normalized_legacy_page = normalize_legacy_page_spec(json.loads(raw))
    spec = validate(spec)
    output.parent.mkdir(parents=True, exist_ok=True)
    staged = None
    try:
        with tempfile.NamedTemporaryFile(
            dir=output.parent, suffix=".pdf", delete=False
        ) as handle:
            staged = Path(handle.name)
        canvas = reportlab.pdfgen.canvas.Canvas(
            str(staged), pagesize=(612, 792), pageCompression=1
        )
        canvas.setTitle(spec["title"])
        for index, page in enumerate(spec["pages"], 1):
            canvas.setFont("Helvetica-Bold", 18)
            if stringWidth(page["title"], "Helvetica-Bold", 18) > 516:
                raise ValueError("page title exceeds the available width; shorten it")
            canvas.drawString(48, 738, page["title"])
            canvas.setFont("Helvetica", 11)
            y = 706
            for paragraph in page.get("text", []):
                for line in textwrap.wrap(paragraph, 88) or [""]:
                    if stringWidth(line, "Helvetica", 11) > 516:
                        raise ValueError("text line exceeds the page width; shorten it")
                    canvas.drawString(48, y, line)
                    y -= 14
                y -= 14
            canvas.saveState()
            canvas.translate(48, 70)
            for shape in page.get("drawing", []):
                fill, stroke = shape.get("fill"), shape.get("stroke", "#263238")
                if fill:
                    canvas.setFillColor(reportlab.lib.colors.HexColor(fill))
                if stroke:
                    canvas.setStrokeColor(reportlab.lib.colors.HexColor(stroke))
                canvas.setLineWidth(shape.get("line_width", 1))
                kind = shape["kind"]
                if kind == "rect":
                    canvas.rect(
                        shape["x"],
                        shape["y"],
                        shape["width"],
                        shape["height"],
                        stroke=bool(stroke),
                        fill=bool(fill),
                    )
                elif kind == "ellipse":
                    canvas.ellipse(
                        shape["x"],
                        shape["y"],
                        shape["x"] + shape["width"],
                        shape["y"] + shape["height"],
                        stroke=bool(stroke),
                        fill=bool(fill),
                    )
                elif kind == "line":
                    canvas.line(shape["x"], shape["y"], shape["x2"], shape["y2"])
                elif kind == "polygon":
                    path = canvas.beginPath()
                    path.moveTo(*shape["points"][0])
                    for point in shape["points"][1:]:
                        path.lineTo(*point)
                    path.close()
                    canvas.drawPath(path, stroke=bool(stroke), fill=bool(fill))
                else:
                    size = shape.get("size", 10)
                    if (
                        shape["x"] + stringWidth(shape["text"], "Helvetica", size) > 516
                        or shape["y"] + size > 360
                    ):
                        raise ValueError(
                            "drawing label extends beyond the drawing area"
                        )
                    canvas.setFillColor(
                        reportlab.lib.colors.HexColor(fill or stroke or "#263238")
                    )
                    canvas.setFont("Helvetica", size)
                    canvas.drawString(shape["x"], shape["y"], shape["text"])
            canvas.restoreState()
            canvas.setFont("Helvetica", 9)
            canvas.setFillColor(reportlab.lib.colors.HexColor("#546e7a"))
            canvas.drawRightString(564, 36, f"{index} / {len(spec['pages'])}")
            canvas.showPage()
        canvas.save()
        staged.replace(output)
    finally:
        if staged is not None and staged.exists():
            staged.unlink()
    return {
        "sha256": hashlib.sha256(output.read_bytes()).hexdigest(),
        "source_sha256": hashlib.sha256(raw).hexdigest(),
        "page_count": len(spec["pages"]),
        "bytes": output.stat().st_size,
        "quality_verified": False,
        "normalized_legacy_page": normalized_legacy_page,
        "next": "pdf_inspect, then image_review; authoring is not independent QA",
    }


def main():
    try:
        request = json.load(sys.stdin)
        print(json.dumps(render(request["source"], request["output"])))
    except Exception as error:
        print(json.dumps({"error": str(error)}))
        raise SystemExit(1) from error


if __name__ == "__main__":
    main()
