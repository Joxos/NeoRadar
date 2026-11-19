import type { SettingsDto } from './types';

/** Mirrors the Rust `Settings::default` for the browser preview and form fallback. */
export const DEFAULT_SETTINGS: SettingsDto = {
  gamePath: '',
  server: 'auto',
  secondaryServerEnabled: false,
  secondaryServer: 'ru',
  apiType: 'auto',
  proxyUrl: '',
  maxAttempts: 3,
  requestDelayMs: 100,
  shipNameLanguage: 'zh-cn'
};
