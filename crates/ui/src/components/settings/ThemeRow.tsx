import { useState } from "react";
import { Theme } from "../../types/theme";
import { Select, SelectOption } from "../primitives/Select";
import { SettingsRow } from "./SettingsRow";

const THEME_STORAGE_KEY = "byocvpn-theme";

const THEME_OPTIONS: SelectOption<Theme>[] = [
  { value: Theme.DARK, label: "Dark" },
  { value: Theme.LIGHT, label: "Light" },
];

function readActiveTheme(): Theme {
  return document.documentElement.dataset.theme === Theme.LIGHT ? Theme.LIGHT : Theme.DARK;
}

function applyTheme(theme: Theme) {
  localStorage.setItem(THEME_STORAGE_KEY, theme);
  document.documentElement.dataset.theme = theme;
}

export function ThemeRow() {
  const [theme, setTheme] = useState<Theme>(readActiveTheme);

  function handleChange(nextTheme: Theme) {
    applyTheme(nextTheme);
    setTheme(nextTheme);
  }

  return (
    <SettingsRow
      title="Theme"
      description="Choose the colour scheme"
      control={
        <Select
          ariaLabel="Theme"
          value={theme}
          options={THEME_OPTIONS}
          onChange={handleChange}
          width={116}
        />
      }
    />
  );
}
