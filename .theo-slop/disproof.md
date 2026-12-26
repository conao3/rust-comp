# Stage 2 independent disproof

Pinned commit 2839b4cf8e1629bf1c0f2c4ff7c6f3bc3b045148

Survived: 7 / Disproved: 4 / Vetoed: 2

All 13 audit IDs were assessed against the pinned tree. Disproved includes factual observations that fail the action threshold. Vetoed means the proposal risks an exported contract. No sleep calls were found. Preserve all timeout and cancellation victim delays. Rust conclusions use source and fixture inspection because cargo and rustc were unavailable.

## S1 Broken astral characters (survived)

`src/utils/inlineDiff.ts:17`

Node 24.22.3 ran both exports and renderInlineDiffHtml on U+1F600 versus U+1F601. Each output put U+D83D before the opening span and the low surrogate inside it. Joining plain segments masks this failure. DiffHunkView passes the markup to LineContent unchanged in unified mode. Keep code points intact and check both rendered sides.

## S2 Malformed documented patch (survived)

`test/sample.patch:5`

git apply --stat test/sample.patch exited 128 at line 25. Counting context on both sides found 7 bad headers among 11. Actual old/new counts by header line are 5=13/19, 43=3/10, 58=8/11, 70=7/17, 118=0/18, 141=18/26 and 181=16/22. PendingHunk::accept rejects the final brace of the first hunk when its counts run out. The smoke test checks presence and cli.rs checks input bytes. Neither checks completeness. Preserve the README demonstration when correcting the fixture.

## S3 Incomplete ordinary test fixture (survived)

`src-tauri/src/diff.rs:465`

In diff.rs test_parse_simple_diff, two context lines plus one deletion and two additions yield 3/4 against 5/6. EOF stores the pending hunk with two lines outstanding on each side. The path and totals still pass. Correct only this ordinary fixture. The huge declared range test intentionally exercises short input and parser tolerance must stay intact.

## S4 Missing Dockerfile highlighting (survived)

`src-tauri/src/diff.rs:66`

finish_file chooses the new path or the old path on deletion. For dir/Dockerfile, Path::extension returns None before the dockerfile arm. build.dockerfile works. The registered Dockerfile grammar never reaches split or context lines for the standard name because highlightLine escapes untagged text. Recognize that basename while preserving suffix detection and unknown-file fallback.

## S5 Repeated paired inline work (survived)

`src/utils/inlineDiff.ts:67,109`

DiffHunkView calls both exports with identical inputs for every unified replacement pair. Each computes its own LCS under the guards. Equal leading tokens always take the diagonal, leaving the same suffix table and insertion tie rule. The measured win applies to the paired prefix optimization only. Preserve both single-side exports, separate segment objects, escaping and both size guards. Recheck Unicode after S1.

## S6 Status helper (disproved)

`src-tauri/src/diff.rs:401,415`

At diff.rs:401 the text header may update an existing rename or copy. At 415 the standalone binary starts Modified. Git binary notices can take a third path. The plain-file, binary and metadata tests exercise these distinctions. The repeated empty-path checks are correct and extraction alone fixes no defect.

## S7 Table body extraction (disproved)

`src/components/DiffViewer/DiffFileView.tsx:126-163`

DiffFileView passes different modes and column groups. DiffHunkView renders different rows and split-view.test.mjs checks four and six columns. Only one branch maps hunks per render. Sharing JSX saves no repeated execution and has no verified benefit.

## S8 Split component exports (vetoed)

`src/components/DiffViewer/DiffLineView.tsx:124,144`

DiffLineSplitLeft and DiffLineSplitRight are named exports consumed by DiffHunkView. They select different numbers and the left border even for empty cells. Replacing them with a side prop breaks imports. Keeping adapters around another abstraction offers no demonstrated gain.

## S9 Exported TypeScript contracts (vetoed)

`src/types/diff.ts:44,52`

AppState and the optional DiffFile.collapsed property are part of the recorded module surface. Local useState and absence from Rust serialization do not rule out consumer imports, property access or typed object literals. Keep both.

## S10 Unused direct dependencies (survived)

`package.json:16,19`

Only package.json and pnpm-lock.yaml reference parse-diff and @tauri-apps/plugin-opener. lib.rs parses in Rust and registers only cmd_get_initial_diff. useDiff invokes it through @tauri-apps/api/core. No opener registration, build hook or test consumer was found. Keep the core API and synchronize the lockfile for frozen installs.

## S11 Unused stylesheet declarations (survived)

`src/App.css:465,742`

App.css:465 has no declarations. The ten --hljs-* names at 742-751 occur only at definition sites across tracked application files. Dark token selectors use literal colors and no script reads the properties. Limit cleanup to the empty rule and unused declarations. Preserve the diff-unified DOM class, theme selectors with live rules and token colors.

## S12 Highlight comment (disproved)

`src/utils/highlight.ts:100`

highlightLine calls highlightCode independently or escapes the line. The opening sentence is inaccurate, but the same comment explicitly describes independent highlighting. DiffLineView expects a per-line function. No continuation contract or runtime failure was established. Standalone wording cleanup is low priority churn.

## S13 Theme and toolbar comments (disproved)

`src/context/ThemeContext.tsx:71`

ThemeProvider sets data-theme and the dark selectors match that attribute. The class wording is imprecise. Toolbar section labels group controls. Removing those comments changes neither preference handling nor rendering and fails the cleanup threshold.

## Verification notes

For S5, Node 24.22.3 ran the 10wh.md harness with three warmups and 12 alternating AB/BA batches of 256 pairs sharing 230 of 231 tokens. Median paired speedup was 20.67x and minimum was 12.81x. Equality also held for all 7,225 ordered pairs of strings of length 0 through 3 over a, space, ! and U+1F601 and for single-sided inputs around 500 tokens and 8192 code units. Equivalence includes the existing S1 bug. No general UI speedup is claimed.

CI lead outside the 13 findings: ci.yml typechecks before tests and package.json runs tsc again in build with noEmit enabled in tsconfig.json. Omitting the earlier check would delay failures. The Stage 1 local timing does not establish a runner speedup. No workflow or action change is proposed.

WORKFLOW_ACTIONS_LOCK_NEEDED: no
