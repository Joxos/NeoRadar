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

export function wrClass(value: number | null | undefined): string {
  return winrateColor(value) ? 'colored' : '';
}

/** Exact ApeRadar `ColorStyle=2` thresholds. */
export function winrateColor(value: number | null | undefined): string | null {
  if (value == null || Number.isNaN(value)) {
    return null;
  }
  const percent = value * 100;
  if (percent > 65) return '#A00DC5';
  if (percent > 60) return '#D042F3';
  if (percent > 56) return '#02C9B3';
  if (percent > 54) return '#318000';
  if (percent > 52) return '#44B300';
  if (percent > 49) return '#FFC71F';
  if (percent > 47) return '#FE7903';
  if (percent >= 0) return '#FE0E00';
  return null;
}

export function winrateTextColor(background: string): string {
  const hex = background.replace('#', '');
  const r = parseInt(hex.slice(0, 2), 16) / 255;
  const g = parseInt(hex.slice(2, 4), 16) / 255;
  const b = parseInt(hex.slice(4, 6), 16) / 255;
  const luminance = 0.2126 * r + 0.7152 * g + 0.0722 * b;
  return luminance > 0.52 ? '#101418' : '#F7F9FB';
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

const WATCH_ICONS: Record<WatchStatus, string> = {
  none: '',
  positive:
    '<svg viewBox="0 0 16 16"><path d="M8 1.8 13 3v4.2c0 3.3-2.2 5.7-5 6.9-2.8-1.2-5-3.6-5-6.9V3l5-1.2z"/><path d="m5.6 7.8 1.6 1.6 3.2-3.2"/></svg>',
  negative:
    '<svg viewBox="0 0 16 16"><path d="M4 14V3M4 3h8l-2 3 2 3H4"/></svg>',
  cheater:
    '<svg viewBox="0 0 16 16"><path d="M8 2 14.6 13H1.4L8 2z"/><path d="M8 6v3.2M8 11.4v.2"/></svg>'
};

export function normalizeWatchStatus(status: string): WatchStatus {
  return status === 'positive' || status === 'negative' || status === 'cheater'
    ? status
    : 'none';
}

export function watchLabel(status: string): string {
  return WATCH_LABELS[normalizeWatchStatus(status)];
}

export function watchIcon(status: string): string {
  return WATCH_ICONS[normalizeWatchStatus(status)];
}

export function teamLabel(side: Side): string {
  return side === 'ally' ? '我方' : '敌方';
}

export function battleTypeLabel(value: string): string {
  const labels: Record<string, string> = {
    RandomBattle: '随机战',
    Ranked: '排位战',
    RankedBattle: '排位战',
    Cooperative: '联合作战',
    ClanBattle: '军团战',
    Brawl: '头等舱'
  };
  return labels[value] ?? value;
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

export function shipClassColor(shipClass: string): string {
  const colors: Record<string, string> = {
    BB: '#d9a25f',
    CA: '#7fb2e5',
    DD: '#7fd1a6',
    CV: '#c792ea',
    SS: '#9aa7b4'
  };
  return colors[shipClass] ?? '#9aa7b4';
}

const ROMAN = ['I', 'II', 'III', 'IV', 'V', 'VI', 'VII', 'VIII', 'IX', 'X'];

export function tierLabel(tier: number): string {
  return ROMAN[tier - 1] ?? String(tier);
}

