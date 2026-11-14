export type StatState = 'known' | 'hidden' | 'unavailable';

export interface StatDto {
  state: StatState;
  value: number | null;
}

export interface AccountDto {
  battles: StatDto;
  winrate: StatDto;
  avgExp: StatDto;
  avgDmg: StatDto;
}

export interface ShipStatsDto {
  battles: StatDto;
  winrate: StatDto;
  avgDmg: StatDto;
}

export interface PlayerStatsDto {
  account: AccountDto;
  ship: ShipStatsDto;
  soloWinrate: StatDto;
  div2Winrate: StatDto;
  div3Winrate: StatDto;
  weightedWinrate: StatDto;
}

export interface ShipDto {
  id: number;
  name: string;
  class: string;
  classLabel: string;
  tier: number;
}

export interface PlayerDto {
  accountId: number | null;
  name: string;
  clanTag: string | null;
  relation: string;
  server: string;
  ship: ShipDto;
  stats: PlayerStatsDto;
  watchStatus: string;
  hidden: boolean;
}

export interface AggregateDto {
  players: number;
  validPlayers: number;
  avgAccountWinrate: number | null;
  avgWeightedWinrate: number | null;
  avgBattles: number | null;
}

export interface BattlefieldDto {
  battleType: string;
  mapName: string | null;
  startedAt: string | null;
  server: string;
  allies: PlayerDto[];
  enemies: PlayerDto[];
  allyAggregate: AggregateDto;
  enemyAggregate: AggregateDto;
  outputText: string;
  dataSource: string;
}

export interface AppInfoDto {
  version: string;
  productName: string;
}

export interface SettingsDto {
  version: number;
  gamePath: string;
  server: string;
  secondaryServerEnabled: boolean;
  secondaryServer: string;
  apiType: string;
  proxyUrl: string;
  maxAttempts: number;
  requestDelayMs: number;
  shipNameLanguage: string;
  outputTemplate: string;
  outputAutoCopy: boolean;
  outputChunk: boolean;
  apeWinrateThreshold: number;
  apeBattleThreshold: number;
  unicumWinrateThreshold: number;
  unicumBattleThreshold: number;
  weightSolo: number;
  weightDiv2: number;
  weightDiv3: number;
  shipMaxWeight: number;
  shipBattlesAtMaxWeight: number;
  theme: string;
}

export type BattlePhase = 'idle' | 'loading' | 'ready' | 'error';

export interface BattleStateEvent {
  phase: string;
  message: string | null;
}

export interface ToastEvent {
  level: string;
  message: string;
}

export type Side = 'ally' | 'enemy';
