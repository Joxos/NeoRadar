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
