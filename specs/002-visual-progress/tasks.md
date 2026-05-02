---

description: "Task list for Visual Progress Feedback feature"

---

# Tasks: Visual Progress Feedback

**Input**: Design documents from `specs/002-visual-progress/`
**Prerequisites**: plan.md, spec.md, contracts/progress-api.md

**Tests**: Not explicitly requested - test tasks omitted

**Organization**: Tasks organized by user story for independent implementation

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1, US2, US3)
- Include exact file paths in descriptions

---

## Phase 1: Setup (Project Verification)

**Purpose**: Verify existing project structure and dependencies

- [ ] T001 Verify `indicatif 0.17` is in Cargo.toml dependencies
- [ ] T002 Verify project compiles with `cargo check`

---

## Phase 2: Foundational (Core Progress Module)

**Purpose**: Create the core `ProgressTracker` that all user stories depend on

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [ ] T003 Create `src/progress/mod.rs` module with `ProgressTracker` struct and constructor
- [ ] T004 [P] Implement phase lifecycle methods in `src/progress/mod.rs` (start_scan, inc_scan, finish_scan)
- [ ] T005 [P] Implement plan phase methods in `src/progress/mod.rs` (start_plan, inc_plan, finish_plan)
- [ ] T006 [P] Implement execute phase methods in `src/progress/mod.rs` (start_exec, inc_exec, finish_exec, abandon)
- [ ] T007 Add TTY detection and `--no-progress` support in `src/progress/mod.rs`
- [ ] T008 Configure progress output to stderr via `ProgressDrawTarget::stderr()` in `src/progress/mod.rs`

**Checkpoint**: Foundation ready - user story implementation can now begin in parallel

---

## Phase 3: User Story 1 - Basic Progress Display (Priority: P1) 🎯 MVP

**Goal**: Display visual progress indicators during photo organization operations

**Independent Test**: Run any photo operation and verify a progress indicator appears and updates during processing

### Implementation for User Story 1

- [ ] T009 Add `--no-progress` flag to CLI in `src/cli/mod.rs`
- [ ] T010 Create `ProgressTracker` instance in `src/cli/run.rs` and pass through pipeline
- [ ] T011 Wire `Arc<ProgressTracker>` through `src/pipeline/discover.rs` - call `start_scan()` and `inc_scan()`
- [ ] T012 Wire `Arc<ProgressTracker>` through `src/pipeline/executor.rs` - call `start_exec()` and `inc_exec()`
- [ ] T013 Add progress bar finish/cleanup on successful completion in `src/cli/run.rs`
- [ ] T014 Handle `abandon()` call on error or Ctrl-C in `src/cli/run.rs`

**Checkpoint**: At this point, User Story 1 should be fully functional - basic progress display works

---

## Phase 4: User Story 2 - Progress with File Count (Priority: P1)

**Goal**: Show current file count and total files during processing

**Independent Test**: Run organize on a known number of files (e.g., 100) and verify count display matches

### Implementation for User Story 2

- [ ] T015 [P] Track scanned file count in `src/progress/mod.rs` during scan phase
- [ ] T016 [P] Pass total file count from scan to plan phase via `finish_scan(total)` in `src/progress/mod.rs`
- [ ] T017 Update progress bar template to show "Processing X of Y files" in `src/progress/mod.rs`
- [ ] T018 Display final summary line "✓ N files organized" on completion in `src/progress/mod.rs`
- [ ] T019 Handle `total = 0` case gracefully (no bars shown) in `src/progress/mod.rs`

**Checkpoint**: At this point, User Stories 1 AND 2 should both work - file count display is accurate

---

## Phase 5: User Story 3 - Operation-Specific Progress Messages (Priority: P2)

**Goal**: Display phase-specific messages (scanning, organizing, copying) during operations

**Independent Test**: Run different commands and verify phase-specific messages appear at appropriate times

### Implementation for User Story 3

