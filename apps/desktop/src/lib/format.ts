import { gameText } from './state/gameAssets.svelte';
import type { PlayerDto, Side, StatDto } from './types';

export function known(stat: StatDto | null | undefined): number | null {
  if (!stat || stat.state !== 'known' || typeof stat.value !== 'number') {
    return null;
  }
  return stat.value;
}

export function pct(value: number | null | undefined, digits = 1): string {
  if (value == null || Number.isNaN(value)) {
    return '—';
  }
  return `${(value * 100).toFixed(digits)}%`;
}

export function num(value: number | null | undefined): string {
  if (value == null || Number.isNaN(value)) {
    return '—';
  }
  return new Intl.NumberFormat('en-US').format(Math.round(value));
}

export function deltaLabel(delta: number | null): string {
  if (delta == null || Number.isNaN(delta)) {
    return '—';
  }
  return `${delta >= 0 ? '+' : ''}${delta.toFixed(1)} pt`;
}

/** Exact ApeRadar `ColorStyle=2` thresholds, highest band first. */
const WINRATE_BANDS: ReadonlyArray<readonly [number, string]> = [
  [65, '#A00DC5'],
  [60, '#D042F3'],
  [56, '#02C9B3'],
  [54, '#318000'],
  [52, '#44B300'],
  [49, '#FFC71F'],
  [47, '#FE7903'],
  [0, '#FE0E00']
];

export function winrateColor(value: number | null | undefined): string | null {
  if (value == null || Number.isNaN(value)) {
    return null;
  }
  const percent = value * 100;
  for (const [threshold, color] of WINRATE_BANDS) {
    if (percent > threshold || (threshold === 0 && percent >= 0)) {
      return color;
    }
  }
  return null;
}

export function statColor(value: number | null | undefined): string {
  return winrateColor(value) ?? 'var(--text-3)';
}

export function winrateTextColor(background: string): string {
  const hex = background.replace('#', '');
  const r = parseInt(hex.slice(0, 2), 16) / 255;
  const g = parseInt(hex.slice(2, 4), 16) / 255;
  const b = parseInt(hex.slice(4, 6), 16) / 255;
  const luminance = 0.2126 * r + 0.7152 * g + 0.0722 * b;
  return luminance > 0.52 ? '#101418' : '#F7F9FB';
}

export type TagKind = 'none' | 'low' | 'unicum' | 'hidden';

export interface PlayerTag {
  kind: TagKind;
  icon: string;
  label: string;
  background: string;
  color: string;
}

const TAG_KINDS: Record<TagKind, { icon: string; label: string }> = {
  none: { icon: '', label: '未分类' },
  low: { icon: '🐵', label: '偏低' },
  unicum: { icon: '🏅', label: '优秀' },
  hidden: { icon: '🚫', label: '隐藏战绩' }
};

const HIDDEN_TAG_BACKGROUND = '#6F7D8E';

/** One tag definition shared by the roster, results and copy templates. */
export function tagOf(player: PlayerDto): PlayerTag {
  const winrate = known(player.stats.account.winrate);
  const battles = known(player.stats.account.battles) ?? 0;
  let kind: TagKind = 'none';
  if (player.hidden) {
    kind = 'hidden';
  } else if (winrate != null && winrate * 100 <= 47) {
    kind = 'low';
  } else if (winrate != null && winrate * 100 > 58 && battles >= 500) {
    kind = 'unicum';
  }

  const background =
    kind === 'hidden' ? HIDDEN_TAG_BACKGROUND : (winrateColor(winrate) ?? HIDDEN_TAG_BACKGROUND);
  return {
    kind,
    ...TAG_KINDS[kind],
    background,
    color: winrateTextColor(background)
  };
}

export function clanPrefix(player: PlayerDto): string {
  return player.clanTag ? `[${player.clanTag}]` : '';
}

/** Clan tag color as sent by the game server (`clanExtended.color`). */
export function clanColorStyle(color: number | null | undefined): string | undefined {
  return color == null ? undefined : `#${(color >>> 0).toString(16).padStart(6, '0')}`;
}

