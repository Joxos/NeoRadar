import { errorMessage } from '../errors';
import { elapsedSince, formatPlayerStats, mapLabel } from '../format';
import {
  copyText,
  getAutoRefresh,
  getCurrentBattle,
  getCurrentPhase,
  isTauri,
  loadBattle,
  loadBattleResults,
  onBattleEnded,
  onBattleProgress,
  onBattleReady,
  onBattleState,
  pickReplay,
  refreshBattle,
  setAutoRefresh as setAutoRefreshIpc,
  setWatchStatus
} from '../ipc';
import {
  BATTLE_PHASE,
  BATTLE_PROGRESS_STAGE,
  type BattleEndedEvent,
  type BattlePhase,
  type BattleProgressEvent,
  type BattleResultsDto,
  type BattleStateEvent,
  type BattlefieldDto,
  type PlayerDto,
  type ResultTab
} from '../types';
import { loadPreviewBattle, type PreviewOptions } from '../preview';
import { refreshGameAssets } from './gameAssets.svelte';
import type { RunLog } from './runLog.svelte';
import type { SettingsController } from './settings.svelte';
import type { ToastController } from './toast.svelte';

const WATCH_RESULT_LABELS: Record<string, string> = {
  none: '已取消关注',
  positive: '已标记正向关注',
  negative: '已标记负向关注',
  cheater: '已标记作弊嫌疑'
};

/**
 * The battle session owns everything driven by the Rust backend:
 * current battlefield, loading state, progress, run log, results and the
 * watch/copy actions that mutate a player. Settings, theme and pure hover
 * interactions live in their own controllers.
 */
export class BattleSession {
  battle = $state<BattlefieldDto | null>(null);
  phase = $state<BattlePhase>(BATTLE_PHASE.Idle);
  error = $state<string | null>(null);
  progress = $state<BattleProgressEvent | null>(null);
  results = $state<BattleResultsDto | null>(null);
  resultsOpen = $state(false);
  resultTab = $state<ResultTab>('personal');
  now = $state(Date.now());
  autoRefresh = $state(true);

  elapsed = $derived(this.battle ? elapsedSince(this.battle.startedAt, this.now) : '—');

  readonly log: RunLog;

  #toast: ToastController;
  #settings: SettingsController;

  #listeners: Array<() => void> = [];
  #timer: ReturnType<typeof setInterval> | null = null;
  #alive = false;
  #loadedKey = '';
  #progressStarted = false;
  #progressCompleted = false;

  constructor(deps: {
    log: RunLog;
    toast: ToastController;
    settings: SettingsController;
  }) {
    this.log = deps.log;
    this.#toast = deps.toast;
    this.#settings = deps.settings;
  }

