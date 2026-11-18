import type { RibbonCountDto } from '../types';

/**
 * Settlement-only labels. The game shows these four pages in Chinese on the
 * CN client; the app keeps the same wording so a replay can be compared with
 * the in-game screen line by line.
 */

const MAP_LABELS: Record<string, string> = {
  '00_CO_OCEAN': '无尽之海',
  '14_ATLANTIC': '阿特拉斯海',
  '15_NE_NORTH': '刺刀峡湾',
  '17_NA_FAULT_LINE': '海神之击',
  '18_NE_ICE_ISLANDS': '冰海追击',
  '20_NE_TWO_BROTHERS': '双峰海峡',
  '23_SHARDS': '破碎之地',
  '28_NAVAL_MISSION': '沙漠之泪',
  '35_NE_NORTH_WINTER': '北极之光',
  '42_NEIGHBORS': '隔海相望',
  '44_PATH_WARRIOR': '勇士之路',
  '46_ESTUARY': '河口之争',
  '47_SLEEPING_GIANT': '沉睡的巨人',
  '50_GOLD_HARBOR': '多崖之港',
  '52_BRITAIN': '阿尔法碰撞区',
  '53_SHORESIDE': '北方水域',
  '55_SEYCHELLES': '绿意群岛',
  '56_ANGELWINGS': '鬼门关',
  'E15_BERMUDA_TRIANGLE_2': '阴森群岛',
  'R01_MILITARY_NAVIGATION': '还击'
};

export function mapDisplayLabel(value: string | null | undefined): string {
  if (!value) {
    return '未知地图';
  }
  const tail = value.split('/').pop() ?? value;
  const key = tail.toUpperCase();
  return MAP_LABELS[key] ?? tail.replace(/^\d+_/, '').replaceAll('_', ' ');
}

const BATTLE_TYPE_LABELS: Record<string, string> = {
  pvp: '标准战斗',
  RandomBattle: '标准战斗',
  Cooperative: '联合作战',
  RankedBattle: '排名战',
  Ranked: '排名战',
  ClanBattle: '军团战',
  Brawl: '头等舱',
  EventBattle: '活动战斗'
};

export function battleLabel(value: string | null | undefined): string {
  return value ? (BATTLE_TYPE_LABELS[value] ?? value) : '战斗';
}

/**
 * `commonList[4]` is the client's finish reason id. Only 13 is confirmed by
 * the checked-in screenshot; the rest come from the same localization family
 * and are used as best-effort labels for the other 29 replays.
 */
export function finishReasonText(reason: number | null, won: boolean | null): string {
  const victory = won === true;
  switch (reason) {
    case 1:
      return victory ? '所有敌方战舰都被击毁。' : '我方所有战舰都被击毁。';
    case 9:
      return victory ? '我方队伍积分获胜。' : '对方队伍积分获胜。';
    case 10:
    case 12:
      return victory ? '我们的队伍已完成主要任务。' : '我们的队伍没有完成主要任务。';
    case 13:
      return victory ? '我方队伍已完成任务。' : '敌方队伍已完成任务。';
    default:
      return victory ? '我方队伍获胜。' : '敌方队伍获胜。';
  }
}

const WEAPON_LABELS: Record<number, string> = {
  0: '击毁',
  1: '主炮组',
  2: '副炮组',
  3: '鱼雷',
  4: '炸弹',
  5: '鱼雷',
  6: '火灾',
  7: '冲撞',
  8: '击毁',
  9: '进水',
  10: '友军伤害惩罚',
  11: '水雷',
  13: '深水炸弹',
  14: '火箭',
  20: '天气条件',
  21: '传送门',
  22: '炸弹',
  23: '震波武器',
  24: '强酸',
  25: '高弹速炮弹',
  27: '传送门',
  29: '鱼雷',
  30: '癫狂减益',
  31: '亚原子粒子脉冲',
  32: '高能脉冲',
  33: '光子脉冲',
  34: '光子鱼雷',
  35: '导弹'
};

export function killWeaponLabel(weapon: number): string {
  return WEAPON_LABELS[weapon] ?? '击毁';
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

export function signedIntText(value: number): string {
  return value > 0 ? `+${intText(value)}` : intText(value);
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
