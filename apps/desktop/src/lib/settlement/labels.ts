import { battleTypeLabel, mapLabel } from '../format';
import type { RibbonCountDto } from '../types';
import { gameText } from '../state/gameAssets.svelte';

/**
 * Settlement labels. Game-owned wording is not stored here: every label is a
 * client localization key looked up in the extracted asset bundle
 * (`gameText`), so the app keeps only key names, ids and formatting rules.
 * Without the bundle these labels are empty; the app never invents game text.
 */

/** Client string from the bundle; empty when the bundle has no such key. */
export function gt(key: string): string {
  return gameText(key) ?? '';
}

export const mapDisplayLabel = mapLabel;

export function battleLabel(value: string | null | undefined): string {
  return value ? battleTypeLabel(value) : '';
}

/**
 * `commonList[4]` is the client's finish-reason id; the [victory, defeat]
 * pair points at the client's own sentence for that reason. Unknown ids stay
 * blank instead of guessing wording.
 */
const FINISH_REASON_KEYS: Record<number, [string, string]> = {
  1: ['IDS_BATTLE_STATS_ENEMIES_SUNK', 'IDS_BATTLE_STATS_ALLIES_SUNK'],
  9: [
    'IDS_BATTLE_STATS_ALLIES_TECHNICAL_RESULTS',
    'IDS_BATTLE_STATS_ENEMIES_TECHNICAL_RESULTS'
  ],
  10: [
    'IDS_BATTLE_STATS_ALLIES_PVE_MISSION_SUCCEEDED',
    'IDS_BATTLE_STATS_ALLIES_PVE_MISSION_FAILED'
  ],
  12: [
    'IDS_BATTLE_STATS_ALLIES_PVE_MISSION_SUCCEEDED',
    'IDS_BATTLE_STATS_ALLIES_PVE_MISSION_FAILED'
  ],
  13: ['IDS_BATTLE_STATS_ALLIES_MISSION_COMPLETE', 'IDS_BATTLE_STATS_ENEMIES_MISSION_COMPLETE']
};

export function finishReasonText(reason: number | null, won: boolean | null): string {
  const keys = reason == null ? undefined : FINISH_REASON_KEYS[reason];
  return keys ? gt(won === true ? keys[0] : keys[1]) : '';
}

const SHIP_CLASS_KEYS: Record<string, string> = {
  BB: 'IDS_BATTLESHIP',
  CA: 'IDS_CRUISER',
  DD: 'IDS_DESTROYER',
  CV: 'IDS_AIRCARRIER',
  SS: 'IDS_SUBMARINE'
};

export function shipClassLabel(code: string): string {
  const key = SHIP_CLASS_KEYS[code];
  return key ? gt(key) : '';
}

/** `RIBBON_FRAG` -> `IDS_RIBBON_RIBBON_FRAG`; falls back to the raw key. */
export function ribbonLabel(key: string): string {
  return gameText(`IDS_RIBBON_RIBBON_${key}`) ?? key;
}

/** Damage-source row label from its client key (empty when none exists). */
export function damageLineLabel(labelKey: string): string {
  return labelKey ? gt(labelKey) : '';
}

/** The client prints date first: `16.11.2026  23:56`. */
export function startTimeLabel(unix: number | null): string {
  if (unix == null) {
    return '—';
  }
  const date = new Date(unix * 1000);
  const pad = (value: number) => value.toString().padStart(2, '0');
  return `${pad(date.getDate())}.${pad(date.getMonth() + 1)}.${date.getFullYear()}  ${pad(date.getHours())}:${pad(date.getMinutes())}`;
}

export function clockLabel(seconds: number | null | undefined): string {
  if (seconds == null || !Number.isFinite(seconds)) {
    return '—';
  }
  const total = Math.max(0, Math.round(seconds));
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const rest = total % 60;
  const pad = (value: number) => value.toString().padStart(2, '0');
  return hours > 0 ? `${hours}:${pad(minutes)}:${pad(rest)}` : `${minutes}:${pad(rest)}`;
}

export function distanceLabel(distance: number): string {
  // The replay stores this field in kilometres (39.78 in the checked sample).
  return `${distance.toFixed(2)} 公里`;
}

/** The game groups thousands with a space, e.g. `131 688`. */
export function intText(value: number | null | undefined): string {
  if (value == null || Number.isNaN(value)) {
    return '—';
  }
  const rounded = Math.round(value);
  return new Intl.NumberFormat('en-US').format(rounded).replaceAll(',', ' ');
}

export function pairText(hits: number, damage: number): string {
  return `${intText(hits)} / ${intText(damage)}`;
}

export function percentText(percent: number, signed = false): string {
  const rounded = Math.round(percent);
  const sign = signed && rounded > 0 ? '+' : '';
  return `${sign}${rounded}%`;
}

/**
 * The client renders the battle-performance ribbon row in the order of its
 * `personal.ribbons` array, which the obfuscated data layer builds — the
 * ordering rule is not present in any unpackable file (报告：未知). The six
 * ribbons of the one captured in-game sample keep their observed relative
 * order below; everything else is appended in replay data order and its
 * in-game position is unknown.
 */
const OBSERVED_RIBBON_ORDER = [
  'RIBBON_ASSIST',
  'RIBBON_BURN',
  'RIBBON_DETECTED',
  'RIBBON_MAIN_CALIBER',
  'RIBBON_PLANE',
  'RIBBON_BASE_DEFENSE'
];

export function performanceRibbons(ribbons: RibbonCountDto[]): RibbonCountDto[] {
  const earned = ribbons.filter((ribbon) => ribbon.count > 0);
  const known = OBSERVED_RIBBON_ORDER.map(
    (key) => earned.find((ribbon) => ribbon.key === key)
  ).filter((ribbon): ribbon is RibbonCountDto => Boolean(ribbon));
  return [...known, ...earned.filter((ribbon) => !OBSERVED_RIBBON_ORDER.includes(ribbon.key))];
}