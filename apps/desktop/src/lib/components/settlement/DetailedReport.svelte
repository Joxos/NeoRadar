<script lang="ts">
  import type { BattleResultsDto } from '../../types';
  import {
    clockLabel,
    damageLineLabel,
    distanceLabel,
    gt,
    intText,
    pairText,
    startTimeLabel
  } from '../../settlement/labels';
  import { clanColorStyle, tierLabel } from '../../format';
  import DetailRow from './DetailRow.svelte';
  import ShipSilhouette from './ShipSilhouette.svelte';

  let { results }: { results: BattleResultsDto } = $props();

  let cardEl = $state<HTMLDivElement | null>(null);
  const report = $derived(results.selfReport);
  const cards = $derived.by(() => {
    if (!report) {
      return [];
    }
    const found: Array<{
      accountId: number;
      damage: number;
      hits: number;
      killed: boolean;
      player: (typeof results.players)[number];
    }> = [];
    for (const interaction of report.interactions) {
      const player = results.players.find(
        (candidate) => candidate.accountId === interaction.accountId
      );
      if (player && interaction.damage > 0) {
        found.push({ ...interaction, player });
      }
    }
    return found;
  });

  const otherRows = $derived.by(() => {
    if (!report) {
      return [];
    }
    const rows: Array<{ label: string; value: string }> = [];
    if (report.fire.count > 0 || report.fire.damage > 0) {
      rows.push({ label: gt('IDS_BATTLE_STATS_FIRES'), value: pairText(report.fire.count, report.fire.damage) });
    }
    if (report.flood.count > 0 || report.flood.damage > 0) {
      rows.push({ label: gt('IDS_BATTLE_STATS_FLOODS'), value: pairText(report.flood.count, report.flood.damage) });
    }
    if (report.ramDamage > 0) {
      rows.push({ label: gt('IDS_BATTLE_STATS_RAMS'), value: intText(report.ramDamage) });
    }
    for (const line of report.extraDamage) {
      rows.push({ label: damageLineLabel(line.labelKey), value: pairText(line.hits, line.damage) });
    }
    if (report.otherRemainder > 0) {
      rows.push({ label: gt('IDS_ADDITIONAL'), value: intText(report.otherRemainder) });
    }
    return rows;
  });

  const receivedRows = $derived.by(() => {
    if (!report) {
      return [];
    }
    const received = report.received;
    const rows: Array<{ label: string; value: string }> = [];
    if (received.rockets.hits > 0 || received.rockets.damage > 0) {
      rows.push({ label: gt('IDS_ROCKETS'), value: pairText(received.rockets.hits, received.rockets.damage) });
    }
    if (received.torpedoes.hits > 0 || received.torpedoes.damage > 0) {
      rows.push({ label: gt('IDS_TORPEDOES'), value: pairText(received.torpedoes.hits, received.torpedoes.damage) });
    }
    if (received.bombs.damage > 0) {
      rows.push({ label: gt('IDS_BOMBS'), value: pairText(received.bombs.hits, received.bombs.damage) });
    }
    if (received.torpedoBombs.damage > 0) {
      rows.push({
        label: gt('IDS_BOMBS'),
        value: pairText(received.torpedoBombs.hits, received.torpedoBombs.damage)
      });
    }
    if (received.skipBombs.damage > 0) {
      rows.push({ label: gt('IDS_RIBBON_SUBRIBBON_BOMB_RICOCHET'), value: pairText(received.skipBombs.hits, received.skipBombs.damage) });
    }
    if (received.depthBombs.damage > 0) {
      rows.push({
        label: gt('IDS_BATTLE_STATS_DBOMB'),
        value: pairText(received.depthBombs.hits, received.depthBombs.damage)
      });
    }
    if (received.fire.count > 0 || received.fire.damage > 0) {
      rows.push({ label: gt('IDS_BATTLE_STATS_FIRES'), value: pairText(received.fire.count, received.fire.damage) });
    }
    if (received.flood.count > 0 || received.flood.damage > 0) {
      rows.push({ label: gt('IDS_BATTLE_STATS_FLOODS'), value: pairText(received.flood.count, received.flood.damage) });
    }
    if (received.ramDamage > 0) {
      rows.push({ label: gt('IDS_BATTLE_STATS_RAMS'), value: intText(received.ramDamage) });
    }
    for (const line of received.other) {
      rows.push({ label: damageLineLabel(line.labelKey), value: pairText(line.hits, line.damage) });
    }
    return rows;
  });

  function scrollCards(direction: number): void {
    cardEl?.scrollBy({ left: direction * 320, behavior: 'smooth' });
  }

  $effect(() => {
    const track = cardEl;
    if (!track) {
      return;
    }
    const onWheel = (event: WheelEvent) => {
      event.preventDefault();
      track.scrollBy({ left: event.deltaY + event.deltaX });
    };
    track.addEventListener('wheel', onWheel, { passive: false });
    return () => track.removeEventListener('wheel', onWheel);
  });
