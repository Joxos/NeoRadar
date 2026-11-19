<script lang="ts">
  /**
   * Composition root: create the independent state controllers once, wire
   * their lifecycle, and hand them to presentational components.
   */
  import { onMount } from 'svelte';

  import BattleWorkspace from './lib/components/BattleWorkspace.svelte';
  import DetailCard from './lib/components/DetailCard.svelte';
  import PlayerMenu from './lib/components/PlayerMenu.svelte';
  import ResultsPanel from './lib/components/ResultsPanel.svelte';
  import SettingsPanel from './lib/components/SettingsPanel.svelte';
  import TitleBar from './lib/components/TitleBar.svelte';
  import Toast from './lib/components/Toast.svelte';
  import { getAppInfo } from './lib/ipc';
  import { readPreviewOptions } from './lib/preview';
  import { BattleSession } from './lib/state/battleSession.svelte';
  import { RosterInteractions } from './lib/state/rosterInteractions.svelte';
  import { RunLog } from './lib/state/runLog.svelte';
  import { SettingsController } from './lib/state/settings.svelte';
  import { ThemeController } from './lib/state/theme.svelte';
  import { ToastController } from './lib/state/toast.svelte';
  import { checkForUpdates } from './lib/updater';
  import type { AppInfoDto, SettingsDto } from './lib/types';

  const options = readPreviewOptions();
  const log = new RunLog();
  const toast = new ToastController();
  const theme = new ThemeController();
  const settings = new SettingsController({ log, toast });
  const session = new BattleSession({ log, toast, settings });
  const roster = new RosterInteractions(session);
  let appInfo = $state<AppInfoDto | null>(null);
  const rosterPlayers = $derived(
    session.battle ? [...session.battle.allies, ...session.battle.enemies] : []
  );

  theme.restore();
  theme.preview(options.theme);
  if (options.resultTab) {
    session.resultTab = options.resultTab;
  }

  onMount(() => {
    void getAppInfo()
      .then((info) => {
        appInfo = info;
      })
      .catch(() => {
        // The version label is non-critical; the rest of the app still works.
      });

    session.start(options, () => {
      // Preview-only overlays; the packaged app never passes these params.
      if (options.showSettings && settings.value) {
        settings.open = true;
      }
      const firstAlly = session.battle?.allies[0];
      if (options.showMenu && firstAlly) {
        roster.openMenu(firstAlly, 360, 190);
      }
    });
    void checkForUpdates(log, toast);

    return () => {
      session.stop();
      toast.dispose();
    };
  });

  $effect(() => {
    theme.apply();
  });

  function openSettings(): void {
    if (settings.show()) {
      roster.dismiss();
    }
  }

  async function saveSettings(next: SettingsDto): Promise<void> {
    await settings.save(next);
    if (settings.value?.gamePath && !session.battle) {
      void session.refresh();
    }
  }

  function handleAction(action: string): void {
    if (action === 'refresh') {
      void session.refresh();
    } else if (action === 'open') {
      void session.openReplay();
    } else if (action === 'settings') {
      openSettings();
    }
  }
</script>

<div class="app" data-phase={session.phase}>
  <TitleBar
    appName={appInfo?.productName ?? ''}
    appVersion={appInfo?.version ?? ''}
    theme={theme.current}
    battle={session.battle}
    phase={session.phase}
    elapsed={session.elapsed}
    autoRefresh={session.autoRefresh}
    onToggleTheme={() => theme.toggle()}
    onToggleAutoRefresh={() => void session.setAutoRefresh(!session.autoRefresh)}
    onAction={handleAction}
  />
  <BattleWorkspace
    {session}
    {roster}
    needsSetup={settings.needsSetup}
    onsettings={openSettings}
  />
</div>

{#if roster.hover && roster.detailPosition}
  <DetailCard
    player={roster.hover.player}
    side={roster.hover.side}
    left={roster.detailPosition.left}
    top={roster.detailPosition.top}
  />
{/if}

{#if roster.menu}
  <PlayerMenu
    player={roster.menu.player}
    x={roster.menu.x}
    y={roster.menu.y}
    onselect={(status) => roster.selectWatch(status)}
    oncopy={() => roster.copyStats()}
    onclose={() => roster.closeMenu()}
  />
{/if}

{#if settings.open && settings.value}
  <SettingsPanel
    settings={settings.value}
    onsave={saveSettings}
    onclose={() => settings.close()}
  />
{/if}

{#if session.resultsOpen && session.results}
  <ResultsPanel
    results={session.results}
    initialTab={session.resultTab}
    {rosterPlayers}
    onmenu={(player, event) => roster.openMenu(player, event.clientX, event.clientY)}
    onclose={() => (session.resultsOpen = false)}
  />
{/if}

{#if toast.message}
  <Toast message={toast.message} />
{/if}
