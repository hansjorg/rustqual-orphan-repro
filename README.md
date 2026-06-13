# rustqual ORPHAN_SUPPRESSION repro

Minimal reproduction for: `qual:allow(dry, duplicate)` markers are
reported as `ORPHAN_SUPPRESSION` when they actually suppress a duplicate
group. See `ISSUE.md` for the full write-up.

## Reproduce

```sh
# Markers present (as committed): DUPLICATEs gone, but 6 ORPHAN_SUPPRESSION
rustqual src/lib.rs

# Baseline: delete the three `// qual:allow(...)` lines, then re-run to see
# the 3 DUPLICATE findings the markers were meant to acknowledge.
rustqual src/lib.rs
```

rustqual 1.5.0, rustc 1.95.0, x86_64-unknown-linux-gnu.
