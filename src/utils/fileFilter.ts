import type { DiffFile } from "../types/diff";

export interface IndexedDiffFile {
  file: DiffFile;
  index: number;
}

export function filterFiles(
  files: readonly DiffFile[],
  query: string,
): IndexedDiffFile[] {
  const term = query.trim().toLowerCase();
  return files.flatMap((file, index) =>
    !term ||
    file.oldPath.toLowerCase().includes(term) ||
    file.newPath.toLowerCase().includes(term)
      ? [{ file, index }]
      : [],
  );
}
