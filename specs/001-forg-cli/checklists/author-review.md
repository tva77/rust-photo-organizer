# Author Self-Review Checklist: File Organizer CLI (`forg`)

**Purpose**: Lightweight author self-review — catch spec gaps before handing off to planning  
**Scope**: Free / open-source v1.0 only (Pro tier excluded)  
**Created**: 2026-04-28  
**Feature**: [spec.md](../spec.md)

---

## Requirement Completeness

- [ ] **CHK001** — Does the spec define the *default* filename pattern used when `--pattern` is omitted? *(The default `{date:YYYY-MM-DD}_{camera_model}_{seq:04d}` is mentioned in acceptance scenarios but not stated as an explicit FR.)*
- [ ] **CHK002** — Does the spec state the default *folder* pattern used when `--folder` is omitted? *(Referenced in examples but missing as an FR.)*
- [ ] **CHK003** — Is the behaviour of `--on-conflict rename` (auto-suffix strategy) defined? What suffix format is appended — e.g., `_001`, `(1)`, `_copy`?
- [ ] **CHK004** — Does the spec cover what happens when `forg undo` is run after a `--copy` run (files were copied, not moved)? Should the copies be deleted?
- [ ] **CHK005** — Is the undo log storage location defined as a requirement (FR) rather than left as an open assumption?
- [ ] **CHK006** — Does the spec define what `forg preset show <NAME>` outputs — fields, format, whether it mirrors `forg info` style?
- [ ] **CHK007** — Is the `forg preset import` behaviour defined when a preset with the same name already exists — overwrite silently, error, or prompt?
- [ ] **CHK008** — Does FR-018 (project-level `.forg.toml`) specify the full config precedence chain: CLI flags > project `.forg.toml` > global `config.toml` > built-in defaults?
- [ ] **CHK009** — Are the 21 token names exhaustively listed in the spec (or referenced by name), or does the spec rely entirely on the PRD table? If the PRD is the source of truth, is that dependency stated?

---

## Requirement Clarity

- [ ] **CHK010** — FR-007 says "configurable fallback values" — is it clear *how* they are configured (global config file, per-run flag, or both)?
- [ ] **CHK011** — FR-003 references "21 tokens defined in the PRD" — are the token names and their exact output formats normative requirements in the spec, or informative references? Specs should be self-contained.
- [ ] **CHK012** — FR-009 says the undo log is written "after every successful `forg run`" — does "successful" include partial-success runs (exit code `1`)? The undo log is most needed precisely when some files did move.
- [ ] **CHK013** — FR-008 (`--on-conflict`) applies to destination collisions detected *before* the move — is the spec clear that collision detection must happen before any file I/O begins, not mid-stream?
- [ ] **CHK014** — SC-004 ("complete a basic `forg run` within 5 minutes of installation") — is this scoped to a specific OS/package manager path, or all three distribution channels?
- [ ] **CHK015** — Edge case: "What happens when source and destination are the same directory?" — the spec lists this as a question but provides no required behaviour. Should same-source-dest be an error, a no-op, or allowed with collision handling?
- [ ] **CHK016** — Edge case: "How does the tool handle symbolic links?" — listed as a question with no required behaviour. Should symlinks be followed, skipped, or an error?

---

## Requirement Consistency

- [ ] **CHK017** — US6 (undo) acceptance scenario 2 says the tool exits with code `2` when no undo log exists, but exit code `2` is defined as "Fatal error — no files processed". Is reusing code `2` for "no undo log" intentional and consistent?
- [ ] **CHK018** — FR-011 says patterns without a uniqueness-guaranteeing token exit with code `3`. US2 acceptance scenario 2 says the same. Confirm these are identical and not accidentally diverged.
- [ ] **CHK019** — FR-009 writes the undo log "after every successful run"; FR-017 says `forg undo` reverses "the most recent run". If multiple runs are performed, only one log exists — is there a requirement to manage/rotate prior undo logs, or is it explicitly one-log-at-a-time?
- [ ] **CHK020** — SC-005 says dry-run output must *exactly* match the live run. FR-006 uses parallel processing. Confirm the spec doesn't implicitly require deterministic ordering of the dry-run diff table (which parallel processing could break).

