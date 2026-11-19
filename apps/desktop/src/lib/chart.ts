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
  width: number;
  height: number;
  padX: number;
  axisY: number;
  avgY1: number;
  avgY2: number;
  allyLabelY: number;
  enemyLabelY: number;
  tickY: number;
  axisLabelY: number;
  allyArea: string;
  enemyArea: string;
  allyLine: string;
  enemyLine: string;
  allyAvgX: number;
  enemyAvgX: number;
  dots: ChartDot[];
  ticks: ChartTick[];
}

const ABSOLUTE_MIN = 0;
const ABSOLUTE_MAX = 100;
const MIN_SPAN = 10;
const TICK_STEPS = [1, 2, 5, 10, 20, 25, 50];

/** The mark positions use the measured SVG box, not a fixed 400×320 canvas. */
export function buildBalanceChart(
  allyFractions: number[],
  enemyFractions: number[],
  measuredWidth = 400,
  measuredHeight = 320
): BalanceChart {
  const width = Math.max(240, measuredWidth);
  const height = Math.max(180, measuredHeight);
  const padX = Math.max(8, Math.min(18, width * 0.03));
  const axisY = height * 0.5;
  const amplitude = height * 0.24375;
  const dotOffset = Math.max(4, height * 0.022);
  const dotStep = Math.max(2, height * 0.0075);

  const allyValues = allyFractions.map((value) => value * 100);
  const enemyValues = enemyFractions.map((value) => value * 100);
  const { min, max } = domainFor([...allyValues, ...enemyValues]);

  const xFor = (value: number): number =>
    xForValue(value, width, padX, min, max);

  const allyDensity = normalize(kde(allyValues, min, max));
  const enemyDensity = normalize(kde(enemyValues, min, max));
  const allyAverage = average(allyValues);
  const enemyAverage = average(enemyValues);

  const dots: ChartDot[] = [];
  allyValues.forEach((value, index) => {
    dots.push({
      x: xFor(value),
      y: axisY - dotOffset - (index % 3) * dotStep,
      side: 'ally',
      label: `我方 ${value.toFixed(1)}%`
    });
  });
  enemyValues.forEach((value, index) => {
    dots.push({
      x: xFor(value),
      y: axisY + dotOffset + (index % 3) * dotStep,
      side: 'enemy',
      label: `敌方 ${value.toFixed(1)}%`
    });
  });

  const avgOffset = amplitude * 0.875;
  return {
    width,
    height,
    padX,
    axisY,
    avgY1: axisY - avgOffset,
    avgY2: axisY + avgOffset,
    allyLabelY: height * 0.2,
    enemyLabelY: height * 0.85,
    tickY: height * 0.91875,
    axisLabelY: height - 6,
    allyArea: areaPath(allyDensity, -1, width, padX, axisY, amplitude, min, max),
    enemyArea: areaPath(enemyDensity, 1, width, padX, axisY, amplitude, min, max),
    allyLine: linePath(allyDensity, -1, width, padX, axisY, amplitude, min, max),
    enemyLine: linePath(enemyDensity, 1, width, padX, axisY, amplitude, min, max),
    allyAvgX: xFor(allyAverage ?? (min + max) / 2),
    enemyAvgX: xFor(enemyAverage ?? (min + max) / 2),
    dots,
    ticks: ticksFor(min, max, width, padX)
  };
}

function domainFor(values: number[]): { min: number; max: number } {
  const finite = values.filter((value) => Number.isFinite(value));
  if (finite.length === 0) {
    return { min: ABSOLUTE_MIN, max: ABSOLUTE_MAX };
  }

  const dataMin = Math.min(...finite);
  const dataMax = Math.max(...finite);
  const padding = Math.max(1, (dataMax - dataMin) * 0.08);
  let min = Math.floor(dataMin - padding);
  let max = Math.ceil(dataMax + padding);

  if (max - min < MIN_SPAN) {
    if (min <= ABSOLUTE_MIN) {
      min = ABSOLUTE_MIN;
      max = Math.min(ABSOLUTE_MAX, min + MIN_SPAN);
    } else if (max >= ABSOLUTE_MAX) {
      max = ABSOLUTE_MAX;
      min = Math.max(ABSOLUTE_MIN, max - MIN_SPAN);
    } else {
      const middle = (min + max) / 2;
      min = Math.floor(middle - MIN_SPAN / 2);
      max = Math.ceil(middle + MIN_SPAN / 2);
    }
  }

  return {
    min: Math.max(ABSOLUTE_MIN, min),
    max: Math.min(ABSOLUTE_MAX, max)
  };
}

function ticksFor(
  min: number,
  max: number,
  width: number,
  padX: number
): ChartTick[] {
  const span = max - min;
  const rawStep = span / 8;
  const step = TICK_STEPS.find((candidate) => candidate >= rawStep) ?? 50;
  const first = Math.ceil(min / step) * step;
  const ticks: ChartTick[] = [];
  for (let value = first; value <= max + 1e-9; value += step) {
    ticks.push({ x: xForValue(value, width, padX, min, max), value });
  }
  if (ticks.length === 0) {
    return [
      { x: xForValue(min, width, padX, min, max), value: min },
      { x: xForValue(max, width, padX, min, max), value: max }
    ];
  }
  return ticks;
}

function average(values: number[]): number | null {
  if (values.length === 0) return null;
  return values.reduce((total, value) => total + value, 0) / values.length;
}

function kde(values: number[], min: number, max: number, sigma = 1.9, steps = 120): number[] {
  if (values.length === 0) {
    return new Array(steps).fill(0);
  }
  const result: number[] = [];
  for (let index = 0; index < steps; index += 1) {
    const x = min + ((max - min) * index) / (steps - 1);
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

function areaPath(
  normalized: number[],
  direction: 1 | -1,
  width: number,
  padX: number,
  axisY: number,
  amplitude: number,
  min: number,
  max: number
): string {
  let path = `M ${xForValue(min, width, padX, min, max).toFixed(1)} ${axisY}`;
  normalized.forEach((value, index) => {
    const x = xForValue(min + ((max - min) * index) / (normalized.length - 1), width, padX, min, max);
    const y = axisY + direction * value * amplitude;
    path += ` L ${x.toFixed(1)} ${y.toFixed(1)}`;
  });
  path += ` L ${xForValue(max, width, padX, min, max).toFixed(1)} ${axisY} Z`;
  return path;
}

function linePath(
  normalized: number[],
  direction: 1 | -1,
  width: number,
  padX: number,
  axisY: number,
  amplitude: number,
  min: number,
  max: number
): string {
  return normalized
    .map((value, index) => {
      const x = xForValue(min + ((max - min) * index) / (normalized.length - 1), width, padX, min, max);
      const y = axisY + direction * value * amplitude;
      return `${index === 0 ? 'M' : 'L'} ${x.toFixed(1)} ${y.toFixed(1)}`;
    })
    .join(' ');
}

function xForValue(
  value: number,
  width: number,
  padX: number,
  min: number,
  max: number
): number {
  return padX + ((value - min) / (max - min)) * (width - padX * 2);
}
