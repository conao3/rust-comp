import assert from "node:assert/strict";
import { after, test } from "node:test";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { createServer } from "vite";

const server = await createServer({
  appType: "custom",
  logLevel: "error",
  server: { middlewareMode: true, hmr: false, ws: false },
});
after(() => server.close());

const { default: DiffFileView } = await server.ssrLoadModule(
  "/src/components/DiffViewer/DiffFileView.tsx",
);
const { filterFiles } = await server.ssrLoadModule("/src/utils/fileFilter.ts");
const { default: DiffViewer } = await server.ssrLoadModule(
  "/src/components/DiffViewer/index.tsx",
);

const { inlineDiffPair, inlineDiffRemoved, inlineDiffAdded } =
  await server.ssrLoadModule("/src/utils/inlineDiff.ts");

const { ThemeProvider, useTheme } = await server.ssrLoadModule(
  "/src/context/ThemeContext.tsx",
);

const file = {
  oldPath: "old/file.txt",
  newPath: "new/file.txt",
  status: "renamed",
  binary: false,
  additions: 2,
  deletions: 1,
  hunks: [
    {
      header: "@@ -1,2 +1,3 @@",
      oldStart: 1,
      oldCount: 2,
      newStart: 1,
      newCount: 3,
      lines: [
        { type: "removed", content: "old <tag>", oldLineNumber: 1 },
        { type: "added", content: "new <tag>", newLineNumber: 1 },
        { type: "added", content: "second", newLineNumber: 2 },
        {
          type: "context",
          content: "same",
          oldLineNumber: 2,
          newLineNumber: 3,
        },
        { type: "no_newline", content: "No newline at end of file" },
      ],
    },
  ],
};
const files = [file];

function columnCount(html) {
  return [...html.matchAll(/<col[ />]/g)].length;
}

function rowWidths(html) {
  return [...html.matchAll(/<tr[ >].*?<\/tr>/gs)].map(([row]) =>
    [...row.matchAll(/<td([^>]*)>/g)].reduce(
      (sum, [, attrs]) =>
        sum + Number(attrs.match(/colSpan="(\d+)"/)?.[1] ?? 1),
      0,
    ),
  );
}

for (const [viewMode, columns] of [
  ["unified", 4],
  ["split", 6],
]) {
  test(`every ${viewMode} row fills the ${columns} columns`, () => {
    assert.ok(files.length > 0);
    for (const file of files) {
      const html = renderToStaticMarkup(
        createElement(DiffFileView, { file, viewMode, id: "diff-file-0" }),
      );
      assert.equal(html.match(/<table/g).length, 1);
      assert.equal(columnCount(html), columns);
      const widths = rowWidths(html);
      assert.ok(widths.length > 0);
      assert.deepEqual(
        widths,
        widths.map(() => columns),
      );
    }
  });
}

test("no-newline row renders a single backslash", () => {
  const html = renderToStaticMarkup(
    createElement(DiffFileView, {
      file,
      viewMode: "unified",
      id: "diff-file-0",
    }),
  );
  const [row] =
    html.match(/<tr class="diff-line diff-line-nonewline">.*?<\/tr>/s) ?? [];
  assert.ok(row, "expected a diff-line-nonewline row");
  assert.equal((row.match(/\\/g) ?? []).length, 1);
  assert.match(row, /No newline at end of file/);
});

test("filtering uses old and new paths and preserves original navigation targets", () => {
  const binary = {
    ...file,
    oldPath: "",
    newPath: "images/photo.png",
    status: "added",
    binary: true,
    hunks: [],
    additions: 0,
    deletions: 0,
  };
  const changed = [file, binary];
  assert.deepEqual(filterFiles(changed, " OLD/ "), [{ file, index: 0 }]);
  assert.deepEqual(filterFiles(changed, "new/"), [{ file, index: 0 }]);
  assert.deepEqual(filterFiles(changed, "  "), [
    { file, index: 0 },
    { file: binary, index: 1 },
  ]);
  const html = renderToStaticMarkup(
    createElement(DiffViewer, {
      files: filterFiles(changed, ".PNG"),
      filtered: false,
      loading: false,
      error: null,
    }),
  );
  assert.match(html, /id="diff-file-1"/);
  assert.match(html, />ADDED</);
  assert.match(html, />BINARY</);
  assert.match(html, /Binary file changed/);
  assert.doesNotMatch(html, /diff-file-0/);
});

test("filter misses are distinct from an empty diff", () => {
  function render(filtered) {
    return renderToStaticMarkup(
      createElement(DiffViewer, {
        files: filterFiles(files, "missing"),
        filtered,
        loading: false,
        error: null,
      }),
    );
  }
  assert.match(render(true), /No files match your filter/);
  assert.match(render(false), /No changes to display/);
});

test("invalid saved preferences fall back without breaking the viewer", () => {
  const prior = Object.getOwnPropertyDescriptor(globalThis, "localStorage");
  Object.defineProperty(globalThis, "localStorage", {
    configurable: true,
    value: { getItem: () => "unknown" },
  });
  function Preferences() {
    const { theme, viewMode } = useTheme();
    return createElement("div", {}, theme, " ", viewMode);
  }
  try {
    const html = renderToStaticMarkup(
      createElement(ThemeProvider, {}, createElement(Preferences)),
    );
    assert.equal(html, "<div>github-light unified</div>");
  } finally {
    if (prior) Object.defineProperty(globalThis, "localStorage", prior);
    else delete globalThis.localStorage;
  }
});

