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
  nation: string;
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
  avgShipWinrate: number | null;
  avgShipDmg: number | null;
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
  outputChunk: boolean;
  weightSolo: number;
  weightDiv2: number;
  weightDiv3: number;
  shipMaxWeight: number;
  shipBattlesAtMaxWeight: number;
  theme: string;
}

export type BattlePhase = 'idle' | 'loading' | 'ready' | 'error' | 'ended';

export interface BattleStateEvent {
  phase: string;
  message: string | null;
}

export interface BattleEndedEvent {
  replayPath: string;
}

export interface BattleResultPlayerDto {
  accountId: number;
  name: string;
  clanTag: string | null;
  teamId: number;
  ally: boolean;
  selfPlayer: boolean;
  ship: ShipDto;
  damage: number;
  kills: number;
  exp: number;
  rawExp: number;
  isAlive: boolean;
  maxHealth: number;
  remainedHp: number;
  lifeTimeSec: number;
  distance: number;
  capturePoints: number;
  droppedCapturePoints: number;
  scoutingDamage: number;
}

export interface BattleEconomyDto {
  credits: number;
  creditsPenalty: number;
  expPenalty: number;
  exp: number;
  creditsCompensation: number;
}

export interface BattleResultsDto {
  winnerTeamId: number | null;
  durationSec: number | null;
  won: boolean | null;
  selfTeamId: number | null;
  mapName: string | null;
  battleType: string | null;
  players: BattleResultPlayerDto[];
  economy: BattleEconomyDto | null;
}

export interface GameShipNameDto {
  key: string;
  name: string;
}

export interface FieldIndexDto {
  name: string;
  index: number;
  source: string;
}

export interface GameDataReportDto {
  gamePath: string;
  clientVersion: string | null;
  build: string | null;
  locale: string | null;
  localizationFile: string | null;
  localizationEntries: number;
  shipNames: GameShipNameDto[];
  scriptsZip: string | null;
  fieldIndices: FieldIndexDto[];
  notes: string[];
}

export interface ToastEvent {
  level: string;
  message: string;
}

export type Side = 'ally' | 'enemy';
