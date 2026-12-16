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
