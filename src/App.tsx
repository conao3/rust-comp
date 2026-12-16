import { useMemo, useState } from "react";
import "./App.css";
import { ThemeProvider } from "./context/ThemeContext";
import { useDiff } from "./hooks/useDiff";
import Toolbar from "./components/Toolbar";
import FileTree from "./components/FileTree";
import DiffViewer from "./components/DiffViewer";
import { filterFiles } from "./utils/fileFilter";

function DiffApp() {
  const { files, loading, error } = useDiff();
  const [query, setQuery] = useState("");
  const visibleFiles = useMemo(() => filterFiles(files, query), [files, query]);

  return (
    <div className="app-layout">
      <Toolbar fileCount={files.length} />
      <div className="app-body">
        {files.length > 0 && (
          <FileTree
            files={visibleFiles}
            totalCount={files.length}
            query={query}
            onQueryChange={setQuery}
          />
        )}
        <main className="app-main">
          <DiffViewer
            files={visibleFiles}
            loading={loading}
            error={error}
            filtered={files.length > 0 && visibleFiles.length === 0}
          />
        </main>
      </div>
    </div>
  );
}

export default function App() {
  return (
    <ThemeProvider>
      <DiffApp />
    </ThemeProvider>
  );
}
