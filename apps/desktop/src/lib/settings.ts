import type { SettingsDto } from './types';

const DEFAULT_TEMPLATE = `我方 加权 {AllyAvgWeightedWinrate} · 均场 {AllyAvgBattles}  ｜  敌方 加权 {EnemyAvgWeightedWinrate} · 均场 {EnemyAvgBattles}
我方上等马：{AllyUnicumList}。我方下等马：{AllyApeList}。我方隐藏马：{AllyHiddenList}。
敌方上等马：{EnemyUnicumList}。敌方下等马：{EnemyApeList}。敌方隐藏马：{EnemyHiddenList}。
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
  outputAutoCopy: true,
  outputChunk: true,
  apeWinrateThreshold: 47,
  apeBattleThreshold: 0,
  unicumWinrateThreshold: 58,
  unicumBattleThreshold: 500,
  weightSolo: 5,
  weightDiv2: 2,
  weightDiv3: 1,
  shipMaxWeight: 20,
  shipBattlesAtMaxWeight: 60,
  theme: 'dark'
};
