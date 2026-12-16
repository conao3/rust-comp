import {
  createContext,
  useContext,
  useState,
  useEffect,
  ReactNode,
} from "react";
import type { ThemeName, ViewMode } from "../types/diff";

interface ThemeContextValue {
  theme: ThemeName;
  setTheme: (t: ThemeName) => void;
  viewMode: ViewMode;
  setViewMode: (v: ViewMode) => void;
}

const ThemeContext = createContext<ThemeContextValue>({
  theme: "github-light",
  setTheme: () => {},
  viewMode: "unified",
  setViewMode: () => {},
});

const themes = [
  "github-light",
  "github-dark",
  "gitlab-light",
  "gitlab-dark",
] as const;
const viewModes = ["unified", "split"] as const;

function readPreference<T extends string>(
  key: string,
  values: readonly T[],
  fallback: T,
): T {
  try {
    const stored = localStorage.getItem(key);
    return values.find((value) => value === stored) ?? fallback;
  } catch {
    return fallback;
  }
}

function writePreference(key: string, value: string) {
  try {
    localStorage.setItem(key, value);
  } catch {
    // The selected preference still applies for the current session.
  }
}

export function ThemeProvider({ children }: { children: ReactNode }) {
  const [theme, setThemeState] = useState<ThemeName>(() => {
    return readPreference("comp-theme", themes, "github-light");
  });
  const [viewMode, setViewModeState] = useState<ViewMode>(() => {
    return readPreference("comp-view-mode", viewModes, "unified");
  });

  const setTheme = (t: ThemeName) => {
    setThemeState(t);
    writePreference("comp-theme", t);
  };

  const setViewMode = (v: ViewMode) => {
    setViewModeState(v);
    writePreference("comp-view-mode", v);
  };

  // Apply theme class to document root
  useEffect(() => {
    document.documentElement.setAttribute("data-theme", theme);
  }, [theme]);

  return (
    <ThemeContext.Provider value={{ theme, setTheme, viewMode, setViewMode }}>
      {children}
    </ThemeContext.Provider>
  );
}

export const useTheme = () => useContext(ThemeContext);
