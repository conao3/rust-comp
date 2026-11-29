import type { DiffLine } from "../../types/diff";
import { highlightLine } from "../../utils/highlight";

const TYPE_CLASSES: Record<DiffLine["type"], string> = {
  added: "diff-line-added",
  removed: "diff-line-removed",
  context: "diff-line-context",
  no_newline: "diff-line-nonewline",
};

const MARKERS: Record<DiffLine["type"], string> = {
  added: "+",
  removed: "-",
  context: " ",
  no_newline: "\\",
};

function LineNumber({
  num,
  className = "",
}: {
  num?: number;
  className?: string;
}) {
  return (
    <td
      className={`diff-line-number ${className}`}
      data-line-number={num ?? ""}
    >
      {num ?? ""}
    </td>
  );
}

interface LineContentProps {
  content: string;
  language?: string;
  /** Pre-computed HTML for inline word-diff (overrides syntax highlight) */
  inlineDiffHtml?: string;
  className?: string;
}

function LineContent({
  content,
  language,
  inlineDiffHtml,
  className = "",
}: LineContentProps) {
  const html = inlineDiffHtml ?? highlightLine(content, language);
  return (
    <td
      className={`diff-line-content ${className}`}
      dangerouslySetInnerHTML={{ __html: html }}
    />
  );
}

/**
 * Render a single diff line in unified view.
 */
export function DiffLineUnified({
  line,
  language,
  inlineDiffHtml,
}: {
  line: DiffLine;
  language?: string;
  inlineDiffHtml?: string;
}) {
  return (
    <tr className={`diff-line ${TYPE_CLASSES[line.type]}`}>
      <LineNumber num={line.oldLineNumber} />
      <LineNumber num={line.newLineNumber} />
      <td className="diff-line-marker">{MARKERS[line.type]}</td>
      <LineContent
        content={line.content}
        language={line.type !== "no_newline" ? language : undefined}
        inlineDiffHtml={inlineDiffHtml}
      />
    </tr>
  );
}

/**
 * Render the line number, marker, and content cells of one side of a split row.
 */
function SplitSide({
  line,
  num,
  language,
  className = "",
}: {
  line: DiffLine | null;
  num?: number;
  language?: string;
  className?: string;
}) {
  if (!line) {
    return (
      <>
        <td className="diff-line-number diff-line-empty"></td>
        <td className="diff-line-marker diff-line-empty"></td>
        <td className={`diff-line-content diff-line-empty ${className}`}></td>
      </>
    );
  }
  const typeClass = TYPE_CLASSES[line.type];
  return (
    <>
      <LineNumber num={num} className={typeClass} />
      <td className={`diff-line-marker ${typeClass}`}>{MARKERS[line.type]}</td>
      <LineContent
        content={line.content}
        language={line.type !== "no_newline" ? language : undefined}
        className={`${typeClass} ${className}`}
      />
    </>
  );
}

/**
 * Render the left side of a split row (null for an added line).
 */
export function DiffLineSplitLeft({
  line,
  language,
}: {
  line: DiffLine | null;
  language?: string;
}) {
  return (
    <SplitSide
      line={line}
      num={line?.oldLineNumber}
      language={language}
      className="diff-split-left"
    />
  );
}

/**
 * Render the right side of a split row (null for a removed line).
 */
export function DiffLineSplitRight({
  line,
  language,
}: {
  line: DiffLine | null;
  language?: string;
}) {
  return (
    <SplitSide line={line} num={line?.newLineNumber} language={language} />
  );
}
