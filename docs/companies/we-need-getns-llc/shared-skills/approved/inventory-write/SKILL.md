# Derived inventory writing
ID: inventory-write
Version: 1.0.0
Status: APPROVED-LOCAL
Scope: product-agnostic new-file table creation and cell updates

Use only explicitly granted `table_document:create`/`table_document:update_rows`
and read operations. For updates, first obtain the actual complete source hash
and row indices. Supply the exact hash and a NEW output path. Existing files and
the original inventory must remain intact. Omitted update keys stay unchanged;
explicit JSON null clears a cell. Preserve identifiers as strings when they are
strings in the source. Do not infer corrections from fuzzy similarity.

Outputs are derived data tables, not layout-preserving workbook edits. XLSX text
is literal and never executed as a formula. CSV formula-like strings receive a
reported protective apostrophe. Inspect the actual new file/hash before using
it. A lost/error write receipt requires reconciling the retained output path and
hash before retry; never overwrite or automatically replay an uncertain effect.

This procedure does not include deletion, arbitrary file writes, account access,
model selection or tool grants. The CEO retains orchestration/model choices.
