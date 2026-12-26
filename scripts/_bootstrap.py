"""Resolve first-party packages for direct script and unittest entrypoints."""

import sys
from importlib import import_module
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
if sys.path[:1] != [str(ROOT)]:
    sys.path.insert(0, str(ROOT))


def run(module):
    """Run one explicit command module while retaining the original argv."""
    import_module(module).main()
