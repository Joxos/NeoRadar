<script lang="ts">
  import { buildBalanceChart } from '../chart';
  import { battleTypeLabel, deltaLabel, known, pct } from '../format';
  import type { AggregateDto, PlayerDto } from '../types';

  let {
    allies,
    enemies,
    allyAggregate,
    enemyAggregate,
    mapName,
    battleType,
    dataSource
  }: {
    allies: PlayerDto[];
    enemies: PlayerDto[];
    allyAggregate: AggregateDto;
    enemyAggregate: AggregateDto;
    mapName: string | null;
    battleType: string;
    dataSource: string;
  } = $props();

  const allyValues = $derived(
    allies
      .map((player) => known(player.stats.weightedWinrate))
      .filter((value): value is number => value !== null)
  );
  const enemyValues = $derived(
    enemies
      .map((player) => known(player.stats.weightedWinrate))
      .filter((value): value is number => value !== null)
  );

  function average(values: number[]): number | null {
    return values.length === 0
      ? null
      : values.reduce((total, value) => total + value, 0) / values.length;
  }

  const allyAverage = $derived(average(allyValues));
  const enemyAverage = $derived(average(enemyValues));
  const delta = $derived(
    allyAverage != null && enemyAverage != null
      ? (allyAverage - enemyAverage) * 100
      : null
  );
  const chart = $derived(buildBalanceChart(allyValues, enemyValues));
</script>

<section class="panel balance">
  <div class="panel-head">
    <span class="panel-title">战力对比</span>
    <span class="micro">MATCH BALANCE</span>
  </div>
  <div class="balance-sub">
    {mapName ?? '未知地图'} · {battleTypeLabel(battleType)} · {dataSource}
  </div>

  <div class="balance-nums">
    <div class="side ally">
      <span class="big">{pct(allyAverage)}</span>
      <span class="sub">加权平均 · {allyAggregate.validPlayers} 有效</span>
    </div>
    <span class="delta" class:negative={delta != null && delta < 0}>{deltaLabel(delta)}</span>
    <div class="side enemy">
      <span class="big">{pct(enemyAverage)}</span>
      <span class="sub">加权平均 · {enemyAggregate.validPlayers} 有效</span>
    </div>
  </div>

  <div class="chart-wrap">
    <svg id="balanceChart" viewBox="0 0 360 380" preserveAspectRatio="xMidYMid meet" role="img" aria-label="双方加权胜率分布">
      <defs>
        <linearGradient id="gAlly" x1="0" y1="0" x2="0" y2="1">
          <stop class="ally-stop" offset="0%" stop-opacity=".26" />
          <stop class="ally-stop" offset="100%" stop-opacity="0" />
        </linearGradient>
        <linearGradient id="gEnemy" x1="0" y1="0" x2="0" y2="1">
          <stop class="enemy-stop" offset="0%" stop-opacity=".22" />
          <stop class="enemy-stop" offset="100%" stop-opacity="0" />
        </linearGradient>
      </defs>

      <path class="chart-area ally" d={chart.allyArea} />
      <path class="chart-area enemy" d={chart.enemyArea} />
      <path class="chart-line ally" d={chart.allyLine} />
      <path class="chart-line enemy" d={chart.enemyLine} />

      <line class="chart-axis" x1="8" y1="186" x2="352" y2="186" />
      <line class="chart-avg ally" x1={chart.allyAvgX} y1="96" x2={chart.allyAvgX} y2="276" />
      <line class="chart-avg enemy" x1={chart.enemyAvgX} y1="96" x2={chart.enemyAvgX} y2="276" />

      <text class="chart-avg-label ally" x={chart.allyAvgX} y="76" text-anchor="middle">
        我方 {pct(allyAverage)}
      </text>
      <text class="chart-avg-label enemy" x={chart.enemyAvgX} y="304" text-anchor="middle">
        敌方 {pct(enemyAverage)}
      </text>

      {#each chart.ticks as tick (tick.value)}
        <line class="chart-tick" x1={tick.x} y1="183.5" x2={tick.x} y2="188.5" />
        <text class="chart-label" x={tick.x} y="344" text-anchor="middle">{tick.value}</text>
      {/each}

      {#each chart.dots as dot, index (index)}
        <circle class="chart-dot {dot.side}" cx={dot.x} cy={dot.y} r="2.1">
          <title>{dot.label}</title>
        </circle>
      {/each}

      <text class="chart-axis-label" x="180" y="326" text-anchor="middle">加权胜率</text>
    </svg>
  </div>

  <div class="chart-legend">
    <span class="key ally"><i></i>我方 {allyAggregate.validPlayers} 有效</span>
    <span class="key enemy"><i></i>敌方 {enemyAggregate.validPlayers} 有效</span>
  </div>
</section>
