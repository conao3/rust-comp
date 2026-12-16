import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { DiffFile } from "../types/diff";

interface DiffState {
  files: DiffFile[];
  loading: boolean;
  error: string | null;
}

export function useDiff(): DiffState {
  const [diff, setDiff] = useState<DiffState>({
    files: [],
    loading: true,
    error: null,
  });

  useEffect(() => {
    let active = true;
    async function load() {
      try {
        const files = await invoke<DiffFile[]>("cmd_get_initial_diff");
        if (active) setDiff({ files, loading: false, error: null });
      } catch (error) {
        if (active)
          setDiff({ files: [], loading: false, error: String(error) });
      }
    }
    void load();
    return () => {
      active = false;
    };
  }, []);

  return diff;
}
