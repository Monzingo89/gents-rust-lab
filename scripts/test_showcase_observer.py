"""Retained independent observer acceptance; company source is tested unchanged."""

import importlib.util
import sys
import unittest

from _bootstrap import ROOT

from service import showcase_observer

FIXTURES = ROOT / "scripts/fixtures/showcase-observer"


def load_tests(loader, tests, pattern):
    # Retain frozen fixture bytes and their historical import identity.
    sys.modules["showcase_observer"] = showcase_observer
    for filename, name in [
        ("acceptance.py", "showcase_observer_acceptance"),
        ("company_tests.py", "showcase_observer_company_tests"),
        ("company_quality.py", "showcase_observer_company_quality"),
    ]:
        spec = importlib.util.spec_from_file_location(name, FIXTURES / filename)
        if spec is None or spec.loader is None:
            raise RuntimeError(f"Observer fixture loader unavailable: {name}")
        module = importlib.util.module_from_spec(spec)
        sys.modules[name] = module
        spec.loader.exec_module(module)
        tests.addTests(loader.loadTestsFromModule(module))
    return tests


if __name__ == "__main__":
    unittest.main()
