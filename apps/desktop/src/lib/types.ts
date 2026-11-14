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

export type Side = 'ally' | 'enemy';
