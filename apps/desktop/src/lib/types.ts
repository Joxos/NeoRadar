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

/** One Mark of Excellence (卓越印记) of a ship. */
export interface MoeMarkDto {
  grade: number;
  percent: number | null;
  battlesLeft: number | null;
  receivedDate: number | null;
}

export interface MarkOfExcellenceDto {
  personal: MoeMarkDto | null;
  division: MoeMarkDto | null;
}

export interface PlayerDto {
  accountId: number | null;
  name: string;
  clanTag: string | null;
  clanColor: number | null;
  masterySign: string | null;
  markOfExcellence: MarkOfExcellenceDto | null;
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

export interface BattleProgressEvent {
  stage: string;
  done: number;
  total: number;
  message: string;
}

export type LogLevel = 'info' | 'success' | 'warn' | 'error';

export interface LogEntry {
  level: LogLevel;
  message: string;
}

export interface BattleEndedEvent {
  replayPath: string;
}

export interface BattleAchievementDto {
  id: number;
  count: number;
}

export interface WeaponReportDto {
  hits: number;
  damage: number;
  shots: number;
}

export interface BatteryReportDto {
  hits: number;
  damage: number;
  shots: number;
  he: WeaponReportDto;
  ap: WeaponReportDto;
  sap: WeaponReportDto;
}

export interface AirstrikeReportDto {
  hits: number;
  damage: number;
  bombsReleased: number;
  depth: WeaponReportDto;
  bombs: WeaponReportDto;
  torpedoes: WeaponReportDto;
  rockets: WeaponReportDto;
  skip: WeaponReportDto;
}

export interface CounterReportDto {
  count: number;
  damage: number;
}

export interface DamageLineDto {
  key: string;
  label: string;
  hits: number;
  damage: number;
}

export interface ReceivedReportDto {
  total: number;
  guns: BatteryReportDto;
  torpedoes: WeaponReportDto;
  bombs: WeaponReportDto;
  torpedoBombs: WeaponReportDto;
  rockets: WeaponReportDto;
  skipBombs: WeaponReportDto;
  depthBombs: WeaponReportDto;
  fire: CounterReportDto;
  flood: CounterReportDto;
  ramDamage: number;
  other: DamageLineDto[];
  modules: number;
  aaModules: number;
  planesLost: number;
}

export interface InteractionReportDto {
  accountId: number;
  damage: number;
  hits: number;
  killed: boolean;
}

export interface KillerReportDto {
  accountId: number;
  /** Per-battle vehicle entity id; the ship type is resolved from the roster. */
  vehicleId: number;
  weapon: number;
}

export interface RibbonCountDto {
  key: string;
  label: string;
  count: number;
}

export interface SelfReportDto {
  damage: number;
  mainBattery: BatteryReportDto;
  secondary: BatteryReportDto;
  torpedo: WeaponReportDto;
  airstrike: AirstrikeReportDto;
  fire: CounterReportDto;
  flood: CounterReportDto;
  ramDamage: number;
  otherDamage: number;
  otherRemainder: number;
  extraDamage: DamageLineDto[];
  damageToPlanes: number;
  damageAirDefense: number;
  damagePlanesByPlane: number;
  shipsKilled: number;
  shipsDamaged: number;
  planesKilled: number;
  planesKilledByShip: number;
  planesKilledByPlane: number;
  scoutingDamage: number;
  potentialDamage: number;
  planesSpotted: number;
  capturePoints: number;
  teamCapturePoints: number;
  defensePoints: number;
  teamDefensePoints: number;
  victoryPoints: number;
  lifeTimeSec: number;
  distance: number;
  received: ReceivedReportDto;
  ribbons: RibbonCountDto[];
  interactions: InteractionReportDto[];
  killer: KillerReportDto | null;
  achievements: BattleAchievementDto[];
}

export interface BonusLineDto {
  label: string;
  percent: number;
  amount: number;
}

export interface ExpenseLineDto {
  label: string;
  percent: number | null;
  amount: number;
}

export interface EconomyColumnDto {
  premium: boolean;
  creditsEarned: number;
  creditsBonus: number;
  creditsGross: number;
  creditBonusLines: BonusLineDto[];
  expenseLines: ExpenseLineDto[];
  expensesTotal: number;
  creditsNet: number;
  shipExpEarned: number;
  shipExpBonus: number;
  shipExpTotal: number;
  shipBonusLines: BonusLineDto[];
  freeExpTotal: number;
  crewExpEarned: number;
  crewExpBonus: number;
  crewExpTotal: number;
  eliteCommanderExp: number;
}

export interface EconomySummaryDto {
  credits: number;
  shipExp: number;
  freeExp: number;
  crewExp: number;
  eliteCommanderExp: number;
}

export interface BattleEconomyDto {
  premiumType: number;
  activePremium: boolean;
  baseCredits: number;
  baseExp: number;
  creditPenalty: number;
  creditCompensation: number;
  expPenalty: number;
  creditsBonusRatio: number;
  shipExpBonusRatio: number;
  freeExpBonusRatio: number;
  crewExpBonusRatio: number;
  freeExpFactor: number;
  premiumCreditsFactor: number;
  premiumExpFactor: number;
  columns: EconomyColumnDto[];
  personal: EconomySummaryDto;
}

export interface BattleResultPlayerDto {
  accountId: number;
  name: string;
  clanTag: string | null;
  clanColor: number | null;
  masterySign: string | null;
  markOfExcellence: MarkOfExcellenceDto | null;
  teamId: number;
  ally: boolean;
  selfPlayer: boolean;
  ship: ShipDto;
  damage: number;
  kills: number;
  /** Includes the win bonus in this client build (team report column). */
  exp: number;
  /** Pre-bonus value. */
  rawExp: number;
  isAlive: boolean;
  maxHealth: number;
  remainedHp: number;
  lifeTimeSec: number;
  distance: number;
  capturePoints: number;
  droppedCapturePoints: number;
  scoutingDamage: number;
  planesKilled: number;
  achievements: BattleAchievementDto[];
}

export interface BattleResultsDto {
  accountId: number;
  winnerTeamId: number | null;
  durationSec: number | null;
  startTime: number | null;
  finishReason: number | null;
  gameMode: number | null;
  won: boolean | null;
  selfTeamId: number | null;
  mapName: string | null;
  battleType: string | null;
  players: BattleResultPlayerDto[];
  selfReport: SelfReportDto | null;
  economy: BattleEconomyDto | null;
}

export type Side = 'ally' | 'enemy';

export type ResultTab = 'personal' | 'team' | 'detailed' | 'economy';

/** One unpacked game asset (unified representation; never written to disk). */
export interface GameAssetDto {
  mime: string;
  data: string;
}

/** Everything the UI needs from the game client for one battle. */
export interface GameAssetsDto {
  available: boolean;
  note: string | null;
  shipIcons: Record<string, GameAssetDto>;
  shipDeadIcons: Record<string, GameAssetDto>;
  classIcons: Record<string, GameAssetDto>;
  teamIcons: Record<string, GameAssetDto>;
  ribbonIcons: Record<string, GameAssetDto>;
  achievementIcon: GameAssetDto | null;
  achievementIcons: Record<string, GameAssetDto>;
  achievementNames: Record<string, string>;
  achievementTypes: Record<string, string>;
  achievementDescriptions: Record<string, string>;
  achievementRestrictions: Record<string, string>;
  masteryIcons: Record<string, GameAssetDto>;
  moeIcons: Record<string, GameAssetDto>;
  texts: Record<string, string>;
}

export interface MoeAssetRequest {
  division: boolean;
  grade: number;
  nation: string;
}

export interface GameAssetsRequest {
  shipIds: number[];
  achievementIds: number[];
  ribbonKeys: string[];
  masterySigns: string[];
  moeMarks: MoeAssetRequest[];
}
