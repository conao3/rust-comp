/**
 * Inline (word-level) diff utilities.
 * For pairs of removed/added lines, computes which tokens changed
 * and marks them with highlight spans — similar to GitHub's inline diff.
 */

export interface InlineSegment {
  text: string;
  /** true if this segment was changed (highlighted) */
  changed: boolean;
}

/**
 * Tokenize a line into words and symbols for word-level diffing.
 */
function tokenize(line: string): string[] {
  // Split on word boundaries while keeping delimiters and whole code points
  return line.split(/(\s+|[^a-zA-Z0-9_])/gu).filter((t) => t.length > 0);
}

/**
 * Compute the edit distance table (Myers-like LCS approach).
 * Returns an array of edit operations: 'eq' | 'del' | 'ins'.
 */
function lcs(a: string[], b: string[]): ("eq" | "del" | "ins")[] {
  const m = a.length;
  const n = b.length;

  // Build DP table
  const dp: number[][] = Array.from({ length: m + 1 }, () =>
    new Array(n + 1).fill(0),
  );
  for (let i = m - 1; i >= 0; i--) {
    for (let j = n - 1; j >= 0; j--) {
      if (a[i] === b[j]) {
        dp[i][j] = dp[i + 1][j + 1] + 1;
      } else {
        dp[i][j] = Math.max(dp[i + 1][j], dp[i][j + 1]);
      }
    }
  }

  // Backtrack to build edit ops
  const ops: ("eq" | "del" | "ins")[] = [];
  let i = 0;
  let j = 0;
  while (i < m || j < n) {
    if (i < m && j < n && a[i] === b[j]) {
      ops.push("eq");
      i++;
      j++;
    } else if (j < n && (i >= m || dp[i][j + 1] >= dp[i + 1][j])) {
      ops.push("ins");
      j++;
    } else {
      ops.push("del");
      i++;
    }
  }
  return ops;
}

/**
 * Compute inline diff segments for both sides of a changed line in one pass.
 * `changed=true` marks deleted tokens on the removed side (first) and
 * inserted tokens on the added side (second).
 */
export function inlineDiffPair(
  removedLine: string,
  addedLine: string,
): [InlineSegment[], InlineSegment[]] {
  const unchanged = (): [InlineSegment[], InlineSegment[]] => [
    [{ text: removedLine, changed: false }],
    [{ text: addedLine, changed: false }],
  ];
  // Keep generated or minified lines readable without tokenizing very large strings.
  if (removedLine.length + addedLine.length > 8192) return unchanged();
  const tokA = tokenize(removedLine);
  const tokB = tokenize(addedLine);

  // Skip expensive diff for very long lines (performance guard)
  if (tokA.length + tokB.length > 500) return unchanged();

  // Equal leading tokens always match, so only the tails need the DP table.
  let start = 0;
  while (start < tokA.length && tokA[start] === tokB[start]) start++;
  const removed = tokA.slice(0, start).map((text) => ({ text, changed: false }));
  const added = removed.map((seg) => ({ ...seg }));
  let iA = start;
  let iB = start;
  for (const op of lcs(tokA.slice(start), tokB.slice(start))) {
    if (op !== "ins") removed.push({ text: tokA[iA++], changed: op === "del" });
    if (op !== "del") added.push({ text: tokB[iB++], changed: op === "ins" });
  }
  return [mergeSegments(removed), mergeSegments(added)];
}

/**
 * Compute inline diff segments for a removed line.
 * Returns segments where `changed=true` marks tokens that were deleted.
 */
export function inlineDiffRemoved(
  removedLine: string,
  addedLine: string,
): InlineSegment[] {
  return inlineDiffPair(removedLine, addedLine)[0];
}

/**
 * Compute inline diff segments for an added line.
 * Returns segments where `changed=true` marks tokens that were inserted.
 */
export function inlineDiffAdded(
  removedLine: string,
  addedLine: string,
): InlineSegment[] {
  return inlineDiffPair(removedLine, addedLine)[1];
}

/**
 * Merge consecutive segments with the same `changed` value.
 */
function mergeSegments(segs: InlineSegment[]): InlineSegment[] {
  if (segs.length === 0) return segs;
  const result: InlineSegment[] = [segs[0]];
  for (let i = 1; i < segs.length; i++) {
    const last = result[result.length - 1];
    if (last.changed === segs[i].changed) {
      last.text += segs[i].text;
    } else {
      result.push({ ...segs[i] });
    }
  }
  return result;
}

/**
 * Escape HTML special characters in plain text.
 */
function escHtml(s: string): string {
  return s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
}

/**
 * Render inline diff segments as HTML string.
 * Changed segments are wrapped in <span class="inline-diff-word">
 */
export function renderInlineDiffHtml(
  segments: InlineSegment[],
  changedClass: string,
): string {
  return segments
    .map((seg) =>
      seg.changed
        ? `<span class="${changedClass}">${escHtml(seg.text)}</span>`
        : escHtml(seg.text),
    )
    .join("");
}
