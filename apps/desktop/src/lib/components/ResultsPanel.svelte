<script lang="ts">
  import type { BattleResultsDto, PlayerDto, ResultTab } from '../types';
  import DetailedReport from './settlement/DetailedReport.svelte';
  import EconomyReport from './settlement/EconomyReport.svelte';
  import PersonalReport from './settlement/PersonalReport.svelte';
  import TeamReport from './settlement/TeamReport.svelte';

  let {
    results,
    initialTab = 'personal',
    rosterPlayers = [],
    onmenu,
    onclose
  }: {
    results: BattleResultsDto;
    initialTab?: ResultTab;
    rosterPlayers?: PlayerDto[];
    onmenu: (player: PlayerDto, event: MouseEvent) => void;
    onclose: () => void;
  } = $props();

  // svelte-ignore state_referenced_locally
  let activeTab = $state<ResultTab>(initialTab);

  const TABS: ReadonlyArray<{ id: ResultTab; label: string }> = [
    { id: 'personal', label: '个人成绩' },
    { id: 'team', label: '队伍成绩' },
    { id: 'detailed', label: '详细报告' },
    { id: 'economy', label: '银币与经验' }
  ];

  function moveTab(direction: number): void {
    const index = TABS.findIndex((tab) => tab.id === activeTab);
    const next = (index + direction + TABS.length) % TABS.length;
    activeTab = TABS[next].id;
  }

  function handleKeydown(event: KeyboardEvent): void {
    if (event.key === 'Escape') {
      event.preventDefault();
      onclose();
    } else if (event.key === 'ArrowLeft') {
      moveTab(-1);
    } else if (event.key === 'ArrowRight') {
      moveTab(1);
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<div class="settlement" role="dialog" aria-modal="true" aria-label="战斗结算">
  <div class="settlement-backdrop" aria-hidden="true"></div>

  <header class="settlement-top">
    <nav class="settlement-tabs" aria-label="结算页面">
      {#each TABS as tab (tab.id)}
        <button
          class="settlement-tab"
          class:active={activeTab === tab.id}
          onclick={() => (activeTab = tab.id)}
          aria-current={activeTab === tab.id ? 'page' : undefined}
        >
          {tab.label}
        </button>
      {/each}
    </nav>
    <button class="settlement-close" onclick={onclose} aria-label="关闭结算">
      <span>ESC</span><b>×</b>
    </button>
  </header>

  <main class="settlement-body">
    {#if activeTab === 'personal'}
      <PersonalReport {results} />
    {:else if activeTab === 'team'}
      <TeamReport {results} {rosterPlayers} {onmenu} />
    {:else if activeTab === 'detailed'}
      <DetailedReport {results} />
    {:else}
      <EconomyReport {results} />
    {/if}
  </main>

  <footer class="settlement-footer">
    <button class="settlement-return" onclick={onclose}>返回对局</button>
  </footer>
</div>

<style>
  .settlement {
    /* The settlement is a game-style overlay; keep its dark palette even when
       the app shell is in the light theme. */
    --text: #e8eef6;
    --text-2: #a7b4c4;
    --text-3: #6f7d8e;
    --line: rgba(255, 255, 255, 0.07);
    --line-strong: rgba(255, 255, 255, 0.12);
    --surface: #10161e;
    --surface-2: #151d27;
    --surface-3: #1a2330;
    color-scheme: dark;
    position: fixed;
    inset: 0;
    z-index: var(--z-results);
    display: flex;
    flex-direction: column;
    color: var(--text);
    background:
      radial-gradient(120% 74% at 50% -6%, rgba(93, 132, 153, 0.3), transparent 62%),
      linear-gradient(180deg, #1b2c37 0%, #14242e 45%, #0b1820 100%);
    overflow: hidden;
    isolation: isolate;
  }
  .settlement-backdrop {
    position: absolute;
    inset: 0;
    z-index: 0;
    pointer-events: none;
    background:
      radial-gradient(62% 44% at 18% 34%, rgba(86, 119, 131, 0.22), transparent 70%),
      radial-gradient(48% 36% at 82% 30%, rgba(46, 76, 91, 0.3), transparent 72%),
      radial-gradient(120% 56% at 50% 108%, rgba(17, 45, 48, 0.5), transparent 70%),
      repeating-linear-gradient(
        180deg,
        rgba(255, 255, 255, 0.012) 0,
        rgba(255, 255, 255, 0.012) 1px,
        transparent 1px,
        transparent 4px
      );
    opacity: 0.9;
  }
  .settlement::after {
    content: "";
    position: absolute;
    inset: 0;
    z-index: 0;
    pointer-events: none;
    box-shadow: inset 0 0 180px rgba(0, 0, 0, 0.45);
  }
  .settlement-top {
    position: relative;
    z-index: 2;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 10px;
    padding: 26px 20px 0;
    flex: 0 0 auto;
  }
  .settlement-tabs {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    width: min(980px, 70vw);
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 3px;
    background: rgba(8, 18, 25, 0.52);
    box-shadow: 0 1px 0 rgba(255, 255, 255, 0.05), 0 8px 24px rgba(0, 0, 0, 0.18);
    backdrop-filter: blur(10px);
    -webkit-backdrop-filter: blur(10px);
    overflow: hidden;
  }
  .settlement-tab {
    height: 38px;
    border: 0;
    border-right: 1px solid rgba(255, 255, 255, 0.06);
    background: transparent;
    color: rgba(218, 230, 238, 0.66);
    font: 600 13px/1 var(--font-ui);
    letter-spacing: 0.04em;
    cursor: pointer;
    transition: background 120ms ease, color 120ms ease;
  }
  .settlement-tab:last-child {
    border-right: 0;
  }
  .settlement-tab:hover {
    color: #f0f6fa;
    background: rgba(255, 255, 255, 0.045);
  }
  .settlement-tab.active {
    color: #17232c;
    background: linear-gradient(180deg, #eef2f4, #cdd7dc);
    box-shadow: inset 0 -2px 0 rgba(242, 179, 92, 0.8);
  }
  .settlement-close {
    position: absolute;
    top: 14px;
    right: 22px;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 26px;
    padding: 0 8px;
    border: 1px solid rgba(255, 255, 255, 0.14);
    border-radius: 3px;
    background: rgba(8, 18, 25, 0.48);
    color: rgba(226, 237, 243, 0.72);
    font: 600 10px/1 var(--font-mono);
    letter-spacing: 0.06em;
    cursor: pointer;
    transition: background 120ms ease, color 120ms ease;
  }
  .settlement-close:hover {
    background: rgba(71, 42, 42, 0.7);
    color: #fff;
  }
  .settlement-close b {
    font-size: 15px;
    line-height: 1;
    font-weight: 400;
  }
  .settlement-body {
    position: relative;
    z-index: 1;
    flex: 1 1 auto;
    min-height: 0;
    overflow: auto;
    scrollbar-width: thin;
    scrollbar-color: rgba(190, 210, 222, 0.22) transparent;
  }
  .settlement-footer {
    position: relative;
    z-index: 2;
    display: flex;
    justify-content: center;
    flex: 0 0 auto;
    padding: 10px 20px 16px;
  }
  .settlement-return {
    min-width: 190px;
    height: 32px;
    padding: 0 22px;
    border: 1px solid rgba(154, 214, 215, 0.28);
    border-radius: 2px;
    background: linear-gradient(180deg, rgba(74, 143, 149, 0.72), rgba(44, 94, 100, 0.82));
    color: #eef8f8;
    font: 600 12px/1 var(--font-ui);
    letter-spacing: 0.1em;
    cursor: pointer;
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.14), 0 4px 14px rgba(0, 0, 0, 0.2);
    transition: filter 120ms ease;
  }
  .settlement-return:hover {
    filter: brightness(1.12);
  }
  @media (max-width: 900px) {
    .settlement-tabs {
      width: calc(100vw - 90px);
    }
    .settlement-close span {
      display: none;
    }
  }
</style>
