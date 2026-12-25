import React from "react";
import type { DiffHunk, DiffLine } from "../../types/diff";
import {
  DiffLineUnified,
  DiffLineSplitLeft,
  DiffLineSplitRight,
} from "./DiffLineView";
import {
  inlineDiffRemoved,
  inlineDiffAdded,
  renderInlineDiffHtml,
} from "../../utils/inlineDiff";

interface Props {
  hunk: DiffHunk;
  language?: string;
  viewMode: "unified" | "split";
}

/**
 * Parse the hunk header to extract the trailing function/context name.
 * e.g. "@@ -1,5 +1,7 @@ function foo()" → "function foo()"
 */
function parseHunkContext(header: string): string {
  const match = header.match(/^@@+ [^@]* @@+\s*(.*)/);
  return match?.[1]?.trim() ?? "";
}

export default function DiffHunkView({ hunk, language, viewMode }: Props) {
  const context = parseHunkContext(hunk.header);

  if (viewMode === "unified") {
    return (
      <>
        {/* Hunk header row */}
        <tr className="diff-hunk-header">
          <td className="diff-line-number diff-hunk-expand" colSpan={2}></td>
          <td className="diff-line-marker diff-hunk-at">@@</td>
          <td className="diff-hunk-header-content">
            <span className="diff-hunk-ranges">
              {` -${hunk.oldStart},${hunk.oldCount} +${hunk.newStart},${hunk.newCount} `}
            </span>
            {context && <span className="diff-hunk-context">{context}</span>}
          </td>
        </tr>
        {/* Diff lines with inline word-level highlighting for changed pairs */}
        {buildUnifiedLinesWithInlineDiff(hunk.lines, language)}
      </>
    );
  }

  // Split view: pair up added/removed lines side-by-side
  const pairs = buildSplitPairs(hunk.lines);

  return (
    <>
      <tr className="diff-hunk-header">
        <td className="diff-line-number diff-hunk-at" colSpan={2}>
          @@
        </td>
        <td className="diff-hunk-header-content diff-split-left">
          <span className="diff-hunk-ranges">
            {` -${hunk.oldStart},${hunk.oldCount} `}
          </span>
          {context && <span className="diff-hunk-context">{context}</span>}
        </td>
        <td className="diff-line-number diff-hunk-at" colSpan={2}>
          @@
        </td>
        <td className="diff-hunk-header-content">
          <span className="diff-hunk-ranges">
            {` +${hunk.newStart},${hunk.newCount} `}
          </span>
        </td>
      </tr>
      {pairs.map(([left, right], i) => (
        <tr key={i} className="diff-line">
          <DiffLineSplitLeft line={left} language={language} />
          <DiffLineSplitRight line={right} language={language} />
        </tr>
      ))}
    </>
  );
}

interface ChangeBlock {
  removed: DiffLine[];
  added: DiffLine[];
  /** "No newline" markers for the old and new side */
  oldMarker: DiffLine | null;
  newMarker: DiffLine | null;
  /** Index of the first line after the block */
  end: number;
}

/**
 * Collect the run of removed lines and the run of added lines that replaces it.
 * A "No newline" marker belongs to the side of the line directly before it.
 */
function readChangeBlock(lines: DiffLine[], start: number): ChangeBlock {
  let end = start;
  function readSide(type: "removed" | "added"): [DiffLine[], DiffLine | null] {
    const from = end;
    while (lines[end]?.type === type) end++;
    const side = lines.slice(from, end);
    if (side.length > 0 && lines[end]?.type === "no_newline") {
      return [side, lines[end++]];
    }
    return [side, null];
  }
  const [removed, oldMarker] = readSide("removed");
  const [added, newMarker] = readSide("added");
  return { removed, added, oldMarker, newMarker, end };
}

/**
 * Build unified view lines with inline word-level diff highlighting.
 * The nth removed line of a block is compared with its nth added line.
 */
function buildUnifiedLinesWithInlineDiff(
  lines: DiffLine[],
  language?: string,
): React.ReactNode[] {
  const inlineHtml = new Map<DiffLine, string>();
  let i = 0;
  while (i < lines.length) {
    const { removed, added, end } = readChangeBlock(lines, i);
    const paired = Math.min(removed.length, added.length);
    for (let n = 0; n < paired; n++) {
      const before = removed[n].content;
      const after = added[n].content;
      inlineHtml.set(
        removed[n],
        renderInlineDiffHtml(
          inlineDiffRemoved(before, after),
          "inline-diff-removed",
        ),
      );
      inlineHtml.set(
        added[n],
        renderInlineDiffHtml(
          inlineDiffAdded(before, after),
          "inline-diff-added",
        ),
      );
    }
    i = Math.max(end, i + 1);
  }
  return lines.map((line, key) => (
    <DiffLineUnified
      key={key}
      line={line}
      language={language}
      inlineDiffHtml={inlineHtml.get(line)}
    />
  ));
}

/**
 * Build side-by-side pairs for split view.
 * The nth removed line of a block sits beside its nth added line.
 * Context lines appear on both sides.
 */
function buildSplitPairs(
  lines: DiffLine[],
): [DiffLine | null, DiffLine | null][] {
  const pairs: [DiffLine | null, DiffLine | null][] = [];
  let i = 0;
  while (i < lines.length) {
    const block = readChangeBlock(lines, i);
    if (block.end === i) {
      pairs.push([lines[i], lines[i]]);
      i++;
      continue;
    }
    const { removed, added, oldMarker, newMarker } = block;
    for (let n = 0; n < Math.max(removed.length, added.length); n++) {
      pairs.push([removed[n] ?? null, added[n] ?? null]);
    }
    if (oldMarker || newMarker) pairs.push([oldMarker, newMarker]);
    i = block.end;
  }
  return pairs;
}
