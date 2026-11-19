<script lang="ts">
  import { ScrollText } from '@lucide/svelte';

  import { buildBalanceChart } from '../chart';
  import { battleTypeLabel, deltaLabel, known, mapLabel, num, pct } from '../format';
  import {
    BATTLE_PHASE,
    type AggregateDto,
    type BattlePhase,
    type BattleProgressEvent,
    type BattlefieldDto,
    type LogEntry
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
    onsetup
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
  } = $props();

  const loading = $derived(phase === BATTLE_PHASE.Loading);
  const allyValues = $derived(
    (battle?.allies ?? [])
      .map((player) => known(player.stats.account.winrate))
      .filter((value): value is number => value !== null)
  );
  const enemyValues = $derived(
    (battle?.enemies ?? [])
      .map((player) => known(player.stats.account.winrate))
      .filter((value): value is number => value !== null)
  );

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
    battle ? buildBalanceChart(allyValues, enemyValues, chartSize.width, chartSize.height) : null
  );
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
        aria-label="双方账号胜率分布"
      >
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

        <line
          class="chart-axis"
          x1={chart.padX}
          y1={chart.axisY}
          x2={chart.width - chart.padX}
          y2={chart.axisY}
        />
        <line
          class="chart-avg ally"
          x1={chart.allyAvgX}
          y1={chart.avgY1}
          x2={chart.allyAvgX}
          y2={chart.avgY2}
        />
        <line
          class="chart-avg enemy"
          x1={chart.enemyAvgX}
          y1={chart.avgY1}
          x2={chart.enemyAvgX}
          y2={chart.avgY2}
        />

        <text class="chart-avg-label ally" x={chart.allyAvgX} y={chart.allyLabelY} text-anchor="middle">
          我方 {pct(allyAverage)}
        </text>
        <text class="chart-avg-label enemy" x={chart.enemyAvgX} y={chart.enemyLabelY} text-anchor="middle">
          敌方 {pct(enemyAverage)}
        </text>

        {#each chart.ticks as tick (tick.value)}
          <line class="chart-tick" x1={tick.x} y1={chart.tickY - 2.5} x2={tick.x} y2={chart.tickY + 2.5} />
          <text class="chart-label" x={tick.x} y={chart.tickY} text-anchor="middle">{tick.value}</text>
        {/each}

        {#each chart.dots as dot, index (index)}
          <circle class="chart-dot {dot.side}" cx={dot.x} cy={dot.y} r="2.1">
            <title>{dot.label}</title>
          </circle>
        {/each}

        <text class="chart-axis-label" x={chart.width / 2} y={chart.axisLabelY} text-anchor="middle">账号胜率</text>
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
