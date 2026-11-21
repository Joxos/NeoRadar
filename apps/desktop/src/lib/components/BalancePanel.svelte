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
