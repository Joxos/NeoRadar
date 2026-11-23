<script lang="ts">
  import { ScrollText } from '@lucide/svelte';

  import {
    BALANCE_METRICS,
    buildBalanceLineChart,
    formatMetricValue,
    type BalanceMetric,
    type ChartPoint,
    type MetricPoint
  } from '../chart';
  import { battleTypeLabel, deltaLabel, known, mapLabel, num, pct, tierLabel } from '../format';
  import {
    BATTLE_PHASE,
    type AggregateDto,
    type BattlePhase,
    type BattleProgressEvent,
    type BattlefieldDto,
    type LogEntry,
    type PlayerDto
  } from '../types';

  let {
    battle,
    phase,
    progress,
    logs,
    hasResults,
    needsSetup,
    error,
    onresults,
    onretry,
    onopen,
    onsetup,
    onhover,
    onleave
  }: {
    battle: BattlefieldDto | null;
    phase: BattlePhase;
    progress: BattleProgressEvent | null;
    logs: LogEntry[];
    hasResults: boolean;
    needsSetup: boolean;
    error: string | null;
    onresults: () => void;
    onretry: () => void;
    onopen: () => void;
    onsetup: () => void;
    onhover: (player: PlayerDto, side: 'ally' | 'enemy', rect: DOMRect) => void;
    onleave: () => void;
  } = $props();

  const loading = $derived(phase === BATTLE_PHASE.Loading);
  let metric = $state<BalanceMetric>('accountWinrate');

  function metricValue(player: PlayerDto, key: BalanceMetric): number | null {
    const raw =
      key === 'accountWinrate'
        ? known(player.stats.account.winrate)
        : key === 'shipWinrate'
          ? known(player.stats.ship.winrate)
          : known(player.stats.ship.avgDmg);
    if (raw == null) {
      return null;
    }
    return key === 'shipAvgDmg' ? raw : raw * 100;
  }

  function seriesFor(players: PlayerDto[], side: 'ally' | 'enemy'): MetricPoint[] {
    const sideLabel = side === 'ally' ? '我方' : '敌方';
    const points: MetricPoint[] = [];
    for (const player of players) {
      const value = metricValue(player, metric);
      if (value == null) {
        continue;
      }
      const numericValue = value as number;
      const clan = player.clanTag ? `[${player.clanTag}] ` : '';
      const valueLabel =
        metric === 'shipAvgDmg'
          ? `场均 ${formatMetricValue(numericValue, metric)}`
          : formatMetricValue(numericValue, metric);
      points.push({
        key: `${side}:${player.accountId ?? player.name}`,
        value: numericValue,
        label: `${sideLabel} ${clan}${player.name} · ${tierLabel(player.ship.tier)} ${player.ship.name} · ${valueLabel}`
      });
    }
    return points.sort((left, right) => left.value - right.value);
  }

  const allySeries = $derived(seriesFor(battle?.allies ?? [], 'ally'));
  const enemySeries = $derived(seriesFor(battle?.enemies ?? [], 'enemy'));

  const allyAverage = $derived(battle?.allyAggregate.avgAccountWinrate ?? null);
  const enemyAverage = $derived(battle?.enemyAggregate.avgAccountWinrate ?? null);
  const delta = $derived(
    allyAverage != null && enemyAverage != null ? (allyAverage - enemyAverage) * 100 : null
  );
  let chartWrap = $state<HTMLDivElement | null>(null);
  let chartSize = $state({ width: 400, height: 320 });
  $effect(() => {
    const element = chartWrap;
    if (!element) {
      return;
    }
    const observer = new ResizeObserver(([entry]) => {
      const { width, height } = entry.contentRect;
      if (width > 0 && height > 0) {
        chartSize = { width, height };
      }
    });
    observer.observe(element);
    return () => observer.disconnect();
  });
  const chart = $derived(
    battle
      ? buildBalanceLineChart(
          allySeries,
          enemySeries,
          metric,
          chartSize.width,
          chartSize.height
        )
      : null
  );

  function playerFor(point: ChartPoint): PlayerDto | undefined {
    const players = point.side === 'ally' ? battle?.allies : battle?.enemies;
    return players?.find(
      (player) =>
        point.key === `${point.side}:${player.accountId ?? player.name}`
    );
  }

  function hoverPoint(point: ChartPoint, event: MouseEvent): void {
    const player = playerFor(point);
    if (!player) {
      return;
    }
    onhover(
      player,
      point.side,
      (event.currentTarget as SVGCircleElement).getBoundingClientRect()
    );
  }

  function selectMetric(next: BalanceMetric): void {
    onleave();
    metric = next;
  }
  const percent = $derived(
    progress && progress.total > 0
      ? Math.min(100, Math.round((progress.done / progress.total) * 100))
      : null
  );
  const loadingText = $derived(progress?.message?.trim() || '正在读取战斗文件');

  let logList = $state<HTMLDivElement | null>(null);
  $effect(() => {
    const count = logs.length;
    if (logList && count > 0) {
      logList.scrollTop = logList.scrollHeight;
    }
  });
