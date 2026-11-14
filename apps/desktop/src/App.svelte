<script lang="ts">
  import { onMount } from 'svelte';

  import BalancePanel from './lib/components/BalancePanel.svelte';
  import DetailCard from './lib/components/DetailCard.svelte';
  import OutputConsole from './lib/components/OutputConsole.svelte';
  import TeamTable from './lib/components/TeamTable.svelte';
  import TitleBar from './lib/components/TitleBar.svelte';
  import Toast from './lib/components/Toast.svelte';
  import WatchPanel from './lib/components/WatchPanel.svelte';
  import { elapsedSince } from './lib/format';
  import { copyText, loadSampleBattle } from './lib/ipc';
  import type { BattlefieldDto, PlayerDto, Side } from './lib/types';

  let battle = $state<BattlefieldDto | null>(null);
  let error = $state<string | null>(null);
  let loading = $state(true);
  let theme = $state<'dark' | 'light'>('dark');
  let now = $state(Date.now());
  let hover = $state<{ player: PlayerDto; side: Side; rect: DOMRect } | null>(null);
  let toast = $state<string | null>(null);
  let toastTimer: ReturnType<typeof setTimeout> | null = null;

  const elapsed = $derived(battle ? elapsedSince(battle.startedAt, now) : '—');

  const detailPosition = $derived.by(() => {
    if (!hover) return null;
    const width = 326;
    const gap = 10;
    const left = hover.side === 'ally' ? hover.rect.right + gap : hover.rect.left - width - gap;
    return {
      left: Math.max(16, Math.min(window.innerWidth - width - 16, left)),
      top: Math.max(16, Math.min(window.innerHeight - 230, hover.rect.top - 6))
    };
  });

  onMount(() => {
    const stored = localStorage.getItem('neoradar-theme');
    if (stored === 'light' || stored === 'dark') {
      theme = stored;
    }
    void load();
    const timer = setInterval(() => {
      now = Date.now();
    }, 1000);
    return () => clearInterval(timer);
  });

  $effect(() => {
    document.documentElement.dataset.theme = theme;
    localStorage.setItem('neoradar-theme', theme);
  });

  async function load(): Promise<void> {
    loading = true;
    error = null;
    try {
      battle = await loadSampleBattle();
    } catch (cause) {
      battle = null;
      error = cause instanceof Error ? cause.message : String(cause);
    } finally {
      loading = false;
    }
  }

  function notify(message: string): void {
    toast = message;
    if (toastTimer) clearTimeout(toastTimer);
    toastTimer = setTimeout(() => {
      toast = null;
      toastTimer = null;
    }, 2600);
  }

  async function copyOutput(): Promise<void> {
    if (!battle) return;
    try {
      await copyText(battle.outputText);
      notify('已复制输出文本');
    } catch {
      notify('复制失败');
    }
  }

  function handleAction(action: string): void {
    if (action === 'refresh') {
      void load();
      return;
    }
    const labels: Record<string, string> = {
      open: '打开回放：下一阶段接入',
      screenshot: '截图：下一阶段接入',
      settings: '设置：下一阶段接入'
    };
    notify(labels[action] ?? '该入口将在下一阶段接入');
  }

  function onRowHover(player: PlayerDto, side: Side, rect: DOMRect): void {
    hover = { player, side, rect };
  }

  function onRowLeave(): void {
    hover = null;
  }
</script>

<div class="app">
  <TitleBar
    {theme}
    {battle}
    {elapsed}
    onToggleTheme={() => {
      theme = theme === 'dark' ? 'light' : 'dark';
    }}
    onAction={handleAction}
  />

  <main class="workspace">
    {#if battle}
      <TeamTable
        players={battle.allies}
        side="ally"
        aggregate={battle.allyAggregate}
        onhover={onRowHover}
        onleave={onRowLeave}
      />
      <aside class="analysis">
        <BalancePanel
          allies={battle.allies}
          enemies={battle.enemies}
          allyAggregate={battle.allyAggregate}
          enemyAggregate={battle.enemyAggregate}
          mapName={battle.mapName}
          battleType={battle.battleType}
          dataSource={battle.dataSource}
        />
        <WatchPanel players={[...battle.allies, ...battle.enemies]} />
      </aside>
      <TeamTable
        players={battle.enemies}
        side="enemy"
        aggregate={battle.enemyAggregate}
        onhover={onRowHover}
        onleave={onRowLeave}
      />
    {:else}
      <div class="empty-state">
        <div class="empty-card">
          {#if loading}
            <span class="empty-kicker">NeoApeRadar · Boot</span>
            <h1>正在准备对局</h1>
            <p>从内置样例读取战场数据，走的是与真实 replay 相同的解析、聚合与输出路径。</p>
          {:else}
            <span class="empty-kicker">IPC Unavailable</span>
            <h1>无法连接桌面后端</h1>
            <p>{error ?? '未知错误'}</p>
            <button class="copy-btn" onclick={() => void load()}>重试</button>
          {/if}
        </div>
      </div>
    {/if}
  </main>

  <OutputConsole text={battle?.outputText ?? ''} oncopy={() => void copyOutput()} />
</div>

{#if hover && detailPosition}
  <DetailCard
    player={hover.player}
    side={hover.side}
    left={detailPosition.left}
    top={detailPosition.top}
  />
{/if}

{#if toast}
  <Toast message={toast} />
{/if}
