<script lang="ts">
  import BalancePanel from './BalancePanel.svelte';
  import TeamTable from './TeamTable.svelte';
  import type { BattleSession } from '../state/battleSession.svelte';
  import type { RosterInteractions } from '../state/rosterInteractions.svelte';

  let {
    session,
    roster,
    needsSetup,
    onsettings
  }: {
    session: BattleSession;
    roster: RosterInteractions;
    needsSetup: boolean;
    onsettings: () => void;
  } = $props();
</script>

<main class="workspace">
  <TeamTable
    players={session.battle?.allies ?? null}
    side="ally"
    aggregate={session.battle?.allyAggregate ?? null}
    onhover={roster.onRowHover}
    onmenu={roster.onRowMenu}
    onleave={roster.onRowLeave}
  />
  <aside class="analysis">
    <BalancePanel
      battle={session.battle}
      phase={session.phase}
      progress={session.progress}
      logs={session.log.entries}
      hasResults={session.results !== null}
      needsSetup={needsSetup}
      error={session.error}
      onresults={() => (session.resultsOpen = true)}
      onretry={() => void session.refresh()}
      onopen={() => void session.openReplay()}
      onsetup={onsettings}
      onhover={roster.onRowHover}
      onleave={roster.onRowLeave}
    />
  </aside>
  <TeamTable
    players={session.battle?.enemies ?? null}
    side="enemy"
    aggregate={session.battle?.enemyAggregate ?? null}
    onhover={roster.onRowHover}
    onmenu={roster.onRowMenu}
    onleave={roster.onRowLeave}
  />
</main>

<style>
  /* ---------- workspace ---------- */
  .workspace {
    --row-pad: 10px;
    --row-gap: 6px;
    --w-account: 62px;
    --w-ship: 72px;
    --f-identity: clamp(13.5px, 1vh + 0.12vw, 16px);
    /* Roughly row height minus the seam: 8.3333vh ≈ one of 12 roster rows. */
    --tag-size: 56px;
    --roster-min: 459px;
    --roster-max: 720px;
    --center-min: 300px;
    --center-max: 560px;
    /* The rosters grow three times as fast as the center. Once a roster reaches
       720px the remaining width can go to the center, capped at 560px so the
       chart never becomes the dominant column. */
    display: flex;
    justify-content: center;
    gap: 10px;
    min-width: 0;
    min-height: 0;
    padding: 10px;
  }

  /* ---------- analysis ---------- */
  .analysis {
    flex: 1 1 var(--center-min);
    min-width: var(--center-min);
    max-width: var(--center-max);
    display: flex;
    flex-direction: column;
    min-height: 0;
  }
</style>
