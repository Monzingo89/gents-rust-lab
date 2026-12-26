"""Snapshot explicit first-party Python dependencies for isolated workers."""

import hashlib
import json
import tempfile
from pathlib import Path


def stage_sources(root: Path, work: Path, modules: list[str]) -> Path:
    # This is host-selected packaging, not runtime discovery or a capability grant.
    paths = set()
    for module in modules:
        parts = module.split(".")
        if not parts or any(not part.isidentifier() for part in parts):
            raise ValueError("explicit Python module names required")
        paths.add(Path(*parts).with_suffix(".py"))
        paths.update(Path(*parts[:i]) / "__init__.py" for i in range(1, len(parts)))
    sources = {}
    for relative in sorted(paths):
        path = root
        for part in relative.parts:
            path /= part
            if path.is_symlink():
                raise ValueError("worker sources must not follow symlinks")
        sources[relative] = path.read_bytes()
    folder = Path(tempfile.mkdtemp(prefix="python-sources-", dir=work))
    for relative, data in sources.items():
        target = folder / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
    (folder / "sources.json").write_text(
        json.dumps(
            {
                str(path): hashlib.sha256(data).hexdigest()
                for path, data in sources.items()
            },
            indent=2,
        )
        + "\n"
    )
    return folder