- [ ] T020 [P] Add phase message constants or enum in `src/progress/mod.rs` (Scanning, Planning, Organizing)
- [ ] T021 [P] Update progress bar style to show current phase message in `src/progress/mod.rs`
- [ ] T022 Update `start_scan()` to display "Scanning files..." message in `src/progress/mod.rs`
- [ ] T023 Update `start_plan()` to display "Planning organization..." message in `src/progress/mod.rs`
- [ ] T024 Update `start_exec()` to display "Organizing photos..." message in `src/progress/mod.rs`
- [ ] T025 Ensure phase messages transition smoothly between pipeline phases in `src/cli/run.rs`

**Checkpoint**: All user stories should now be independently functional with phase-specific messages

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Final improvements and validation

- [ ] T026 [P] Verify `--output json` stdout remains clean (progress only to stderr)
- [ ] T027 [P] Test graceful degradation in non-TTY environments (e.g., pipe to file)
- [ ] T028 [P] Verify no progress artifacts remain on screen after operation completes
- [ ] T029 Update quickstart.md with progress display examples
- [ ] T030 Run quickstart.md validation scenarios
- [ ] T031 Final code review: ensure `#![forbid(unsafe_code)]` maintained
- [ ] T032 Final code review: ensure `clippy -D warnings` passes

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - BLOCKS all user stories
- **User Stories (Phase 3+)**: All depend on Foundational phase completion
  - User stories can then proceed in parallel (if staffed)
  - Or sequentially in priority order (P1 → P1 → P2)
- **Polish (Final Phase)**: Depends on all desired user stories being complete

### User Story Dependencies

- **User Story 1 (P1)**: Can start after Foundational (Phase 2) - MVP with basic progress
- **User Story 2 (P1)**: Can start after US1 or in parallel - adds file count to existing progress
- **User Story 3 (P2)**: Can start after US1/US2 or in parallel - adds phase messages

### Within Each User Story

- Core implementation before integration
- Story complete before moving to next priority

### Parallel Opportunities

- T003-T008 (Foundational): All progress module methods can be implemented in parallel
- T015-T019 (US2): File count tracking can be developed in parallel
- T020-T025 (US3): Phase messages can be developed in parallel
- T026-T032 (Polish): All polish tasks can run in parallel

---

## Parallel Example: User Story 2 Implementation

```bash
# Launch all US2 implementation tasks together:
Task: "Track scanned file count in src/progress/mod.rs"
Task: "Pass total file count from scan to plan phase in src/progress/mod.rs"
Task: "Update progress bar template in src/progress/mod.rs"

# Then integrate:
Task: "Display final summary line on completion in src/progress/mod.rs"
Task: "Handle total = 0 case gracefully in src/progress/mod.rs"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational (CRITICAL - blocks all stories)
3. Complete Phase 3: User Story 1
4. **STOP and VALIDATE**: Test User Story 1 independently - basic progress works
5. Deploy/demo if ready

### Incremental Delivery

1. Complete Setup + Foundational → Foundation ready
2. Add User Story 1 → Test independently → Deploy/Demo (MVP!)
3. Add User Story 2 → Test independently → Deploy/Demo
4. Add User Story 3 → Test independently → Deploy/Demo
5. Each story adds value without breaking previous stories

### Parallel Team Strategy

With multiple developers:

1. Team completes Setup + Foundational together
2. Once Foundational is done:
   - Developer A: User Story 1 (MVP - basic progress)
   - Developer B: User Story 2 (file count)
   - Developer C: User Story 3 (phase messages)
3. Stories complete and integrate independently

---

## Notes

- [P] tasks = different files or independent methods, no dependencies
- [Story] label maps task to specific user story for traceability
- Each user story should be independently completable
- Commit after each task or logical group
- Stop at any checkpoint to validate story independently
- Progress output MUST go to stderr (per contracts/progress-api.md)
- Non-TTY environments receive no output (handled by indicatif)
