# Doc link checker

Finds broken relative links in `.md` and `.html` files.

It checks four things:

- The relative path does not point at a file.
- The path walks out of the repo.
- The path points at a folder, not a file.
- The `#anchor` is not a heading or an `id` on the target.

It skips external URLs, fenced code, inline code, and HTML comments.
A bracket pair is a link only when it has a destination, or a reference definition.
Seq addresses such as `90.50.10.0424` are counted, then left alone.
Heading anchors follow GitHub's slug rules.

This tool only reports. It does not change files, and it does not fail the build.

From the repo root:

```
cargo run --manifest-path scratch/doc-audit/Cargo.toml -- --root . --out scratch/doc-audit/out
```

Writes `phase1-summary.txt`, `phase1-problems.txt`, and `phase1-problems.jsonl`.
Exit 0 means the scan finished. The problem count is in the summary.