</script>

<div class="detailed-report">
  {#if report}
    <div class="detail-cards">
      <button class="card-arrow" onclick={() => scrollCards(-1)} aria-label="向左">‹</button>
      <div class="card-track" bind:this={cardEl}>
        {#each cards as card (card.accountId)}
          {@const sunk = !card.player.isAlive}
          <article class="enemy-card" class:killed={sunk}>
            <ShipSilhouette ship={card.player.ship} size="lg" dead={sunk} mirrored={!card.player.ally} />
            <div class="card-ship">
              <span class="card-tier">{tierLabel(card.player.ship.tier)}</span>
              <span class="card-name" class:hollow-name={sunk}>{card.player.ship.name}</span>
            </div>
            <div class="card-player">
              {#if card.player.clanTag}<span class="clan" style:color={clanColorStyle(card.player.clanColor)}>[{card.player.clanTag}]</span>{/if}
              <span class:hollow-name={sunk}>{card.player.name}</span>
            </div>
            <div class="card-damage">
              {intText(card.damage)}
            </div>
          </article>
        {/each}
      </div>
      <button class="card-arrow" onclick={() => scrollCards(1)} aria-label="向右">›</button>
    </div>

    <div class="detail-grid">
      <section class="detail-col left-col" aria-label={gt('IDS_BATTLE_STATS_CAUSED_DAMAGE')}>
        <DetailRow label={gt('IDS_BATTLE_STATS_CAUSED_DAMAGE')} value={intText(report.damage)} strong band />
        <DetailRow band label={gt('IDS_MAIN_CALIBER')} value={pairText(report.mainBattery.hits, report.mainBattery.damage)} strong />
        <DetailRow label={gt('IDS_BATTLE_STATS_AMMO_HE')} value={pairText(report.mainBattery.he.hits, report.mainBattery.he.damage)} sub />
        <DetailRow label={gt('IDS_SHOTS')} value={intText(report.mainBattery.he.shots)} sub />
        <DetailRow label={gt('IDS_BATTLEHINT_TYPE_AP')} value={pairText(report.mainBattery.ap.hits, report.mainBattery.ap.damage)} sub />
        <DetailRow label={gt('IDS_SHOTS')} value={intText(report.mainBattery.ap.shots)} sub />
        {#if report.mainBattery.sap.hits > 0 || report.mainBattery.sap.damage > 0 || report.mainBattery.sap.shots > 0}
          <DetailRow label={gt('IDS_BATTLEHINT_TYPE_CS')} value={pairText(report.mainBattery.sap.hits, report.mainBattery.sap.damage)} sub />
          <DetailRow label={gt('IDS_SHOTS')} value={intText(report.mainBattery.sap.shots)} sub />
        {/if}

        <DetailRow band label={gt('IDS_BATTLE_STATS_AIRPLANES_AIRSUP')} value={pairText(report.airstrike.hits, report.airstrike.damage)} strong />
        <DetailRow label={gt('IDS_BATTLE_STATS_DBOMB')} value={pairText(report.airstrike.depth.hits, report.airstrike.depth.damage)} sub />
        <DetailRow label={gt('IDS_BATTLE_STATS_DBOMBS_RELEASED')} value={intText(report.airstrike.bombsReleased)} sub />
        {#if report.airstrike.bombs.damage > 0}
          <DetailRow label={gt('IDS_BOMBS')} value={pairText(report.airstrike.bombs.hits, report.airstrike.bombs.damage)} sub />
        {/if}
        {#if report.airstrike.torpedoes.damage > 0}
          <DetailRow label={gt('IDS_TORPEDOES')} value={pairText(report.airstrike.torpedoes.hits, report.airstrike.torpedoes.damage)} sub />
        {/if}
        {#if report.airstrike.rockets.damage > 0}
          <DetailRow label={gt('IDS_ROCKETS')} value={pairText(report.airstrike.rockets.hits, report.airstrike.rockets.damage)} sub />
        {/if}
        {#if report.airstrike.skip.damage > 0}
          <DetailRow label={gt('IDS_RIBBON_SUBRIBBON_BOMB_RICOCHET')} value={pairText(report.airstrike.skip.hits, report.airstrike.skip.damage)} sub />
        {/if}

        <DetailRow band label={gt('IDS_SECONDARY_CALIBER')} value={pairText(report.secondary.hits, report.secondary.damage)} strong />
        <DetailRow label={gt('IDS_BATTLE_STATS_AMMO_HE')} value={pairText(report.secondary.he.hits, report.secondary.he.damage)} sub />
        <DetailRow label={gt('IDS_SHOTS')} value={intText(report.secondary.he.shots)} sub />
        {#if report.secondary.ap.hits > 0 || report.secondary.ap.damage > 0}
          <DetailRow label={gt('IDS_BATTLEHINT_TYPE_AP')} value={pairText(report.secondary.ap.hits, report.secondary.ap.damage)} sub />
          <DetailRow label={gt('IDS_SHOTS')} value={intText(report.secondary.ap.shots)} sub />
        {/if}
        {#if report.secondary.sap.hits > 0 || report.secondary.sap.damage > 0}
          <DetailRow label={gt('IDS_BATTLEHINT_TYPE_CS')} value={pairText(report.secondary.sap.hits, report.secondary.sap.damage)} sub />
          <DetailRow label={gt('IDS_SHOTS')} value={intText(report.secondary.sap.shots)} sub />
        {/if}

        {#if report.torpedo.hits > 0 || report.torpedo.damage > 0}
          <DetailRow label={gt('IDS_TORPEDOES')} value={pairText(report.torpedo.hits, report.torpedo.damage)} strong />
        {/if}

        <DetailRow band label={gt('IDS_ADDITIONAL')} value={intText(report.otherDamage)} strong />
        {#each otherRows as row (row.label)}
          <DetailRow label={row.label} value={row.value} sub />
        {/each}

        <DetailRow label={gt('IDS_BATTLE_STATS_CAUSED_DAMAGE_TO_PLANES')} value={intText(report.damageToPlanes)} strong band />
        <DetailRow label={gt('IDS_AIR_DEFENSE')} value={intText(report.damageAirDefense)} sub />
        {#if report.damagePlanesByPlane > 0}
          <DetailRow label={gt('IDS_FIGHTER')} value={intText(report.damagePlanesByPlane)} sub />
        {/if}
      </section>

      <section class="detail-col mid-col" aria-label="团队表现">
        <DetailRow label={gt('IDS_DESTROYED_ENEMY_SHIPS_RESULT_SCREEN')} value={intText(report.shipsKilled)} strong band />
        <DetailRow label={gt('IDS_SHIPS_DAMAGED')} value={intText(report.shipsDamaged)} strong band />
        <DetailRow label={gt('IDS_BATTLE_STATS_PLANES_DESTROYED')} value={intText(report.planesKilled)} strong band />
        {#if report.planesKilledByShip > 0}
          <div class="detail-icon-row band">
            <svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
              <circle cx="12" cy="12" r="4.4" />
              <circle cx="12" cy="12" r="1.1" fill="currentColor" />
              <path d="M12 3v3.6M12 17.4V21M3 12h3.6M17.4 12H21M5.4 5.4l2.5 2.5M16.1 16.1l2.5 2.5M18.6 5.4l-2.5 2.5M7.9 16.1l-2.5 2.5" />
            </svg>
            <b>{intText(report.planesKilledByShip)}</b>
          </div>
        {/if}
        {#if report.planesKilledByPlane > 0}
          <div class="detail-icon-row">
            <svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
              <path d="M12 3.4c.9 0 1.5.8 1.5 1.7v4.2l6.6 3.9v1.6l-6.6-1.9v4l2.3 1.7v1.4L12 19.2l-3.8.8v-1.4l2.3-1.7v-4l-6.6 1.9v-1.6l6.6-3.9V5.1c0-.9.6-1.7 1.5-1.7z" />
            </svg>
            <b>{intText(report.planesKilledByPlane)}</b>
          </div>
        {/if}

        <div class="detail-section-band">{gt('IDS_BATTLE_STATS_COMMAND_RESULTS')}</div>
        <DetailRow label={gt('IDS_BATTLE_STATS_SCOUTING_DAMAGE')} value={intText(report.scoutingDamage)} />
        <DetailRow label={gt('IDS_BATTLE_STATS_AGRO')} value={intText(report.potentialDamage)} />
        <DetailRow label={gt('IDS_BATTLE_STATS_PLANES_SPOTTED')} value={intText(report.planesSpotted)} />
        <DetailRow label={gt('IDS_BATTLE_STATS_CAPTURE_POINTS')} value={`${intText(report.capturePoints)} / ${intText(report.teamCapturePoints)}`} />
        <DetailRow label={gt('IDS_BATTLE_STATS_DEFENCE_POINTS')} value={`${intText(report.defensePoints)} / ${intText(report.teamDefensePoints)}`} />

        <div class="detail-section-band target-band">
          <span>{gt('IDS_BATTLE_STATS_VICTORY_POINTS')}</span>
          <b>{intText(report.victoryPoints)}</b>
        </div>

        <div class="detail-section-band">{gt('IDS_BATTLE_STATS_TIME_AND_SPACE')}</div>
        <DetailRow label={gt('IDS_BATTLE_STATS_BATTLE_STARTED')} value={startTimeLabel(results.startTime)} />
        <DetailRow label={gt('IDS_BATTLE_STATS_BATTLE_TIME')} value={clockLabel(results.durationSec)} />
        <DetailRow label={gt('IDS_BATTLE_STATS_ALIVE_TIME')} value={clockLabel(report.lifeTimeSec)} />
        <DetailRow label={gt('IDS_BATTLE_STATS_DISTANCE')} value={distanceLabel(report.distance)} />
      </section>

      <section class="detail-col right-col" aria-label={gt('IDS_BATTLE_STATS_TAKEN_DAMAGE')}>
        <DetailRow label={gt('IDS_BATTLE_STATS_TAKEN_DAMAGE')} value={intText(report.received.total)} strong band right />
        <DetailRow band label="火炮" value={pairText(report.received.guns.hits, report.received.guns.damage)} strong right />
        <DetailRow label={gt('IDS_BATTLE_STATS_AMMO_HE')} value={pairText(report.received.guns.he.hits, report.received.guns.he.damage)} sub right />
        <DetailRow label={gt('IDS_BATTLEHINT_TYPE_AP')} value={pairText(report.received.guns.ap.hits, report.received.guns.ap.damage)} sub right />
        {#if report.received.guns.sap.hits > 0 || report.received.guns.sap.damage > 0}
          <DetailRow label={gt('IDS_BATTLEHINT_TYPE_CS')} value={pairText(report.received.guns.sap.hits, report.received.guns.sap.damage)} sub right />
        {/if}
        {#each receivedRows as row (row.label)}
          <DetailRow label={row.label} value={row.value} right />
        {/each}

        <DetailRow label={gt('IDS_DAMAGED_MODULES')} value={intText(report.received.modules)} strong band right />
        {#if report.received.aaModules > 0}
          <div class="detail-icon-row right-icon band">
            <svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
              <circle cx="12" cy="12" r="7.4" />
              <path d="M12 4.6v3M12 16.4v3M4.6 12h3M16.4 12h3M7 7l2 2M15 15l2 2M17 7l-2 2M9 15l-2 2" />
              <path d="M9.2 10.4l5.6 3.2M14.8 10.4l-5.6 3.2" />
            </svg>
            <b>{intText(report.received.aaModules)}</b>
          </div>
        {/if}
        <DetailRow label={gt('IDS_RECEIVED_AIRPLANES_KILLED')} value={intText(report.received.planesLost)} strong band right />
      </section>
    </div>
  {:else}
    <div class="detail-empty">这条回放没有可用的详细报告字段。</div>
  {/if}
</div>

<style>
  .detailed-report {
    display: flex;
    flex-direction: column;
    justify-content: center;
    width: min(100%, 1440px);
    min-height: 100%;
    margin: 0 auto;
    padding: clamp(14px, 2.4vh, 26px) clamp(14px, 2.4vw, 40px) 34px;
  }
  .detail-cards {
    display: flex;
    align-items: stretch;
    gap: 6px;
    margin-bottom: clamp(10px, 1.6vh, 18px);
  }
  .card-arrow {
    flex: 0 0 22px;
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 4px;
    background: rgba(9, 19, 26, 0.35);
    color: rgba(220, 232, 240, 0.6);
    font-size: 20px;
    line-height: 1;
    cursor: pointer;
    transition: background 120ms ease, color 120ms ease;
  }
  .card-arrow:hover {
    background: rgba(40, 63, 78, 0.6);
    color: #fff;
  }
  .card-track {
    display: flex;
    flex: 1 1 auto;
    gap: 7px;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .card-track::-webkit-scrollbar {
    display: none;
  }
  .enemy-card {
    display: flex;
    flex: 1 0 230px;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 2px;
    min-width: 0;
    max-width: 380px;
    padding: 10px 12px 8px;
    border: 1px solid rgba(255, 255, 255, 0.07);
    background: linear-gradient(180deg, rgba(33, 53, 66, 0.64), rgba(15, 28, 37, 0.55));
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.06);
  }
  .card-ship {
    display: flex;
    align-items: baseline;
    gap: 5px;
    margin-top: 4px;
    color: #f1f6f9;
    font-size: 14px;
    font-weight: 600;
    white-space: nowrap;
  }
  .card-tier {
    color: #b8c7d1;
    font: 600 11px/1 var(--font-mono);
  }
  .card-player {
    max-width: 100%;
    overflow: hidden;
    color: #c8d6df;
    font-size: 11.5px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .card-damage {
    display: flex;
    align-items: center;
    gap: 5px;
    margin-top: 2px;
    color: #f4f8fa;
    font: 600 clamp(16px, 1.7vh, 22px)/1 var(--font-mono);
    font-variant-numeric: tabular-nums;
  }
  .clan {
    color: #d9b56f;
    font: 600 10.5px/1 var(--font-mono);
  }
  .detail-grid {
    display: grid;
    grid-template-columns: minmax(0, 1.1fr) minmax(0, 1fr) minmax(0, 1.1fr);
    gap: 8px;
    align-items: start;
    /* Absorbed from the old global `.detail-grid` popover rule: the report was
       silently inheriting it. Kept for a pixel-identical first step; review
       whether the extra 10px is actually wanted. */
    margin-top: 10px;
  }
  .detail-col {
    min-width: 0;
    background: rgba(11, 23, 30, 0.24);
    border: 1px solid rgba(255, 255, 255, 0.035);
    /* Absorbed from the old global `.detail-col` rule; this is the report's
       real column layout, not a popover concern. */
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .detail-section-band {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    min-height: 31px;
    padding: 5px 12px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.1);
    background: linear-gradient(90deg, rgba(151, 171, 184, 0.3), rgba(72, 92, 106, 0.12));
    color: #eef4f8;
    font-size: 14px;
    font-weight: 700;
  }
  .detail-section-band b {
    color: #f3f8fb;
    font: 600 14px/1 var(--font-mono);
  }
  .target-band {
    margin-top: 0;
  }
  .detail-icon-row {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    min-height: 34px;
    color: #e6eef4;
  }
  .detail-icon-row.band {
    background: rgba(55, 71, 80, 0.2);
    border-bottom: 1px solid rgba(255, 255, 255, 0.06);
  }
  .detail-icon-row svg {
    width: 21px;
    height: 21px;
    stroke: currentColor;
    stroke-width: 1.4;
    stroke-linecap: round;
    stroke-linejoin: round;
    opacity: 0.85;
  }
  .detail-icon-row b {
    color: #f1f6f9;
    font: 600 14px/1 var(--font-mono);
  }
  .right-icon.band {
    background: rgba(86, 53, 38, 0.32);
  }
  .detail-empty {
    padding: 80px 20px;
    color: var(--text-3);
    font-size: 13px;
    text-align: center;
  }
  @media (max-width: 1180px) {
    .detail-grid {
      grid-template-columns: 1fr;
    }
    .enemy-card {
      flex-basis: 200px;
    }
  }
</style>