</script>

{#snippet progressBar()}
  <div class="progress-bar" class:indeterminate={percent == null}>
    {#if percent != null}<i style="width:{percent}%"></i>{/if}
  </div>
  <span class="loading-text">{loadingText}</span>
{/snippet}

{#snippet sideSummary(side: 'ally' | 'enemy', aggregate: AggregateDto | null)}
  <div class="side {side}">
    <span class="big">{pct(aggregate?.avgAccountWinrate ?? null)}</span>
    <span class="sub">账号胜率</span>
    <span class="ship-line">
      单船 {pct(aggregate?.avgShipWinrate ?? null)} · 场均 {num(aggregate?.avgShipDmg ?? null)}
    </span>
  </div>
{/snippet}

<section class="panel balance">
  <div class="panel-head">
    <span class="panel-title">战力对比</span>
    <span class="micro">MATCH BALANCE</span>
    {#if battle && hasResults}
      <div class="panel-actions">
        <button class="mini-btn" title="查看战斗结算" onclick={onresults}>
          <ScrollText size={12} strokeWidth={2} />结算
        </button>
      </div>
    {/if}
  </div>
  <div class="balance-sub">
    {#if battle}
      {mapLabel(battle.mapName)} · {battleTypeLabel(battle.battleType)} · {battle.dataSource}
    {:else if needsSetup}
      首次运行
    {:else if phase === BATTLE_PHASE.Error}
      本场加载失败
    {:else if loading}
      正在加载
    {:else}
      没有进行中的对局
    {/if}
  </div>

  <div class="balance-nums">
    {@render sideSummary('ally', battle?.allyAggregate ?? null)}
    <span class="delta" class:negative={delta != null && delta < 0}>{deltaLabel(delta)}</span>
    {@render sideSummary('enemy', battle?.enemyAggregate ?? null)}
  </div>

  {#if loading && battle}
    <div class="loading-strip" aria-live="polite">
      {@render progressBar()}
    </div>
  {/if}

  {#if battle}
    <div class="chart-tabs" role="tablist" aria-label="图表指标">
      {#each BALANCE_METRICS as item (item.key)}
        <button
          type="button"
          role="tab"
          aria-selected={metric === item.key}
          class:active={metric === item.key}
          onclick={() => selectMetric(item.key)}
        >
          {item.label}
        </button>
      {/each}
    </div>
  {/if}

  <div class="chart-wrap" bind:this={chartWrap}>
    {#if loading && !battle}
      <div class="progress-block" aria-live="polite">
        {@render progressBar()}
      </div>
    {:else if battle && chart}
      <svg
        id="balanceChart"
        viewBox="0 0 {chart.width} {chart.height}"
        preserveAspectRatio="xMidYMid meet"
        role="img"
        aria-label={`双方${chart.metricLabel}折线图`}
      >
        {#each chart.yTicks as tick}
          <line
            class="chart-grid"
            x1={chart.padX}
            y1={tick.y}
            x2={chart.width - chart.padX}
            y2={tick.y}
          />
          <text class="chart-axis-value" x={4} y={tick.y - 3}>{tick.label}</text>
        {/each}

        <line
          class="chart-axis"
          x1={chart.padX}
          y1={chart.axisY}
          x2={chart.width - chart.padX}
          y2={chart.axisY}
        />

        <path class="chart-line ally" d={chart.allyPath} />
        <path class="chart-line enemy" d={chart.enemyPath} />

        {#each chart.allyPoints as point}
          <circle class="chart-dot ally" cx={point.x} cy={point.y} r="2.3" />
          <circle
            class="chart-hit"
            cx={point.x}
            cy={point.y}
            r="8"
            role="img"
            aria-label={point.label}
            onmouseenter={(event) => hoverPoint(point, event)}
            onmouseleave={onleave}
          >
            <title>{point.label}</title>
          </circle>
        {/each}
        {#each chart.enemyPoints as point}
          <circle class="chart-dot enemy" cx={point.x} cy={point.y} r="2.3" />
          <circle
            class="chart-hit"
            cx={point.x}
            cy={point.y}
            r="8"
            role="img"
            aria-label={point.label}
            onmouseenter={(event) => hoverPoint(point, event)}
            onmouseleave={onleave}
          >
            <title>{point.label}</title>
          </circle>
        {/each}

        <text
          class="chart-axis-label"
          x={chart.width / 2}
          y={chart.height - 8}
          text-anchor="middle"
        >
          {chart.metricLabel} · 队内排名 低→高
        </text>
      </svg>
    {:else}
      <div class="chart-placeholder">
        {#if phase === BATTLE_PHASE.Error}
          <span class="placeholder-title error">对局加载失败</span>
          <span class="placeholder-note error-note">{error ?? '未知错误'}</span>
          <div class="placeholder-actions">
            <button class="copy-btn small" onclick={onretry}>重试</button>
            <button class="ghost-btn" onclick={onsetup}>设置</button>
          </div>
        {:else if needsSetup}
          <span class="placeholder-title">尚未设置游戏目录</span>
          <span class="placeholder-note">选择 World of Warships 根目录后会自动检测对局。</span>
          <div class="placeholder-actions">
            <button class="copy-btn small" onclick={onsetup}>打开设置</button>
          </div>
        {:else}
          <span class="placeholder-title">等待对局数据</span>
          <span class="placeholder-note">监听 replays/tempArenaInfo.json，开战后自动加载。</span>
          <div class="placeholder-actions">
            <button class="ghost-btn" onclick={onretry}>刷新</button>
            <button class="ghost-btn" onclick={onopen}>打开回放</button>
          </div>
        {/if}
      </div>
    {/if}
  </div>

  <div class="chart-legend">
    <span class="key ally"><i></i>我方</span>
    <span class="key enemy"><i></i>敌方</span>
  </div>

  <section class="log-panel">
    <header class="log-head">
      <span class="log-title">日志</span>
      <span class="micro">RUN LOG</span>
    </header>
    <div class="log-list" bind:this={logList} role="log" aria-live="polite">
      {#each logs as entry, index (index)}
        <div class="log-entry {entry.level}">
          <span class="log-level"></span>
          <span class="log-message">{entry.message}</span>
        </div>
      {/each}
      {#if logs.length === 0}
        <div class="log-empty">暂无日志</div>
      {/if}
    </div>
  </section>
</section>

<style>
  .panel { background: var(--surface); border: 1px solid var(--line); border-radius: 8px; }
  .panel.balance { flex: 1 1 auto; min-height: 0; display: flex; flex-direction: column; padding: 12px 12px 10px; }
  .panel-head { display: flex; align-items: center; gap: 8px; }
  .panel-title { font-size: 14px; font-weight: 600; }
  .panel-actions { display: flex; align-items: center; gap: 5px; margin-left: auto; }
  .mini-btn {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: 24px;
    padding: 0 7px;
    border: 1px solid var(--line);
    border-radius: 5px;
    background: var(--surface-2);
    color: var(--text-2);
    font: 600 10.5px/1 var(--font-ui);
    cursor: pointer;
    transition: background 120ms ease, color 120ms ease;
  }
  .mini-btn:hover { background: var(--surface-3); color: var(--text); }
  .mini-btn :global(svg) { stroke-width: 1.8; }
  .balance-sub { margin-top: 5px; color: var(--text-3); font-size: 11px; }
  .balance-nums { display: flex; align-items: flex-start; justify-content: space-between; gap: 5px; margin-top: 12px; }
  .side { flex: 1 1 0; min-width: 0; display: flex; flex-direction: column; gap: 3px; }
  .side.enemy { align-items: flex-end; text-align: right; }
  .side .big {
    font: 600 var(--f-big)/1 var(--font-mono);
    font-variant-numeric: tabular-nums;
    letter-spacing: -0.02em;
  }
  .side.ally .big { color: var(--ally); }
  .side.enemy .big { color: var(--enemy); }
  .side .sub { font-size: 10.5px; color: var(--text-3); letter-spacing: 0.03em; }
  .side .ship-line { font-size: 10.5px; color: var(--text-2); line-height: 1.35; }
  .delta {
    align-self: center;
    display: inline-flex;
    align-items: baseline;
    gap: 3px;
    padding: 5px 8px;
    border: 1px solid color-mix(in srgb, var(--good) 26%, transparent);
    border-radius: 999px;
    background: color-mix(in srgb, var(--good) 9%, transparent);
    color: var(--good);
    font: 600 11.5px/1 var(--font-mono);
    white-space: nowrap;
  }
  .delta.negative {
    color: var(--bad);
    border-color: color-mix(in srgb, var(--bad) 26%, transparent);
    background: color-mix(in srgb, var(--bad) 9%, transparent);
  }
  .loading-strip {
    display: flex;
    flex-direction: column;
    gap: 5px;
    margin-top: 10px;
    padding: 7px 9px;
    border: 1px solid var(--line);
    border-radius: 6px;
    background: color-mix(in srgb, var(--surface-2) 65%, transparent);
  }
  .progress-bar {
    position: relative;
    height: 4px;
    border-radius: 3px;
    background: color-mix(in srgb, var(--ally) 18%, var(--surface-3));
    overflow: hidden;
  }
  .progress-bar i {
    display: block;
    height: 100%;
    border-radius: inherit;
    background: linear-gradient(90deg, var(--ally), var(--accent));
    transition: width 180ms ease;
  }
  .progress-bar.indeterminate::after {
    content: "";
    position: absolute;
    inset: 0;
    width: 34%;
    border-radius: inherit;
    background: linear-gradient(90deg, transparent, var(--ally), transparent);
    animation: progress-slide 1.15s ease-in-out infinite;
  }
  .loading-text { color: var(--text-3); font-size: 10.5px; }
  @keyframes progress-slide {
    from { transform: translateX(-110%); }
    to { transform: translateX(330%); }
  }
  .chart-tabs {
    display: flex;
    align-items: center;
    gap: 4px;
    margin-top: 8px;
  }
  .chart-tabs button {
    flex: 1 1 0;
    height: 24px;
    padding: 0 8px;
    border: 1px solid var(--line);
    border-radius: 4px;
    background: transparent;
    color: var(--text-3);
    font: 600 10.5px/1 var(--font-ui);
    cursor: pointer;
    transition: background 120ms ease, border-color 120ms ease, color 120ms ease;
  }
  .chart-tabs button:hover { background: var(--surface-2); color: var(--text-2); }
  .chart-tabs button.active {
    border-color: color-mix(in srgb, var(--ally) 35%, var(--line));
    background: color-mix(in srgb, var(--ally) 10%, var(--surface-2));
    color: var(--text);
  }
  .chart-wrap { flex: 0 1 340px; min-height: 220px; margin: 6px -2px 0; }
  .chart-wrap svg { display: block; width: 100%; height: 100%; overflow: visible; }
  .chart-legend {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 4px 1px 0;
    border-top: 1px solid var(--line);
    color: var(--text-3);
    font-size: 10px;
  }
  .chart-legend .key { display: inline-flex; align-items: center; gap: 5px; }
  .chart-legend .key i { width: 9px; height: 2px; border-radius: 2px; background: currentColor; }
  .chart-legend .key.ally { color: var(--ally); }
  .chart-legend .key.enemy { color: var(--enemy); }
  .progress-block {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 10px;
    padding: 0 24px;
  }
  .progress-block .progress-bar { width: min(300px, 82%); }
  .chart-placeholder {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    padding: 0 22px;
    text-align: center;
  }
  .placeholder-title { color: var(--text-2); font-size: 14px; font-weight: 600; }
  .placeholder-title.error { color: var(--bad); }
  .placeholder-note { max-width: 280px; color: var(--text-3); font-size: 11px; line-height: 1.6; }
  .placeholder-note.error-note {
    max-width: 330px;
    max-height: 4.8em;
    overflow: auto;
    color: var(--bad);
    word-break: break-word;
  }
  .placeholder-actions { display: flex; align-items: center; gap: 7px; margin-top: 6px; }

  /* ---------- run log ---------- */
  .log-panel {
    flex: 1 1 auto;
    min-height: 150px;
    display: flex;
    flex-direction: column;
    margin-top: 8px;
    padding-top: 8px;
    border-top: 1px solid var(--line);
  }
  .log-head { display: flex; align-items: baseline; gap: 7px; padding: 0 2px 5px; }
  .log-title { color: var(--text-2); font-size: 11.5px; font-weight: 600; }
  .log-list {
    flex: 1 1 auto;
    min-height: 0;
    overflow: auto;
    padding: 4px 6px;
    border: 1px solid var(--line);
    border-radius: 6px;
    background: color-mix(in srgb, var(--surface-2) 55%, transparent);
    font: 10.5px/1.55 var(--font-mono);
  }
  .log-entry {
    display: grid;
    grid-template-columns: 5px minmax(0, 1fr);
    gap: 6px;
    align-items: baseline;
    padding: 2px 0;
  }
  .log-level { width: 5px; height: 5px; border-radius: 50%; background: var(--text-3); align-self: center; }
  .log-entry.info .log-level { background: var(--ally); }
  .log-entry.success .log-level { background: var(--good); }
  .log-entry.warn .log-level { background: var(--warn); }
  .log-entry.error .log-level { background: var(--bad); }
  .log-message { color: var(--text-2); word-break: break-word; user-select: text; }
  .log-entry.success .log-message { color: var(--text); }
  .log-entry.error .log-message { color: var(--bad); }
  .log-empty { padding: 12px 2px; color: var(--text-3); font-size: 10.5px; }

  #balanceChart { width: 100%; height: 100%; display: block; overflow: visible; }
  #balanceChart .chart-line.ally { stroke: var(--ally); }
  #balanceChart .chart-line.enemy { stroke: var(--enemy); }
  #balanceChart .chart-line {
    fill: none;
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  #balanceChart .chart-grid { stroke: var(--line); stroke-width: 1; }
  #balanceChart .chart-axis { stroke: var(--line-strong); stroke-width: 1; }
  #balanceChart .chart-dot.ally { fill: var(--ally); opacity: 0.9; pointer-events: none; }
  #balanceChart .chart-dot.enemy { fill: var(--enemy); opacity: 0.9; pointer-events: none; }
  #balanceChart .chart-hit { fill: transparent; pointer-events: all; cursor: pointer; }
  #balanceChart .chart-axis-value {
    fill: var(--text-3);
    font-size: 9px;
    font-family: var(--font-ui);
  }
  #balanceChart .chart-axis-label {
    fill: var(--text-3);
    font-size: 8.5px;
    letter-spacing: 0.8px;
    font-family: var(--font-ui);
  }

  /* ---------- buttons ---------- */
  .copy-btn.small { height: 27px; padding: 0 11px; font-size: 11.5px; }
</style>
