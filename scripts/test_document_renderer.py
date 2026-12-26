import json
import os
import shutil
import tempfile
import unittest
import uuid
from pathlib import Path

import _bootstrap  # noqa: F401 - resolve first-party packages for direct commands

from extensions import document_renderer


class DocumentRendererTests(unittest.TestCase):
    def spec(self):
        return {
            "title": "Renderer fixture",
            "pages": [
                {
                    "title": "Generic diagram fixture",
                    "text": ["A rectangle, ellipse and label exercise rendering only."],
                    "drawing": [
                        {
                            "kind": "rect",
                            "x": 50,
                            "y": 40,
                            "width": 160,
                            "height": 80,
                            "fill": "#e0f2f1",
                        },
                        {
                            "kind": "ellipse",
                            "x": 280,
                            "y": 40,
                            "width": 80,
                            "height": 80,
                        },
                        {"kind": "label", "x": 50, "y": 150, "text": "Generic shapes"},
                    ],
                }
            ],
        }

    def test_real_pdf_parses_and_renders_without_domain_content(self):
        from pypdf import PdfReader

        from extensions import pdf_tools

        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            source, output = root / "fixture.json", root / "fixture.pdf"
            source.write_text(json.dumps(self.spec()))
            receipt = document_renderer.render(source, output)
            self.assertFalse(receipt["quality_verified"])
            self.assertEqual(receipt["page_count"], 1)
            self.assertIn("Generic shapes", PdfReader(output).pages[0].extract_text())
            inspection = pdf_tools.inspect(output, root / "renders", 1, 1)
            self.assertTrue(inspection["rendered"])
            self.assertEqual(receipt["sha256"], inspection["sha256"])

    def test_bad_geometry_and_executable_fields_are_rejected(self):
        for shape in [
            {"kind": "rect", "x": 500, "y": 0, "width": 100, "height": 20},
            {"kind": "line", "x": float("nan"), "y": 0, "x2": 20, "y2": 20},
            {"kind": "label", "x": 0, "y": 0, "text": "example", "exec": "anything"},
            {"kind": "polygon", "points": [[0, 0], [1, 1]]},
        ]:
            spec = self.spec()
            spec["pages"][0]["drawing"] = [shape]
            with self.assertRaises(ValueError):
                document_renderer.validate(spec)

    def test_legacy_single_page_authoring_shape_is_normalized_without_inventing_content(
        self,
    ):
        legacy = {
            "page": {
                "title": "Legacy egg guide",
                "description": "A compact egg build.",
                "steps": [{"id": 1, "description": "Place the base."}],
                "materials": ["2x2 brick"],
            }
        }
        normalized, changed = document_renderer.normalize_legacy_page_spec(legacy)
        self.assertTrue(changed)
        self.assertEqual(normalized["title"], "Legacy egg guide")
        self.assertEqual(
            normalized["pages"][0]["text"],
            [
                "A compact egg build.",
                "Step 1: Place the base.",
                "Materials: 2x2 brick",
            ],
        )
        self.assertEqual(normalized["pages"][0]["drawing"], [])
        document_renderer.validate(normalized)

    def test_unknown_legacy_fields_are_not_normalized(self):
        legacy = {"page": {"title": "Legacy", "description": "x", "exec": "no"}}
        normalized, changed = document_renderer.normalize_legacy_page_spec(legacy)
        self.assertFalse(changed)
        with self.assertRaises(ValueError):
            document_renderer.validate(normalized)

    def test_legacy_step_metadata_is_preserved_as_bounded_text(self):
        legacy = {
            "page": {
                "title": "Legacy egg guide",
                "description": "A compact egg build.",
                "steps": [
                    {
                        "step_number": 1,
                        "description": "Place the base.",
                        "visual_reference": "Egg.jpeg",
                    }
                ],
                "estimated_time": "15 minutes",
                "uncertainty": "Texture is approximate.",
            }
        }
        normalized, changed = document_renderer.normalize_legacy_page_spec(legacy)
        self.assertTrue(changed)
        self.assertEqual(
            normalized["pages"][0]["text"],
            [
                "A compact egg build.",
                "Step 1: Place the base. (Reference: Egg.jpeg)",
                "Estimated time: 15 minutes",
                "Uncertainty: Texture is approximate.",
            ],
        )
        document_renderer.validate(normalized)

    def test_flat_legacy_page_shape_is_normalized_without_using_image_paths(self):
        legacy = {
            "page_id": "egg_instruction_001",
            "title": "LEGO Fried Egg Instruction",
            "description": "A step-by-step guide to building a fried egg using LEGO bricks.",
            "image_reference": "Egg.jpeg",
            "steps": [
                {"step_number": 1, "description": "Place the base."},
                {
                    "step_number": 2,
                    "description": "Add the yolk.",
                    "visual_reference": "Egg.jpeg",
                },
            ],
            "uncertainty_note": "Part identity is approximate.",
        }
        normalized, changed = document_renderer.normalize_legacy_page_spec(legacy)
        self.assertTrue(changed)
        self.assertEqual(normalized["title"], legacy["title"])
        self.assertEqual(
            normalized["pages"][0]["text"],
            [
                legacy["description"],
                "Reference image: Egg.jpeg",
                "Step 1: Place the base.",
                "Step 2: Add the yolk. (Reference: Egg.jpeg)",
                "Uncertainty: Part identity is approximate.",
            ],
        )
        document_renderer.validate(normalized)

    def test_legacy_elements_and_instructions_are_preserved_as_paragraphs(self):
        legacy = {
            "page": {
                "title": "Egg build",
                "description": "A LEGO-compatible interpretation.",
                "elements": [
                    {
                        "id": "yolk",
                        "type": "yellow stud",
                        "description": "Center element.",
                    }
                ],
                "instructions": ["Place the stud on the base."],
            }
        }
        normalized, changed = document_renderer.normalize_legacy_page_spec(legacy)
        self.assertTrue(changed)
        self.assertEqual(
            normalized["pages"][0]["text"],
            [
                "A LEGO-compatible interpretation.",
                "Element yolk: yellow stud — Center element.",
                "Place the stud on the base.",
            ],
        )
        document_renderer.validate(normalized)

    def test_flat_worker_page_with_colored_elements_is_normalized(self):
        legacy = {
            "page_id": "egg_instruction_001",
            "title": "LEGO-compatible Fried Egg Building Instructions",
            "description": "A step-by-step guide to building a LEGO representation of a fried egg.",
            "elements": [
                {
                    "id": "yolk",
                    "type": "LEGO brick",
                    "color": "orange",
                    "description": "Represents the fried egg yolk.",
                },
                {
                    "id": "white",
                    "type": "LEGO brick",
                    "color": "white",
                    "description": "Represents the egg white.",
                },
            ],
            "steps": [
                {
                    "step_number": 1,
                    "description": "Place the orange LEGO brick to represent the yolk.",
                },
                {
                    "step_number": 2,
                    "description": "Surround the yolk with white LEGO bricks.",
                },
            ],
            "uncertainty": "Crispy edges are not represented by standard bricks.",
        }
        normalized, changed = document_renderer.normalize_legacy_page_spec(legacy)
        self.assertTrue(changed)
        self.assertIn(
            "Element yolk: LEGO brick (orange) — Represents the fried egg yolk.",
            normalized["pages"][0]["text"],
        )
        self.assertIn(
            "Step 2: Surround the yolk with white LEGO bricks.",
            normalized["pages"][0]["text"],
        )
        self.assertIn(
            "Uncertainty: Crispy edges are not represented by standard bricks.",
            normalized["pages"][0]["text"],
        )
        document_renderer.validate(normalized)

    def test_wrapped_legacy_pages_are_normalized_to_the_strict_document_shape(self):
        legacy = {
            "title": "Wrapped egg guide",
            "pages": [
                {
                    "page": {
                        "title": "Wrapped egg guide",
                        "description": "A photographed egg.",
                        "dimensions": {
                            "width": "Not specified",
                            "height": "Not specified",
                            "aspect_ratio": "Not specified",
                        },
                        "lego_instruction_notes": {
                            "notes": "Part identities are unverified."
                        },
                    }
                }
            ],
        }
        normalized, changed = document_renderer.normalize_legacy_page_spec(legacy)
        self.assertTrue(changed)
        self.assertEqual(normalized["title"], "Wrapped egg guide")
        self.assertEqual(
            normalized["pages"][0]["text"],
            [
                "A photographed egg.",
                "Dimensions: aspect_ratio: Not specified; height: Not specified; width: Not specified",
                "LEGO instruction notes: Part identities are unverified.",
            ],
        )
        document_renderer.validate(normalized)

    def test_invalid_revision_cannot_replace_a_good_pdf(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            source, output = root / "fixture.json", root / "fixture.pdf"
            source.write_text(json.dumps(self.spec()))
            document_renderer.render(source, output)
            before = output.read_bytes()
            spec = self.spec()
            spec["pages"][0]["title"] = "W" * 100
            source.write_text(json.dumps(spec))
            with self.assertRaises(ValueError):
                document_renderer.render(source, output)
            self.assertEqual(before, output.read_bytes())

    def test_actual_workspace_broker_can_render_inspect_and_confine_paths(self):
        from service import company_tools

        run = str(uuid.uuid4())
        root = company_tools.ROOT / "data/companies/renderer-selftest/runs" / run
        try:
            company_tools.execute(
                "renderer-selftest",
                run,
                "files",
                {
                    "op": "write",
                    "path": "fixture.json",
                    "content": json.dumps(self.spec()),
                },
            )
            result = company_tools.execute(
                "renderer-selftest",
                run,
                "pdf_render",
                {"source": "fixture.json", "output": "fixture.pdf"},
            )
            inspection = company_tools.execute(
                "renderer-selftest",
                run,
                "pdf_inspect",
                {"path": "fixture.pdf", "page_count": 1},
            )
            self.assertEqual(result["sha256"], inspection["sha256"])
            self.assertEqual(result["source"], "fixture.json")
            with self.assertRaises(ValueError):
                company_tools.execute(
                    "renderer-selftest",
                    run,
                    "pdf_render",
                    {"source": "../fixture.json", "output": "fixture.pdf"},
                )
            if os.getenv("GENTS_RENDERER_TEST_EVIDENCE"):
                destination = Path(os.environ["GENTS_RENDERER_TEST_EVIDENCE"])
                destination.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(
                    root / "workspace/fixture.pdf", destination / "fixture.pdf"
                )
                shutil.copyfile(
                    root / "workspace" / inspection["inspected_pages"][0]["render"],
                    destination / "fixture.png",
                )
        finally:
            if root.is_dir():
                shutil.rmtree(root)


if __name__ == "__main__":
    unittest.main()
