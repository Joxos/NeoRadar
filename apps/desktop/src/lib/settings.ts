import type { SettingsDto } from './types';

const DEFAULT_TEMPLATE = `我方 账号 {AllyAvgAccountWinrate} · 单船 {AllyAvgShipWinrate}  ｜  敌方 账号 {EnemyAvgAccountWinrate} · 单船 {EnemyAvgShipWinrate}
账号场均 {AllyAvgBattles} / {EnemyAvgBattles}  ｜  单船场均伤害 {AllyAvgShipDmg} / {EnemyAvgShipDmg}
数据来源：{DataSource} · 仅供参考`;

/** Mirrors the Rust `Settings::default` for the browser preview and form fallback. */
export const DEFAULT_SETTINGS: SettingsDto = {
  version: 1,
  gamePath: '',
  server: 'auto',
  secondaryServerEnabled: false,
  secondaryServer: 'ru',
  apiType: 'auto',
  proxyUrl: '',
  maxAttempts: 3,
  requestDelayMs: 100,
  shipNameLanguage: 'zh-cn',
  outputTemplate: DEFAULT_TEMPLATE,
  outputChunk: true,
  weightSolo: 5,
  weightDiv2: 2,
  weightDiv3: 1,
  shipMaxWeight: 20,
  shipBattlesAtMaxWeight: 60,
  theme: 'dark'
};
