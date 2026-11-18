export type Theme = 'dark' | 'light';

const STORAGE_KEY = 'neoradar-theme';

function isTheme(value: string | null): value is Theme {
  return value === 'dark' || value === 'light';
}

/** Theme choice plus its localStorage persistence. */
export class ThemeController {
  current = $state<Theme>('dark');

  /** Restores the last explicit choice; preview query params override it next. */
  restore(): void {
    const stored = localStorage.getItem(STORAGE_KEY);
    if (isTheme(stored)) {
      this.current = stored;
    }
  }

  preview(theme: string | null): void {
    if (isTheme(theme)) {
      this.current = theme;
    }
  }

  toggle(): void {
    this.current = this.current === 'dark' ? 'light' : 'dark';
  }

  /** Applied from an effect, so every change reaches the DOM and storage. */
  apply(): void {
    document.documentElement.dataset.theme = this.current;
    localStorage.setItem(STORAGE_KEY, this.current);
  }
}
