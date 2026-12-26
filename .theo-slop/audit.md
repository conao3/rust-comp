# Stage 1 audit

Stage 1 review covers all tracked Rust, frontend, style, build and test sources including the sample patch. Findings await independent verification. No whole test is incapable of failing. The nonempty fixture guard in split-view.test.mjs prevents a vacuous loop. No fixed sleeps or victim sleeps occur.

### S1  bug  `src/utils/inlineDiff.ts:17`

Changing 😀 to 😁 splits a surrogate pair. inlineDiffRemoved returns unchanged U+D83D and changed U+DE00. Span markup separates the halves and corrupts the glyph. Test both sides with astral characters and tokenize by code point.

### S2  fixture  `test/sample.patch:5`

The first hunk declares 12 old and 18 new lines but contains 13 and 19. git apply --stat test/sample.patch exits 128 at line 25. The smoke test at src-tauri/src/diff.rs:622 only checks for nonempty hunks per file. Regenerate the example and verify complete counts.

### S3  fixture  `src-tauri/src/diff.rs:465`

test_parse_simple_diff declares 5/6 lines and supplies 3/4. Its path and change assertions can pass on truncated input. Use correct counts for the ordinary case.

### S4  bug  `src-tauri/src/diff.rs:66`

Path::extension returns None for Dockerfile. The dockerfile mapping at line 93 handles a suffix but misses the standard filename. Check the basename first.

### S5  duplicate  `src/utils/inlineDiff.ts:67,109`

DiffHunkView.tsx lines 135 and 142 tokenize and calculate LCS twice per pair. Both functions maintain an unread opposite-side cursor. See 10wh.md for a shared traversal.

### S6  duplicate  `src-tauri/src/diff.rs:401,415`

Text headers and standalone binary notices repeat the empty-path status rules. A shared helper must preserve rename and copy status when both paths exist.

### S7  duplicate  `src/components/DiffViewer/DiffFileView.tsx:126-163`

Both tables map the same hunks into DiffHunkView. Share the body with viewMode as a prop and retain the distinct column groups.

### S8  wrapper  `src/components/DiffViewer/DiffLineView.tsx:124,144`

The two SplitSide adapters differ only in number selection and the left border class. A side prop can express both at the sole call site in DiffHunkView.

### S9  dead  `src/types/diff.ts:44,52`

AppState has no consumers. DiffFile.collapsed has no wire field or reader. DiffFileView stores collapse state locally.

### S10  dead  `package.json:16,19`

No runtime or test imports of parse-diff or @tauri-apps/plugin-opener. Parsing lives in Rust and the launcher registers no opener plugin.

### S11  dead  `src/App.css:465,742`

The .diff-unified rule is empty. Ten --hljs-* variables have no var() readers and dark token rules use literal colors.

### S12  comment  `src/utils/highlight.ts:100`

The comment promises continuation across lines while highlightLine invokes highlightCode independently for each line.

### S13  comment  `src/context/ThemeContext.tsx:71`

The comment repeats the root update and calls data-theme a class. Toolbar/index.tsx section labels also repeat adjacent class names.