---

## Data Safety (Risk Area 1)

- [ ] **CHK021** — Does the spec require atomic file operations (write-to-temp then rename) so a Ctrl-C or crash mid-batch leaves no half-written destination files?
- [ ] **CHK022** — Does the spec define the required behaviour on Ctrl-C interruption: stop immediately, log partial state to undo log, or attempt rollback?
- [ ] **CHK023** — Does the spec require the undo log to be written *before* or *after* the file operations it records? (Write-before guarantees the log is usable even if a crash occurs mid-batch.)
- [ ] **CHK024** — Does the spec cover what happens when the destination filesystem runs out of space mid-batch: stop and report, or skip remaining files and summarise?
- [ ] **CHK025** — FR-009 requires writing the undo log for moved *and* copied files. Does `forg undo` after a `--copy` run delete the copies, restore originals (which weren't moved), or decline with an informative message?

---

## Pattern Engine Correctness (Risk Area 2)

- [ ] **CHK026** — Is "uniqueness-guaranteeing component" formally defined? The spec says `{date:*}`, `{time:*}`, or `{seq:*}` qualify — does any date/time sub-format qualify, or only specific ones?
- [ ] **CHK027** — The spec says illegal characters are replaced with `-`. Does it define the full set of illegal characters per OS (Windows has a larger set than POSIX)? Should sanitisation be OS-aware or use the union of all OS illegal characters?
- [ ] **CHK028** — Does the spec define `{seq}` counter scope — per-destination-folder or global across the batch? The Assumptions section defers this; it should be a requirement before planning.
- [ ] **CHK029** — Does the spec define what happens when `{seq:04d}` overflows (> 9,999 files in the same folder/batch)? Silently expand to 5 digits, error, or truncate?
- [ ] **CHK030** — Does the spec define the exact output format for tokens like `{aperture}` (`f2.8`) and `{shutter}` (`1_2000s`) so implementors produce consistent filenames across camera brands?

---

## Scripting Contract (Risk Area 3)

- [ ] **CHK031** — Does the spec define whether `--output json` suppresses the progress bar automatically, or requires `--quiet` in addition?
- [ ] **CHK032** — Is it specified that the JSON schema (keys, types, nullable fields) is stable across minor versions — i.e., is it a versioned contract or best-effort?
- [ ] **CHK033** — Does the spec define whether per-file errors in `--output json` mode are written to `stderr`, embedded only in the `files[].error` field, or both?
- [ ] **CHK034** — Does the spec confirm that exit codes are *mutually exclusive* (a run can only exit with one code), and define the precedence rule when multiple error conditions occur simultaneously (e.g., invalid pattern AND source not found)?
- [ ] **CHK035** — Is `-v` / `--verbose` output sent to `stdout` or `stderr`? Mixing verbose text with JSON on stdout would break downstream `jq` parsing.

---

## Scenario Coverage

- [ ] **CHK036** — US4 (video metadata) has only 2 acceptance scenarios. Is there a scenario covering mixed batches (images + videos in the same source directory and run)?
- [ ] **CHK037** — No user story or acceptance scenario covers `forg info` with `--output json`. Is the JSON schema for `forg info` defined anywhere in the spec?
- [ ] **CHK038** — No scenario covers the config precedence chain (CLI > `.forg.toml` > `config.toml` > defaults). Should there be an explicit acceptance scenario for FR-018?
- [ ] **CHK039** — No scenario covers the `--recursive` flag (FR-019). Should there be an acceptance scenario confirming subdirectory files are discovered and processed?
- [ ] **CHK040** — No scenario covers a `--copy` run followed by `forg undo`. This is an important safety flow that should have a defined expected outcome.
