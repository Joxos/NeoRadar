import type { Side, StatDto } from './types';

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
  if (value == null || Number.isNaN(value)) {
    return '';
  }
  const percent = value * 100;
  if (percent > 56.5) return 'elite';
  if (percent >= 52) return 'high';
  if (percent >= 48) return 'mid';
  return 'low';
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