export function playerLabel(player: PlayerDto): string {
  const clan = clanPrefix(player);
  return clan ? `${clan} ${player.name}` : player.name;
}

/** Same sentence shape as ApeRadar's copy-player-statistics template, minus the promo line. */
export function formatPlayerStats(player: PlayerDto): string {
  const clan = player.clanTag ? `[${player.clanTag}] ` : '';
  const integer = (value: number | null, fallback = ' - ') =>
    value == null ? fallback : value.toFixed(0);
  const percent = (value: number | null, fallback = ' - ') =>
    value == null ? fallback : `${(value * 100).toFixed(2)}%`;
  const accountBattles = known(player.stats.account.battles);
  const accountWinrate = known(player.stats.account.winrate);
  const shipBattles = known(player.stats.ship.battles);
  const shipWinrate = known(player.stats.ship.winrate);
  const shipDmg = known(player.stats.ship.avgDmg);

  return `${clan}${player.name}（${player.ship.name}），账号${integer(accountBattles)}场 ${percent(accountWinrate)}胜率，单船${integer(shipBattles)}场 ${percent(shipWinrate)}胜率 ${integer(shipDmg)}场均。`;
}

export type WatchStatus = 'none' | 'positive' | 'negative' | 'cheater';

const WATCH_LABELS: Record<WatchStatus, string> = {
  none: '无',
  positive: '正向关注',
  negative: '负向关注',
  cheater: '作弊嫌疑'
};

export function normalizeWatchStatus(status: string): WatchStatus {
  return status === 'positive' || status === 'negative' || status === 'cheater'
    ? status
    : 'none';
}

export function watchLabel(status: string): string {
  return WATCH_LABELS[normalizeWatchStatus(status)];
}

export function teamLabel(side: Side): string {
  return gameText(side === 'ally' ? 'IDS_ALLY_TEAM' : 'IDS_BATTLE_STATS_ENEMIES') ?? '';
}

const BATTLE_TYPE_KEYS: Record<string, string> = {
  pvp: 'IDS_RANDOMBATTLE',
  RandomBattle: 'IDS_RANDOMBATTLE',
  Ranked: 'IDS_RANKEDBATTLE',
  RankedBattle: 'IDS_RANKEDBATTLE',
  Cooperative: 'IDS_COOPERATIVEBATTLE',
  ClanBattle: 'IDS_CLANBATTLE',
  Brawl: 'IDS_BRAWLBATTLE',
  EventBattle: 'IDS_EVENTBATTLE'
};

export function battleTypeLabel(value: string): string {
  const key = BATTLE_TYPE_KEYS[value];
  return (key ? gameText(key) : undefined) ?? value;
}

/** Replay metadata stores maps as `spaces/50_Gold_harbor`; the client localizes them. */
export function mapLabel(value: string | null | undefined): string {
  const tail = value?.split('/').pop() ?? '';
  if (!tail) {
    return '';
  }
  return gameText(`IDS_SPACES/${tail}`) ?? (tail.replace(/^\d+_/, '').replaceAll('_', ' ') || tail);
}

export function elapsedSince(startedAt: string | null, now: number): string {
  if (!startedAt) {
    return '—';
  }
  const started = Date.parse(startedAt);
  if (!Number.isFinite(started)) {
    return '—';
  }
  const seconds = Math.max(0, Math.floor((now - started) / 1000));
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  const rest = seconds % 60;
  const pad = (value: number) => value.toString().padStart(2, '0');
  return hours > 0 ? `${hours}:${pad(minutes)}:${pad(rest)}` : `${pad(minutes)}:${pad(rest)}`;
}

const ROMAN = ['I', 'II', 'III', 'IV', 'V', 'VI', 'VII', 'VIII', 'IX', 'X', '★'];

export function tierLabel(tier: number): string {
  return ROMAN[tier - 1] ?? String(tier);
}
