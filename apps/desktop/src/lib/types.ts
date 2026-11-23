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
}

export interface ShipDto {
  id: number;
  name: string;
  class: string;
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
  avgAccountWinrate: number | null;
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
  dataSource: string;
}

export interface AppInfoDto {
  version: string;
  productName: string;
}

export interface SettingsDto {
  gamePath: string;
  apiType: string;
  proxyUrl: string;
  maxAttempts: number;
  requestDelayMs: number;
  shipNameLanguage: string;
}

export const BATTLE_PHASE = {
  Idle: 'idle',
  Loading: 'loading',
  Ready: 'ready',
  Historical: 'historical',
  Ended: 'ended',
  Error: 'error'
} as const;

export type BattlePhase = (typeof BATTLE_PHASE)[keyof typeof BATTLE_PHASE];

export const BATTLE_PROGRESS_STAGE = {
  Source: 'source',
  Stats: 'stats',
  Done: 'done'
} as const;

export type BattleProgressStage =
  (typeof BATTLE_PROGRESS_STAGE)[keyof typeof BATTLE_PROGRESS_STAGE];

export interface BattleStateEvent {
  phase: BattlePhase;
  message: string | null;
}

export interface BattleProgressEvent {
  stage: BattleProgressStage;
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
  labelKey: string;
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
  /** Damage source id; the UI looks up the client's `IDS_BATTLE_STATS_DAMAGED_BY_<weapon>`. */
  weapon: number;
}

export interface RibbonCountDto {
  /** `RIBBON_*` key; the label is `IDS_RIBBON_RIBBON_<key>` in the bundle. */
  key: string;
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
  /** Client localization key for the row name. */
  labelKey: string;
  /** `true` renders `+N% <name>`, `false` renders `<name> +N%`. */
  percentFirst: boolean;
  percent: number;
  amount: number;
}

export interface ExpenseLineDto {
  /** Client localization key for the row label. */
  labelKey: string;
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
  divisionId: number | null;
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
  shipIcons: Record<string, GameAssetDto>;
  shipDeadIcons: Record<string, GameAssetDto>;
  classIcons: Record<string, GameAssetDto>;
  teamIcons: Record<string, GameAssetDto>;
  ribbonIcons: Record<string, GameAssetDto>;
  achievementIcon: GameAssetDto | null;
  achievementIcons: Record<string, GameAssetDto>;
  achievementNames: Record<string, string>;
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