test("very long changed lines are still rendered as text", () => {
  const long = "&<tag>".repeat(2000);
  const largeFile = {
    ...file,
    language: "html",
    hunks: [
      {
        ...file.hunks[0],
        lines: [
          { type: "removed", content: long, oldLineNumber: 1 },
          { type: "added", content: long + "!", newLineNumber: 1 },
        ],
      },
    ],
  };
  const html = renderToStaticMarkup(
    createElement(DiffFileView, {
      file: largeFile,
      viewMode: "split",
      id: "diff-file-0",
    }),
  );
  assert.doesNotMatch(html, /<tag>/);
  assert.match(html, /(?:&amp;&lt;tag&gt;){2000}!/);
});

function renderLines(lines, viewMode, extra = {}) {
  return renderToStaticMarkup(
    createElement(DiffFileView, {
      file: { ...file, ...extra, hunks: [{ ...file.hunks[0], lines }] },
      viewMode,
      id: "diff-file-0",
    }),
  );
}

function splitRows(lines) {
  const html = renderLines(lines, "split");
  return [...html.matchAll(/<tr class="diff-line">.*?<\/tr>/gs)].map(([row]) =>
    [...row.matchAll(/<td class="diff-line-content[^>]*>(.*?)<\/td>/gs)].map(
      ([, content]) => content,
    ),
  );
}

const removed = (content, oldLineNumber) => ({
  type: "removed",
  content,
  oldLineNumber,
});
const added = (content, newLineNumber) => ({
  type: "added",
  content,
  newLineNumber,
});
const noNewline = {
  type: "no_newline",
  content: "No newline at end of file",
};

test("split view pairs a changed block line by line", () => {
  assert.deepEqual(
    splitRows([
      removed("a1", 1),
      removed("b1", 2),
      removed("c1", 3),
      added("a2", 1),
      added("b2", 2),
    ]),
    [
      ["a1", "a2"],
      ["b1", "b2"],
      ["c1", ""],
    ],
  );
});

test("split view shows a missing newline only on the side that lacks it", () => {
  const marker = noNewline.content;
  assert.deepEqual(
    splitRows([removed("old", 1), noNewline, added("new", 1), noNewline]),
    [
      ["old", "new"],
      [marker, marker],
    ],
  );
  assert.deepEqual(splitRows([removed("x", 1), noNewline, added("x", 1)]), [
    ["x", "x"],
    [marker, ""],
  ]);
  assert.deepEqual(splitRows([removed("x", 1), added("x", 1), noNewline]), [
    ["x", "x"],
    ["", marker],
  ]);
  assert.deepEqual(
    splitRows([
      { type: "context", content: "same", oldLineNumber: 1, newLineNumber: 1 },
      noNewline,
    ]),
    [
      ["same", "same"],
      [marker, marker],
    ],
  );
});

test("unified view marks changed words in every pair of a block", () => {
  const html = renderLines(
    [
      removed("let a = 1;", 1),
      removed("let b = 1;", 2),
      noNewline,
      added("let a = 2;", 1),
      added("let b = 2;", 2),
    ],
    "unified",
  );
  assert.equal(html.match(/class="inline-diff-removed">1</g)?.length, 2);
  assert.equal(html.match(/class="inline-diff-added">2</g)?.length, 2);
  const text = html.replace(/<[^>]*>/g, "");
  const order = ["a = 1", "b = 1", "No newline", "a = 2", "b = 2"].map((part) =>
    text.indexOf(part),
  );
  assert.ok(order.every((at, i) => at > (order[i - 1] ?? -1)));
});

test("inline highlights keep astral characters whole", () => {
  const html = renderLines(
    [removed("a \u{1F600} z", 1), added("a \u{1F601} z", 1)],
    "unified",
  );
  assert.ok(
    html.includes('a <span class="inline-diff-removed">\u{1F600}</span> z'),
  );
  assert.ok(
    html.includes('a <span class="inline-diff-added">\u{1F601}</span> z'),
  );
});

test("paired inline diff matches both single-sided results", () => {
  const cases = [
    ["", ""],
    ["a", ""],
    ["a b", "b a"],
    ["let a = 1;", "let a = 2;"],
    ["!".repeat(501), "b"],
    ["a".repeat(8193), ""],
  ];
  for (const [before, after] of cases) {
    const pair = inlineDiffPair(before, after);
    assert.deepEqual(pair, [
      inlineDiffRemoved(before, after),
      inlineDiffAdded(before, after),
    ]);
    pair.forEach((segments, side) =>
      assert.equal(
        segments.map(({ text }) => text).join(""),
        [before, after][side],
      ),
    );
  }
});

test("combined hunk headers show only the trailing context", () => {
  const combined = {
    ...file.hunks[0],
    header: "@@@ -1,2 -1,2 +1,3 @@@ fn main()",
  };
  const html = renderToStaticMarkup(
    createElement(DiffFileView, {
      file: { ...file, hunks: [combined] },
      viewMode: "unified",
      id: "diff-file-0",
    }),
  );
  assert.match(html, /<span class="diff-hunk-context">fn main\(\)<\/span>/);
});

test("markup in paths, headers, and changed lines is never emitted as HTML", () => {
  const evil = `<img src=x onerror="alert(1)">`;
  const hunk = {
    ...file.hunks[0],
    header: `@@ -1 +1 @@ ${evil}`,
    lines: [
      removed(`a ${evil}`, 1),
      added(`b ${evil}`, 1),
      { type: "context", content: evil, oldLineNumber: 2, newLineNumber: 2 },
    ],
  };
  for (const language of [undefined, "html", "typescript", "markdown"]) {
    for (const viewMode of ["unified", "split"]) {
      const html = renderToStaticMarkup(
        createElement(DiffFileView, {
          file: {
            ...file,
            oldPath: evil,
            newPath: evil,
            language,
            hunks: [hunk],
          },
          viewMode,
          id: "diff-file-0",
        }),
      );
      assert.doesNotMatch(html, /<img/);
      assert.match(html, /&lt;/);
    }
  }
});
