<script lang="ts">
  import { onMount } from 'svelte';

  import BalancePanel from './lib/components/BalancePanel.svelte';
  import DetailCard from './lib/components/DetailCard.svelte';
  import PlayerMenu from './lib/components/PlayerMenu.svelte';
  import ResultsPanel from './lib/components/ResultsPanel.svelte';
  import SettingsPanel from './lib/components/SettingsPanel.svelte';
  import TeamTable from './lib/components/TeamTable.svelte';
  import TitleBar from './lib/components/TitleBar.svelte';
  import Toast from './lib/components/Toast.svelte';
  import { clockLabel, elapsedSince, formatPlayerStats, mapLabel } from './lib/format';
  import {
    copyText,
    getCurrentBattle,
    getSettings,
    isTauri,
    loadBattle,
    loadBattleResults,
    loadSampleBattle,
    onBattleEnded,
    onBattleProgress,
    onBattleReady,
    onBattleState,
    onToast,
    pickReplay,
    refreshBattle,
    saveSettings,
    setWatchStatus
  } from './lib/ipc';
  import type {
    BattlePhase,
    BattleProgressEvent,
    BattleResultsDto,
    BattlefieldDto,
    LogEntry,
    LogLevel,
    PlayerDto,
    SettingsDto,
    Side
  } from './lib/types';

  let battle = $state<BattlefieldDto | null>(null);
  let settings = $state<SettingsDto | null>(null);
  let phase = $state<BattlePhase>('idle');
  let error = $state<string | null>(null);
  let progress = $state<BattleProgressEvent | null>(null);
  let logs = $state<LogEntry[]>([]);
  let theme = $state<'dark' | 'light'>('dark');
  let now = $state(Date.now());
  let hover = $state<{ player: PlayerDto; side: Side; rect: DOMRect } | null>(null);
  let menu = $state<{ player: PlayerDto; x: number; y: number } | null>(null);
  let settingsOpen = $state(false);
  let results = $state<BattleResultsDto | null>(null);
  let resultsOpen = $state(false);
  let resultTab = $state<'overview' | 'team' | 'personal' | 'economy'>('overview');
  let toast = $state<string | null>(null);
  let toastTimer: ReturnType<typeof setTimeout> | null = null;
  let unlisten: Array<() => void> = [];
  let logSeq = 0;
  let loadedKey = '';

  const elapsed = $derived(battle ? elapsedSince(battle.startedAt, now) : '—');
  const needsSetup = $derived(settings !== null && !settings.gamePath);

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

    pushLog('info', '应用已启动');
    void (async () => {
      unlisten.push(await onBattleState(handleBattleState));
      unlisten.push(await onBattleReady(handleBattleReady));
      unlisten.push(await onBattleProgress(handleBattleProgress));
      unlisten.push(await onBattleEnded(handleBattleEnded));
      unlisten.push(await onToast(handleToast));
      await bootstrap(params);
      if (params.get('settings') === '1' && settings) {
        settingsOpen = true;
      }
      if (params.get('menu') === '1' && battle?.allies[0]) {
        menu = { player: battle.allies[0], x: 360, y: 190 };
      }
    })();

    return () => {
      clearInterval(timer);
      if (toastTimer) clearTimeout(toastTimer);
      for (const stop of unlisten) stop();
      unlisten = [];
    };
  });

  $effect(() => {
    document.documentElement.dataset.theme = theme;
    localStorage.setItem('neoradar-theme', theme);
  });

  function pushLog(level: LogLevel, message: string): void {
    logs.push({
      id: ++logSeq,
      time: clockLabel(new Date()),
      level,
      message
    });
    if (logs.length > 200) {
      logs.splice(0, logs.length - 200);
    }
  }

  async function bootstrap(params: URLSearchParams): Promise<void> {
    pushLog('info', '正在读取设置');
    try {
      settings = await getSettings();
      pushLog('success', '设置已载入');
    } catch (cause) {
      const text = message(cause);
      error = text;
      phase = 'error';
      pushLog('error', `设置读取失败：${text}`);
      return;
    }

    if (!isTauri) {
      if (params.get('setup') === '0') {
        settings = { ...settings, gamePath: 'preview' };
      }
      if (params.get('empty') === '1') {
        phase = 'idle';
        pushLog('info', '预览：空对局布局');
        return;
      }
      phase = 'loading';
      progress = { stage: 'source', done: 0, total: 0, message: '正在读取战斗文件' };
      try {
        applyBattle(await loadSampleBattle());
        pushLog('info', '浏览器预览：使用样例对局');
      } catch (cause) {
        const text = message(cause);
        error = text;
        phase = 'error';
        progress = null;
        pushLog('error', text);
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
      return;
    }

    if (!settings.gamePath) {
      phase = 'idle';
      pushLog('warn', '尚未设置游戏目录，等待配置');
      return;
    }

    const current = await getCurrentBattle().catch(() => null);
    if (current) {
      applyBattle(current);
      pushLog('info', '已恢复当前对局');
      return;
    }

    await refresh();
  }

  function applyBattle(dto: BattlefieldDto): void {
    const key = `${dto.startedAt ?? ''}|${dto.mapName ?? ''}|${dto.allies.length}v${dto.enemies.length}|${dto.allies[0]?.name ?? ''}`;
    if (key !== loadedKey) {
      loadedKey = key;
      pushLog(
        'success',
        `对局已载入：${mapLabel(dto.mapName)} · ${dto.allies.length}v${dto.enemies.length} · ${dto.dataSource}`
      );
    }
    battle = dto;
    phase = 'ready';
    error = null;
    progress = null;
    results = null;
    resultsOpen = false;
  }

  function handleBattleState(payload: { phase: string; message: string | null }): void {
    if (payload.phase === 'loading') {
      phase = 'loading';
      error = null;
      progress ??= { stage: 'source', done: 0, total: 0, message: '正在读取战斗文件' };
    } else if (payload.phase === 'error') {
      phase = 'error';
      progress = null;
      if (payload.message) {
        error = payload.message;
        pushLog('error', payload.message);
      }
    } else if (payload.phase === 'ready') {
      phase = 'ready';
      error = null;
      progress = null;
    }
  }

  function handleBattleProgress(payload: BattleProgressEvent): void {
    if (payload.stage === 'done') {
      progress = null;
      return;
    }
    progress = payload;
    if (payload.stage !== 'stats' || payload.total === 0) {
      return;
    }
    if (payload.done === 0) {
      pushLog('info', `开始取回 ${payload.total} 名玩家战绩`);
      return;
    }
    if (payload.done >= payload.total) {
      pushLog('success', '战绩取回完成');
      return;
    }
    const step = Math.max(1, Math.ceil(payload.total / 4));
    if (payload.done % step === 0) {
      pushLog('info', payload.message);
    }
  }

  function handleBattleReady(dto: BattlefieldDto): void {
    applyBattle(dto);
  }

  function handleBattleEnded(payload: { replayPath: string }): void {
    if (!battle) return;
    phase = 'ended';
    const name = payload.replayPath.split(/[\\/]/).pop() ?? '回放';
    pushLog('success', `战斗结束：${name}`);
    notify(`战斗结束：${name}`);
    void loadResults(payload.replayPath);
  }

  async function loadResults(replayPath: string): Promise<void> {
    try {
      results = await loadBattleResults(replayPath);
      resultsOpen = true;
      pushLog('success', '战斗结算已生成');
    } catch (cause) {
      const text = message(cause);
      pushLog('error', `结算数据读取失败：${text}`);
      notify(`结算数据读取失败：${text}`);
    }
  }

  function handleToast(payload: { level: string; message: string }): void {
    const level: LogLevel =
      payload.level === 'error' ? 'error' : payload.level === 'warn' ? 'warn' : 'info';
    pushLog(level, payload.message);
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
    if (!settings?.gamePath) {
      phase = 'idle';
      error = null;
      progress = null;
      pushLog('warn', '尚未设置游戏目录');
      notify('请先在设置中填写游戏路径');
      return;
    }
    error = null;
    phase = 'loading';
    progress = { stage: 'source', done: 0, total: 0, message: '正在读取战斗文件' };
    pushLog('info', '开始加载最近对局');
    try {
      const dto = await refreshBattle();
      if (dto) {
        applyBattle(dto);
      } else {
        battle = null;
        phase = 'idle';
        error = null;
        progress = null;
        pushLog('info', '未检测到 tempArenaInfo，等待对局');
      }
    } catch (cause) {
      const text = message(cause);
      if (text.includes('正在加载')) {
        phase = 'loading';
        return;
      }
      error = text;
      phase = 'error';
      progress = null;
      pushLog('error', text);
      notify(text);
    }
  }

  async function previewSample(): Promise<void> {
    phase = 'loading';
    error = null;
    progress = { stage: 'source', done: 0, total: 0, message: '正在读取战斗文件' };
    pushLog('info', '载入样例对局');
    try {
      applyBattle(await loadSampleBattle());
    } catch (cause) {
      const text = message(cause);
      error = text;
      phase = 'error';
      progress = null;
      pushLog('error', text);
      notify(text);
    }
  }

  async function openReplay(): Promise<void> {
    try {
      const path = await pickReplay();
      if (!path) return;
      phase = 'loading';
      error = null;
      progress = { stage: 'source', done: 0, total: 0, message: '正在读取回放文件' };
      pushLog('info', `打开回放：${path.split(/[\\/]/).pop() ?? path}`);
      applyBattle(await loadBattle(path));
    } catch (cause) {
      const text = message(cause);
      error = text;
      phase = 'error';
      progress = null;
      pushLog('error', text);
      notify(text);
    }
  }

  async function saveSettingsAction(next: SettingsDto): Promise<void> {
    try {
      const saved = await saveSettings(next);
      settings = saved;
      settingsOpen = false;
      pushLog('success', '设置已保存');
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
      const label = labels[next] ?? '已更新关注';
      pushLog('info', `${player.name}：${label}`);
      notify(label);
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
      pushLog('info', `已复制 ${current.player.name} 的战绩`);
      notify('已复制玩家战绩');
    } catch (cause) {
      notify(message(cause));
    }
  }

  function closeMenu(): void {
    menu = null;
  }
</script>

<div class="app" data-phase={phase}>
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
    <TeamTable
      players={battle?.allies ?? null}
      side="ally"
      aggregate={battle?.allyAggregate ?? null}
      onhover={onRowHover}
      onmenu={onRowMenu}
      onleave={onRowLeave}
    />
    <aside class="analysis">
      <BalancePanel
        {battle}
        {phase}
        {progress}
        {logs}
        hasResults={results !== null}
        {needsSetup}
        {error}
        onresults={() => (resultsOpen = true)}
        onretry={() => void refresh()}
        onopen={() => void openReplay()}
        onsetup={openSettings}
        onsample={() => void previewSample()}
      />
    </aside>
    <TeamTable
      players={battle?.enemies ?? null}
      side="enemy"
      aggregate={battle?.enemyAggregate ?? null}
      onhover={onRowHover}
      onmenu={onRowMenu}
      onleave={onRowLeave}
    />
  </main>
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
  />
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
