import type { BattlefieldDto, ResultTab } from './types';

/**
 * Dev/preview switches carried in the query string. They only affect the
 * Vite browser preview; the packaged Tauri app never sets them.
 */
export interface PreviewOptions {
  skipSetup: boolean;
  empty: boolean;
  showResults: boolean;
  resultTab: ResultTab | null;
  showSettings: boolean;
  showMenu: boolean;
  theme: 'dark' | 'light' | null;
}

export function readPreviewOptions(search: string = location.search): PreviewOptions {
  const params = new URLSearchParams(search);
  return {
    skipSetup: params.get('setup') === '0',
    empty: params.get('empty') === '1',
    showResults: params.get('results') === '1',
    resultTab: readResultTab(params.get('restab')),
    showSettings: params.get('settings') === '1',
    showMenu: params.get('menu') === '1',
    theme: readTheme(params.get('theme'))
  };
}

function readResultTab(value: string | null): ResultTab | null {
  if (value === 'overview') {
    return 'personal';
  }
  return value === 'personal' || value === 'team' || value === 'detailed' || value === 'economy'
    ? value
    : null;
}

function readTheme(value: string | null): 'dark' | 'light' | null {
  return value === 'dark' || value === 'light' ? value : null;
}

/** Browser-only fixture loader; the packaged app never shows the demo battle. */
export async function loadPreviewBattle(): Promise<BattlefieldDto> {
  const response = await fetch('/sample-battle.json');
  if (!response.ok) {
    throw new Error(`浏览器预览样例加载失败（HTTP ${response.status}）。`);
  }
  return (await response.json()) as BattlefieldDto;
}
