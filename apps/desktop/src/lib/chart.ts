import type { Side } from './types';

export interface ChartDot {
  x: number;
  y: number;
  side: Side;
  label: string;
}

export interface ChartTick {
  x: number;
  value: number;
}

export interface BalanceChart {
  allyArea: string;
  enemyArea: string;
  allyLine: string;
  enemyLine: string;
  allyAvgX: number;
  enemyAvgX: number;
  dots: ChartDot[];
  ticks: ChartTick[];
}

const MIN = 38;
const MAX = 68;
const WIDTH = 400;
const BASE_Y = 160;
const AMPLITUDE = 78;
const PAD = 10;
const TICKS = [40, 45, 50, 55, 60, 65];

const xFor = (value: number): number =>
  PAD + ((value - MIN) / (MAX - MIN)) * (WIDTH - PAD * 2);

function average(values: number[]): number | null {
  if (values.length === 0) return null;
  return values.reduce((total, value) => total + value, 0) / values.length;
}

function kde(values: number[], sigma = 1.9, steps = 120): number[] {
  if (values.length === 0) {
    return new Array(steps).fill(0);
  }
  const result: number[] = [];
  for (let index = 0; index < steps; index += 1) {
    const x = MIN + ((MAX - MIN) * index) / (steps - 1);
    let density = 0;
    for (const value of values) {
      const distance = value - x;
      density += Math.exp(-(distance * distance) / (2 * sigma * sigma));
    }
    result.push(density / (values.length * sigma * Math.sqrt(2 * Math.PI)));
  }
  return result;
}

function normalize(values: number[]): number[] {
  const max = Math.max(...values, 1e-9);
  return values.map((value) => value / max);
}

function areaPath(normalized: number[], direction: 1 | -1): string {
  let path = `M ${xFor(MIN).toFixed(1)} ${BASE_Y}`;
  normalized.forEach((value, index) => {
    const x = xFor(MIN + ((MAX - MIN) * index) / (normalized.length - 1));
    const y = BASE_Y + direction * value * AMPLITUDE;
    path += ` L ${x.toFixed(1)} ${y.toFixed(1)}`;
  });
  path += ` L ${xFor(MAX).toFixed(1)} ${BASE_Y} Z`;
  return path;
}

function linePath(normalized: number[], direction: 1 | -1): string {
  return normalized
    .map((value, index) => {
      const x = xFor(MIN + ((MAX - MIN) * index) / (normalized.length - 1));
      const y = BASE_Y + direction * value * AMPLITUDE;
      return `${index === 0 ? 'M' : 'L'} ${x.toFixed(1)} ${y.toFixed(1)}`;
    })
    .join(' ');
}

export function buildBalanceChart(
  allyFractions: number[],
  enemyFractions: number[]
): BalanceChart {
  const allyValues = allyFractions.map((value) => value * 100);
  const enemyValues = enemyFractions.map((value) => value * 100);
  const allyDensity = normalize(kde(allyValues));
  const enemyDensity = normalize(kde(enemyValues));
  const allyAverage = average(allyValues);
  const enemyAverage = average(enemyValues);

  const dots: ChartDot[] = [];
  allyValues.forEach((value, index) => {
    dots.push({
      x: xFor(value),
      y: BASE_Y - 7 - (index % 3) * 2.4,
      side: 'ally',
      label: `我方 ${value.toFixed(1)}%`
    });
  });
  enemyValues.forEach((value, index) => {
    dots.push({
      x: xFor(value),
      y: BASE_Y + 7 + (index % 3) * 2.4,
      side: 'enemy',
      label: `敌方 ${value.toFixed(1)}%`
    });
  });

  return {
    allyArea: areaPath(allyDensity, -1),
    enemyArea: areaPath(enemyDensity, 1),
    allyLine: linePath(allyDensity, -1),
    enemyLine: linePath(enemyDensity, 1),
    allyAvgX: xFor(allyAverage ?? (MIN + MAX) / 2),
    enemyAvgX: xFor(enemyAverage ?? (MIN + MAX) / 2),
    dots,
    ticks: TICKS.map((value) => ({ x: xFor(value), value }))
  };
}
