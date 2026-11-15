<script lang="ts">
  import { onMount } from 'svelte';

  import BalancePanel from './lib/components/BalancePanel.svelte';
  import DetailCard from './lib/components/DetailCard.svelte';
  import GameDataPanel from './lib/components/GameDataPanel.svelte';
  import OutputConsole from './lib/components/OutputConsole.svelte';
  import PlayerMenu from './lib/components/PlayerMenu.svelte';
  import ResultsPanel from './lib/components/ResultsPanel.svelte';
  import SettingsPanel from './lib/components/SettingsPanel.svelte';
  import TeamTable from './lib/components/TeamTable.svelte';
  import TitleBar from './lib/components/TitleBar.svelte';
  import Toast from './lib/components/Toast.svelte';
  import { elapsedSince, formatPlayerStats } from './lib/format';
  import {
    copyText,
    getCurrentBattle,
    getSettings,
    isTauri,
    loadBattle,
    loadBattleResults,
    loadSampleBattle,
    onBattleReady,
    onBattleState,
    onBattleEnded,
    onToast,
    pickReplay,
    refreshBattle,
    saveSettings,
    scanGameData,
    setWatchStatus
  } from './lib/ipc';
  import type {
    BattlePhase,
    BattleResultsDto,
    BattlefieldDto,
    GameDataReportDto,
    PlayerDto,
    SettingsDto,
    Side
  } from './lib/types';

  let battle = $state<BattlefieldDto | null>(null);
  let settings = $state<SettingsDto | null>(null);
  let phase = $state<BattlePhase>('idle');
  let error = $state<string | null>(null);
  let theme = $state<'dark' | 'light'>('dark');
  let now = $state(Date.now());
  let hover = $state<{ player: PlayerDto; side: Side; rect: DOMRect } | null>(null);
  let menu = $state<{ player: PlayerDto; x: number; y: number } | null>(null);
  let settingsOpen = $state(false);
  let results = $state<BattleResultsDto | null>(null);
  let resultsOpen = $state(false);
  let resultTab = $state<'overview' | 'team' | 'personal' | 'economy'>('overview');
  let gameData = $state<GameDataReportDto | null>(null);
  let gameDataOpen = $state(false);
  let toast = $state<string | null>(null);
  let toastTimer: ReturnType<typeof setTimeout> | null = null;
  let unlisten: Array<() => void> = [];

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
    const params = new URLSearchParams(location.search);
    const previewTab = params.get('restab');
    if (previewTab === 'team' || previewTab === 'personal' || previewTab === 'economy') {
      resultTab = previewTab;
    }
    const previewTheme = params.get('theme');
    if (previewTheme === 'dark' || previewTheme === 'light') {
      theme = previewTheme;
    }
    if (params.get('settings') === '1') {
      settingsOpen = true;
    }
    const timer = setInterval(() => {
      now = Date.now();
    }, 1000);

    void (async () => {
      unlisten.push(await onBattleState(handleBattleState));
      unlisten.push(await onBattleReady(handleBattleReady));
      unlisten.push(await onBattleEnded(handleBattleEnded));
      unlisten.push(await onToast(handleToast));
      await bootstrap(params);
      if (params.get('settings') === '1' && settings) {
        settingsOpen = true;
      }
      if (params.get('menu') === '1' && battle?.allies[0]) {
        menu = { player: battle.allies[0], x: 360, y: 190 };
      }    })();

    return () => {
      clearInterval(timer);
      for (const stop of unlisten) stop();
      unlisten = [];
    };
  });

  $effect(() => {
    document.documentElement.dataset.theme = theme;
    localStorage.setItem('neoradar-theme', theme);
  });

  async function bootstrap(params: URLSearchParams): Promise<void> {
    try {
      settings = await getSettings();
    } catch (cause) {
      error = message(cause);
      phase = 'error';
      return;
    }

    if (!isTauri) {
      if (params.get('empty') === '1') {
        phase = 'idle';
        return;
      }
      try {
        applyBattle(await loadSampleBattle());
      } catch (cause) {
        error = message(cause);
        phase = 'error';
      }
      if (params.get('results') === '1') {
        try {
          const response = await fetch('/sample-results.json');
          results = (await response.json()) as BattleResultsDto;
          resultsOpen = true;
        } catch (cause) {
          notify(`样例结算加载失败：${message(cause)}`);
        }
      }
      if (params.get('gamedata') === '1') {
        try {
          const response = await fetch('/sample-game-data.json');
          gameData = (await response.json()) as GameDataReportDto;
          gameDataOpen = true;
        } catch (cause) {
          notify(`样例游戏数据加载失败：${message(cause)}`);
        }
      }
      return;
    }

    if (!settings.gamePath) {
      phase = 'idle';
      return;
    }

    const current = await getCurrentBattle().catch(() => null);
    if (current) {
      applyBattle(current);
      return;
    }

    phase = 'loading';
    try {
      applyBattle(await refreshBattle());
    } catch (cause) {
      const text = message(cause);
      if (text.includes('正在加载')) {
        phase = 'loading';
        return;
      }
      error = text;
      phase = 'error';
    }
  }

  function applyBattle(dto: BattlefieldDto): void {
    battle = dto;
    phase = 'ready';
    error = null;
    results = null;
    resultsOpen = false;
  }

  function handleBattleState(payload: { phase: string; message: string | null }): void {
    if (payload.phase === 'loading') {
      phase = 'loading';
      error = null;
    } else if (payload.phase === 'error') {
      phase = 'error';
      if (payload.message) error = payload.message;
    } else if (payload.phase === 'ready') {
      phase = 'ready';
      error = null;
    }
  }

  function handleBattleReady(dto: BattlefieldDto): void {
    applyBattle(dto);
  }

  function handleBattleEnded(payload: { replayPath: string }): void {
    if (!battle) return;
    phase = 'ended';
    const name = payload.replayPath.split(/[\\/]/).pop() ?? '回放';
    notify(`战斗结束：${name}`);
    void loadResults(payload.replayPath);
  }

  async function loadResults(replayPath: string): Promise<void> {
    try {
      results = await loadBattleResults(replayPath);
      resultsOpen = true;
    } catch (cause) {
      notify(`结算数据读取失败：${message(cause)}`);
    }
  }

  function handleToast(payload: { level: string; message: string }): void {
    notify(payload.message);
  }

  function notify(messageText: string): void {
    toast = messageText;
    if (toastTimer) clearTimeout(toastTimer);
    toastTimer = setTimeout(() => {
      toast = null;
      toastTimer = null;
    }, 2800);
  }

  function message(cause: unknown): string {
    return cause instanceof Error ? cause.message : String(cause);
  }

  async function refresh(): Promise<void> {
    if (!isTauri) {
      await previewSample();
      return;
    }
    error = null;
    phase = 'loading';
    try {
      applyBattle(await refreshBattle());
    } catch (cause) {
      const text = message(cause);
      if (text.includes('正在加载')) {
        phase = 'loading';
        return;
      }
      error = text;
      phase = 'error';
      notify(text);
    }
  }

  async function previewSample(): Promise<void> {
    try {
      applyBattle(await loadSampleBattle());
    } catch (cause) {
      notify(message(cause));
    }
  }

  async function openReplay(): Promise<void> {
    try {
      const path = await pickReplay();
      if (!path) return;
      phase = 'loading';
      applyBattle(await loadBattle(path));
    } catch (cause) {
      const text = message(cause);
      error = text;
      phase = 'error';
      notify(text);
    }
  }

  async function saveSettingsAction(next: SettingsDto): Promise<void> {
    try {
      const saved = await saveSettings(next);
      settings = saved;
      settingsOpen = false;
      notify('设置已保存');
      if (saved.gamePath && !battle) {
        void refresh();
      }
    } catch (cause) {
      notify(message(cause));
      throw cause;
    }
  }

  function openSettings(): void {
    if (!settings) {
      notify('设置仍在加载');
      return;
    }
    menu = null;
    hover = null;
    settingsOpen = true;
  }

  async function openGameData(): Promise<void> {
    if (!settings?.gamePath) {
      notify('请先在设置中填写游戏路径');
      return;
    }
    settingsOpen = false;
    notify('正在读取游戏数据…');
    try {
      gameData = await scanGameData();
      gameDataOpen = true;
    } catch (cause) {
      notify(`游戏数据读取失败：${message(cause)}`);
    }
  }

  function handleAction(action: string): void {
    if (action === 'refresh') {
      void refresh();
    } else if (action === 'open') {
      void openReplay();
    } else if (action === 'settings') {
      openSettings();
    } else if (action === 'screenshot') {
      notify('截图将在下一阶段接入');
    }
  }

  async function copyOutput(): Promise<void> {
    if (!battle) return;
    try {
      await copyText(battle.outputText);
      notify('已复制输出文本');
    } catch (cause) {
      notify(message(cause));
    }
  }

  function onRowHover(player: PlayerDto, side: Side, rect: DOMRect): void {
    if (menu) return;
    hover = { player, side, rect };
  }

  function onRowLeave(): void {
    hover = null;
  }

  function onRowMenu(player: PlayerDto, event: MouseEvent): void {
    hover = null;
    menu = { player, x: event.clientX, y: event.clientY };
  }

  async function selectWatch(status: string): Promise<void> {
    const current = menu;
    if (!current) return;
    menu = null;
    const player = current.player;
    if (player.accountId === null) {
      notify('该玩家没有账号 ID（可能是机器人）');
      return;
    }
    const next = status !== 'none' && player.watchStatus === status ? 'none' : status;
    try {
      battle = await setWatchStatus(player.accountId, player.server, next);
      const labels: Record<string, string> = {
        none: '已取消关注',
        positive: '已标记正向关注',
        negative: '已标记负向关注',
        cheater: '已标记作弊嫌疑'
      };
      notify(labels[next] ?? '已更新关注');
    } catch (cause) {
      notify(message(cause));
    }
  }

  async function copyPlayerStats(): Promise<void> {
    const current = menu;
    if (!current) return;
    menu = null;
    try {
      await copyText(formatPlayerStats(current.player));
      notify('已复制玩家战绩');
    } catch (cause) {
      notify(message(cause));
    }
  }

  function closeMenu(): void {
    menu = null;
  }
