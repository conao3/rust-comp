import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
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
const { parseDiffClient } = await server.ssrLoadModule(
  "/src/utils/diffParser.ts",
);

const files = parseDiffClient(
  readFileSync(new URL("./sample.patch", import.meta.url), "utf8"),
);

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
        createElement(DiffFileView, { file, viewMode }),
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
  const diff = [
    "diff --git a/file.txt b/file.txt",
    "index abc1234..def5678 100644",
    "--- a/file.txt",
    "+++ b/file.txt",
    "@@ -1 +1 @@",
    "-old",
    "+new",
    "\\ No newline at end of file",
    "",
  ].join("\n");
  const [file] = parseDiffClient(diff);
  const noNewline = file.hunks[0].lines.find((l) => l.type === "no_newline");
  assert.ok(noNewline);
  assert.equal(noNewline.content, "No newline at end of file");
  assert.equal(noNewline.oldLineNumber, undefined);
  assert.equal(noNewline.newLineNumber, undefined);

  const html = renderToStaticMarkup(
    createElement(DiffFileView, { file, viewMode: "unified" }),
  );
  const [row] =
    html.match(/<tr class="diff-line diff-line-nonewline">.*?<\/tr>/s) ?? [];
  assert.ok(row, "expected a diff-line-nonewline row");
  assert.equal((row.match(/\\/g) ?? []).length, 1);
  assert.match(row, /No newline at end of file/);
});
