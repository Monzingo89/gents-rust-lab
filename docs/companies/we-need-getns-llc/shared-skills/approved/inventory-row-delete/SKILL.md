# Derived inventory row deletion
ID: inventory-row-delete
Version: 1.0.0
Status: APPROVED-LOCAL
Scope: explicit logical row deletion into a new CSV/XLSX file

Require an actual `table_document:delete_rows` grant and owner task scope for the
specific rows. Read the source first and retain its complete hash. Native row
indices are zero-based data records; `source_row - 2` maps the displayed source
row to that index. Never identify duplicates by name alone or delete every row
with a matching description. Preserve source order and all unselected records.

Call `table_document` with `op=delete_rows`, the exact expected source hash,
explicit indices and a NEW output path. The original is retained. Inspect the
actual result/hash and row count. Reconcile uncertain publication before retry.
This is neither permission to unlink files nor permission to discard the source,
Git history, evidence or observations. Source changes require a fresh read and
review of the intended indices. Skill text never installs an operation grant.
