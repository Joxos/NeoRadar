import type { Side } from './types';

export type BalanceMetric = 'accountWinrate' | 'shipWinrate' | 'shipAvgDmg';

export const BALANCE_METRICS: { key: BalanceMetric; label: string }[] = [
  { key: 'accountWinrate', label: '账号胜率' },
  { key: 'shipWinrate', label: '单船胜率' },
  { key: 'shipAvgDmg', label: '单船场均' }
];

export interface MetricPoint {
  key: string;
  value: number;
  label: string;
}

export interface ChartPoint {
  key: string;
  x: number;
  y: number;
  side: Side;
  value: number;
  label: string;
}

export interface ChartTick {
  y: number;
  label: string;
}

export interface BalanceLineChart {
  width: number;
  height: number;
  padX: number;
  plotTop: number;
  plotBottom: number;
  axisY: number;
  allyPath: string;
  enemyPath: string;
  allyPoints: ChartPoint[];
  enemyPoints: ChartPoint[];
  yTicks: ChartTick[];
  metricLabel: string;
}

const PERCENT_MIN_SPAN = 6;
const DAMAGE_STEP = 10_000;

/**
 * Two line series over player rank. Each team is sorted ascending before
 * calling this function; the leftmost point is the lowest value on that team.
 */
export function buildBalanceLineChart(
  ally: MetricPoint[],
  enemy: MetricPoint[],
  metric: BalanceMetric,
  measuredWidth = 400,
  measuredHeight = 320
): BalanceLineChart {
  const width = Math.max(240, measuredWidth);
  const height = Math.max(180, measuredHeight);
  const padX = Math.max(10, Math.min(20, width * 0.035));
  const plotTop = 18;
  const plotBottom = 30;
  const axisY = height - plotBottom;
  const plotHeight = Math.max(60, axisY - plotTop);
  const values = [...ally, ...enemy].map((point) => point.value);
  const domain =
    metric === 'shipAvgDmg' ? damageDomain(values) : percentDomain(values);
  const count = Math.max(ally.length, enemy.length);
  const metricLabel = BALANCE_METRICS.find((item) => item.key === metric)?.label ?? metric;

  const xFor = (index: number): number => {
    if (count <= 1) {
      return width / 2;
    }
    return padX + (index / (count - 1)) * (width - padX * 2);
  };
  const yFor = (value: number): number => {
    const ratio = (value - domain.min) / (domain.max - domain.min || 1);
    return plotTop + (1 - Math.min(1, Math.max(0, ratio))) * plotHeight;
  };

  const allyPoints = toChartPoints(ally, 'ally', xFor, yFor);
  const enemyPoints = toChartPoints(enemy, 'enemy', xFor, yFor);

  return {
    width,
    height,
    padX,
    plotTop,
    plotBottom,
    axisY,
    allyPath: pointsPath(allyPoints),
    enemyPath: pointsPath(enemyPoints),
    allyPoints,
    enemyPoints,
    yTicks: buildYAxis(domain, metric, yFor),
    metricLabel
  };
}

function toChartPoints(
  series: MetricPoint[],
  side: Side,
  xFor: (index: number) => number,
  yFor: (value: number) => number
): ChartPoint[] {
  return series.map((point, index) => ({
    key: point.key,
    x: xFor(index),
    y: yFor(point.value),
    side,
    value: point.value,
    label: point.label
  }));
}

function pointsPath(points: ChartPoint[]): string {
  return points
    .map((point, index) => {
      return `${index === 0 ? 'M' : 'L'} ${point.x.toFixed(1)} ${point.y.toFixed(1)}`;
    })
    .join(' ');
}

function percentDomain(values: number[]): { min: number; max: number } {
  const finite = values.filter((value) => Number.isFinite(value));
  if (finite.length === 0) {
    return { min: 40, max: 60 };
  }
  const dataMin = Math.min(...finite);
  const dataMax = Math.max(...finite);
  const padding = Math.max(1.2, (dataMax - dataMin) * 0.12);
  let min = Math.floor(dataMin - padding);
  let max = Math.ceil(dataMax + padding);
  if (max - min < PERCENT_MIN_SPAN) {
    const middle = (min + max) / 2;
    min = Math.floor(middle - PERCENT_MIN_SPAN / 2);
    max = Math.ceil(middle + PERCENT_MIN_SPAN / 2);
  }
  min = Math.max(0, min);
  max = Math.min(100, max);
  return { min, max };
}

function damageDomain(values: number[]): { min: number; max: number } {
  const finite = values.filter((value) => Number.isFinite(value) && value > 0);
  if (finite.length === 0) {
    return { min: 0, max: 100_000 };
  }
  const max = Math.max(...finite);
  return {
    min: 0,
    max: Math.max(DAMAGE_STEP, Math.ceil((max * 1.1) / DAMAGE_STEP) * DAMAGE_STEP)
  };
}

function buildYAxis(
  domain: { min: number; max: number },
  metric: BalanceMetric,
  yFor: (value: number) => number
): ChartTick[] {
  const steps = 4;
  return Array.from({ length: steps + 1 }, (_, index) => {
    const value = domain.min + ((domain.max - domain.min) * index) / steps;
    return {
      y: yFor(value),
      label: formatAxisValue(value, metric)
    };
  });
}

export function formatMetricValue(value: number, metric: BalanceMetric): string {
  if (metric === 'shipAvgDmg') {
    return Math.round(value).toLocaleString('zh-CN');
  }
  return `${value.toFixed(1)}%`;
}

function formatAxisValue(value: number, metric: BalanceMetric): string {
  if (metric === 'shipAvgDmg') {
    if (value <= 0) {
      return '0';
    }
    if (value >= 10_000) {
      return `${(value / 10_000).toFixed(1)}万`;
    }
    return `${Math.round(value / 1_000)}k`;
  }
  return `${value.toFixed(Number.isInteger(value) ? 0 : 1)}%`;
}