</script>

<div class="app" data-settings-open={settingsOpen} data-phase={phase}>
  <TitleBar
    {theme}
    {battle}
    {phase}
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
        onmenu={onRowMenu}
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
      </aside>
      <TeamTable
        players={battle.enemies}
        side="enemy"
        aggregate={battle.enemyAggregate}
        onhover={onRowHover}
        onmenu={onRowMenu}
        onleave={onRowLeave}
      />
    {:else}
      <div class="empty-state">
        <div class="empty-card">
          {#if phase === 'loading'}
            <span class="empty-kicker">NeoApeRadar · Loading</span>
            <h1>正在取回战绩</h1>
            <p>正在请求公开战绩并计算双方战力，请稍候。</p>
          {:else if phase === 'error'}
            <span class="empty-kicker">Load Failed</span>
            <h1>本场加载失败</h1>
            <p>{error ?? '未知错误'}</p>
            <div class="empty-actions">
              <button class="copy-btn" onclick={() => void refresh()}>重试</button>
              <button class="ghost-btn" onclick={openSettings}>打开设置</button>
            </div>
          {:else if !settings?.gamePath}
            <span class="empty-kicker">First Run</span>
            <h1>先设置游戏路径</h1>
            <p>选择 World of Warships 根目录（包含 replays 文件夹），之后会自动检测每场对局。</p>
            <div class="empty-actions">
              <button class="copy-btn" onclick={openSettings}>打开设置</button>
              <button class="ghost-btn" onclick={() => void previewSample()}>载入样例</button>
            </div>
          {:else}
            <span class="empty-kicker">Waiting</span>
            <h1>等待战斗开始</h1>
            <p>正在监听 replays 目录。进入对局后会自动加载，也可以手动刷新或打开回放文件。</p>
            <div class="empty-actions">
              <button class="copy-btn" onclick={() => void refresh()}>刷新</button>
              <button class="ghost-btn" onclick={() => void openReplay()}>打开回放</button>
              <button class="ghost-btn" onclick={openSettings}>设置</button>
            </div>
          {/if}
        </div>
      </div>
    {/if}
  </main>

  <OutputConsole
    text={battle?.outputText ?? ''}
    chunked={settings?.outputChunk ?? false}
    hasResults={results !== null}
    onresults={() => (resultsOpen = true)}
    oncopy={() => void copyOutput()}
  />
</div>

{#if hover && detailPosition}
  <DetailCard
    player={hover.player}
    side={hover.side}
    left={detailPosition.left}
    top={detailPosition.top}
  />
{/if}

{#if menu}
  <PlayerMenu
    player={menu.player}
    x={menu.x}
    y={menu.y}
    onselect={(status) => void selectWatch(status)}
    oncopy={() => void copyPlayerStats()}
    onclose={closeMenu}
  />
{/if}

{#if settingsOpen && settings}
  <SettingsPanel
    settings={settings}
    onsave={saveSettingsAction}
    onclose={() => (settingsOpen = false)}
    onscan={openGameData}
  />
{/if}

{#if gameDataOpen && gameData}
  <GameDataPanel report={gameData} onclose={() => (gameDataOpen = false)} />
{/if}

{#if resultsOpen && results}
  <ResultsPanel
    results={results}
    initialTab={resultTab}
    onclose={() => (resultsOpen = false)}
  />
{/if}

{#if toast}
  <Toast message={toast} />
{/if}