  /** Registers backend events, starts the elapsed clock and bootstraps. */
  start(options: PreviewOptions, afterBootstrap?: () => void): void {
    this.#alive = true;
    this.log.push('info', '应用已启动');
    this.#timer = setInterval(() => {
      // Live battles tick; ended and historical battles are frozen.
      if (
        this.phase !== BATTLE_PHASE.Ended &&
        this.phase !== BATTLE_PHASE.Historical
      ) {
        this.now = Date.now();
      }
    }, 1000);
    void this.#run(options, afterBootstrap);
  }

  stop(): void {
    this.#alive = false;
    if (this.#timer) {
      clearInterval(this.#timer);
      this.#timer = null;
    }
    for (const stop of this.#listeners) {
      stop();
    }
    this.#listeners = [];
  }

  async setAutoRefresh(enabled: boolean): Promise<void> {
    this.autoRefresh = enabled;
    try {
      await setAutoRefreshIpc(enabled);
    } catch (cause) {
      const text = errorMessage(cause);
      this.log.push('error', `自动刷新切换失败：${text}`, 'settings');
      this.#toast.notify(text);
    }
  }

  async #run(options: PreviewOptions, afterBootstrap?: () => void): Promise<void> {
    const listeners: Array<() => void> = [];
    listeners.push(await onBattleState((payload) => this.#handleBattleState(payload)));
    listeners.push(await onBattleReady((dto) => this.#handleBattleReady(dto)));
    listeners.push(await onBattleProgress((payload) => this.#handleBattleProgress(payload)));
    listeners.push(await onBattleEnded((payload) => this.#handleBattleEnded(payload)));

    if (!this.#alive) {
      for (const stop of listeners) {
        stop();
      }
      return;
    }
    this.#listeners = listeners;
    void getAutoRefresh()
      .then((enabled) => {
        this.autoRefresh = enabled;
      })
      .catch(() => {
        // The backend default is enabled; keep the local default.
      });

    await this.#bootstrap(options);
    if (this.#alive) {
      afterBootstrap?.();
    }
  }

  async #bootstrap(options: PreviewOptions): Promise<void> {
    try {
      await this.#settings.load();
    } catch (cause) {
      const text = errorMessage(cause);
      this.error = text;
      this.phase = BATTLE_PHASE.Error;
      this.log.push('error', `设置读取失败：${text}`, 'settings');
      return;
    }

    if (!isTauri) {
      if (options.skipSetup) {
        this.#settings.overrideGamePath('preview');
      }
      if (options.empty) {
        this.phase = BATTLE_PHASE.Idle;
        this.log.push('info', '预览：空对局布局', 'preview');
        return;
      }
      this.phase = BATTLE_PHASE.Loading;
      this.progress = { stage: BATTLE_PROGRESS_STAGE.Source, done: 0, total: 0, message: '正在读取战斗文件' };
      try {
        this.#applyBattle(await loadPreviewBattle());
        this.log.push('info', '浏览器预览：使用样例对局', 'preview');
      } catch (cause) {
        const text = errorMessage(cause);
        this.error = text;
        this.phase = BATTLE_PHASE.Error;
        this.progress = null;
        this.log.push('error', text, 'preview');
      }
      if (options.showResults) {
        try {
          const response = await fetch('/sample-results.json');
          this.results = (await response.json()) as BattleResultsDto;
          this.resultsOpen = true;
        } catch (cause) {
          const text = `样例结算加载失败：${errorMessage(cause)}`;
          this.log.push('error', text, 'results');
          this.#toast.notify(text);
        }
      }
      return;
    }

    if (!this.#settings.value?.gamePath) {
      this.phase = BATTLE_PHASE.Idle;
      this.log.push('warn', '尚未设置游戏目录，等待配置', 'settings');
      return;
    }

    const current = await getCurrentBattle().catch(() => null);
    if (current) {
      const phase = (await getCurrentPhase().catch(() => null)) ?? BATTLE_PHASE.Ready;
      this.#applyBattle(current, phase);
      this.log.push('info', '已恢复当前对局', 'load');
      return;
    }

    await this.refresh();
  }

  #applyBattle(dto: BattlefieldDto, phase: BattlePhase = BATTLE_PHASE.Ready): void {
    const key = `${dto.startedAt ?? ''}|${dto.mapName ?? ''}|${dto.allies.length}v${dto.enemies.length}|${dto.allies[0]?.name ?? ''}`;
    if (key !== this.#loadedKey) {
      this.#loadedKey = key;
      this.log.push(
        'success',
        `对局已载入：${mapLabel(dto.mapName)} · ${dto.allies.length}v${dto.enemies.length} · ${dto.dataSource}`,
        'load'
      );
    }
    this.battle = dto;
    this.phase = phase;
    this.error = null;
    this.progress = null;
    this.results = null;
    this.resultsOpen = false;
    void refreshGameAssets(this.battle, this.results);
  }

  #handleBattleState(payload: BattleStateEvent): void {
    if (payload.phase === BATTLE_PHASE.Loading) {
      this.phase = BATTLE_PHASE.Loading;
      this.error = null;
      this.#resetProgressLog();
      this.progress ??= {
        stage: BATTLE_PROGRESS_STAGE.Source,
        done: 0,
        total: 0,
        message: '正在读取战斗文件'
      };
    } else if (payload.phase === BATTLE_PHASE.Error) {
      this.phase = BATTLE_PHASE.Error;
      this.progress = null;
      if (payload.message) {
        this.error = payload.message;
        // The Rust side already logged this failure; keep only the UI copy.
        this.log.push('error', payload.message, 'load', false);
      }
    } else if (
      payload.phase === BATTLE_PHASE.Ready ||
      payload.phase === BATTLE_PHASE.Historical
    ) {
      this.phase = payload.phase;
      this.error = null;
      this.progress = null;
    }
  }

  #handleBattleProgress(payload: BattleProgressEvent): void {
    if (payload.stage === BATTLE_PROGRESS_STAGE.Done) {
      this.progress = null;
      return;
    }
    this.progress = payload;
    if (payload.stage !== BATTLE_PROGRESS_STAGE.Stats || payload.total === 0) {
      return;
    }
    if (payload.done === 0) {
      if (!this.#progressStarted) {
        this.#progressStarted = true;
        this.log.push('info', `开始取回 ${payload.total} 名玩家战绩`, 'provider');
      }
      return;
    }
    if (payload.done >= payload.total && !this.#progressCompleted) {
      this.#progressCompleted = true;
      this.log.push('success', '战绩取回完成', 'provider');
    }
  }

  #handleBattleReady(dto: BattlefieldDto): void {
    this.#applyBattle(dto);
  }

  #handleBattleEnded(payload: BattleEndedEvent): void {
    if (!this.battle) {
      return;
    }
    this.phase = BATTLE_PHASE.Ended;
    const name = payload.replayPath.split(/[\\/]/).pop() ?? '回放';
    this.log.push('success', `战斗结束：${name}`, 'results');
    this.#toast.notify(`战斗结束：${name}`);
    void this.#loadResults(payload.replayPath);
  }

  #resetProgressLog(): void {
    this.#progressStarted = false;
    this.#progressCompleted = false;
  }

  async #loadResults(replayPath: string, open = true): Promise<void> {
    try {
      this.results = await loadBattleResults(replayPath);
      if (open) {
        this.resultsOpen = true;
      }
      this.log.push('success', '战斗结算已生成', 'results');
      void refreshGameAssets(this.battle, this.results);
    } catch (cause) {
      const text = errorMessage(cause);
      // The Rust results command already logged the technical failure.
      this.log.push('error', `结算数据读取失败：${text}`, 'results', false);
      this.#toast.notify(`结算数据读取失败：${text}`);
    }
  }

  async #previewBattle(): Promise<void> {
    this.#resetProgressLog();
    this.phase = BATTLE_PHASE.Loading;
    this.error = null;
    this.progress = { stage: BATTLE_PROGRESS_STAGE.Source, done: 0, total: 0, message: '正在读取战斗文件' };
    try {
      this.#applyBattle(await loadPreviewBattle());
    } catch (cause) {
      const text = errorMessage(cause);
      this.error = text;
      this.phase = BATTLE_PHASE.Error;
      this.progress = null;
      this.log.push('error', text, 'preview');
      this.#toast.notify(text);
    }
  }

  async refresh(): Promise<void> {
    if (!isTauri) {
      await this.#previewBattle();
      return;
    }
    if (!this.#settings.value?.gamePath) {
      this.phase = BATTLE_PHASE.Idle;
      this.error = null;
      this.progress = null;
      this.log.push('warn', '尚未设置游戏目录', 'settings');
      this.#toast.notify('请先在设置中填写游戏路径');
      return;
    }
    this.#resetProgressLog();
    this.error = null;
    this.phase = BATTLE_PHASE.Loading;
    this.progress = { stage: BATTLE_PROGRESS_STAGE.Source, done: 0, total: 0, message: '正在读取战斗文件' };
    this.log.push('info', '开始加载最近对局', 'load');
    try {
      const dto = await refreshBattle();
      if (dto) {
        this.#applyBattle(dto);
      } else {
        this.battle = null;
        this.phase = BATTLE_PHASE.Idle;
        this.error = null;
        this.progress = null;
        this.log.push('info', '未检测到 tempArenaInfo，等待对局', 'load');
      }
    } catch (cause) {
      const text = errorMessage(cause);
      if (text.includes('正在加载')) {
        this.phase = BATTLE_PHASE.Loading;
        return;
      }
      this.error = text;
      this.phase = BATTLE_PHASE.Error;
      this.progress = null;
      this.#toast.notify(text);
    }
  }

  async openReplay(): Promise<void> {
    try {
      const path = await pickReplay();
      if (!path) {
        return;
      }
      this.#resetProgressLog();
      this.phase = BATTLE_PHASE.Loading;
      this.error = null;
      this.progress = {
        stage: BATTLE_PROGRESS_STAGE.Source,
        done: 0,
        total: 0,
        message: '正在读取回放文件'
      };
      this.log.push('info', `打开回放：${path.split(/[\\/]/).pop() ?? path}`, 'load');
      const historical = path.toLowerCase().endsWith('.wowsreplay');
      if (historical) {
        // Otherwise the arena watcher would replace this replay a few seconds
        // later with the current live battle.
        await this.setAutoRefresh(false);
      }
      this.#applyBattle(
        await loadBattle(path),
        historical ? BATTLE_PHASE.Historical : BATTLE_PHASE.Ready
      );
      if (historical) {
        // A completed replay carries its settlement: load it silently so the
        // 结算 button appears.
        void this.#loadResults(path, false);
      }
    } catch (cause) {
      const text = errorMessage(cause);
      this.error = text;
      this.phase = BATTLE_PHASE.Error;
      this.progress = null;
      this.#toast.notify(text);
    }
  }

  async toggleWatch(player: PlayerDto, status: string): Promise<void> {
    if (player.accountId === null) {
      this.log.push('warn', `${player.name} 没有账号 ID（可能是机器人）`, 'watch');
      this.#toast.notify('该玩家没有账号 ID（可能是机器人）');
      return;
    }
    const next = status !== 'none' && player.watchStatus === status ? 'none' : status;
    try {
      this.battle = await setWatchStatus(player.accountId, player.server, next);
      const label = WATCH_RESULT_LABELS[next] ?? '已更新关注';
      this.log.push('info', `${player.name}：${label}`, 'watch');
      this.#toast.notify(label);
    } catch (cause) {
      const text = errorMessage(cause);
      this.log.push('error', `关注更新失败：${text}`, 'watch');
      this.#toast.notify(text);
    }
  }

  async copyPlayerStats(player: PlayerDto): Promise<void> {
    try {
      await copyText(formatPlayerStats(player));
      this.log.push('info', `已复制 ${player.name} 的战绩`, 'ui');
      this.#toast.notify('已复制玩家战绩');
    } catch (cause) {
      const text = errorMessage(cause);
      this.log.push('error', `复制战绩失败：${text}`, 'ui');
      this.#toast.notify(text);
    }
  }
}
