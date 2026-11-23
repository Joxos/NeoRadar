<script lang="ts">
  import type { BattleResultsDto } from '../../types';
  import {
    battleLabel,
    finishReasonText,
    gt,
    intText,
    mapDisplayLabel,
    performanceRibbons,
    startTimeLabel
  } from '../../settlement/labels';
  import { clanColorStyle, tierLabel } from '../../format';
  import { gameText, ribbonIconSrc } from '../../state/gameAssets.svelte';
  import AchievementBadge from './AchievementBadge.svelte';
  import CurrencyIcon from './CurrencyIcon.svelte';
  import RibbonTile from './RibbonTile.svelte';
  import ShipBadge from './ShipBadge.svelte';
  import ShipSilhouette from './ShipSilhouette.svelte';

  let { results }: { results: BattleResultsDto } = $props();

  const selfPlayer = $derived(results.players.find((player) => player.selfPlayer) ?? null);
  const selfReport = $derived(results.selfReport);
  const economy = $derived(results.economy);
  // Only top-level ribbons (those the client shows in `gui/ribbons`) belong in
  // the row; sub-ribbon hit variants never appear there.
  const ribbons = $derived(
    performanceRibbons(selfReport?.ribbons ?? []).filter((ribbon) => ribbonIconSrc(ribbon.key))
  );
  const killer = $derived(selfReport?.killer ?? null);
  const killerPlayer = $derived(
    killer ? (results.players.find((player) => player.accountId === killer.accountId) ?? null) : null
  );
  // The client prints its `IDS_BATTLE_STATS_DAMAGED_BY_<weapon>` sentence as-is;
  // the sentence carries the verb, so it is never assembled here. Ids the
  // client has no sentence for use its generic `_0` entry.
  const killedBy = $derived(
    killer
      ? (gameText(`IDS_BATTLE_STATS_DAMAGED_BY_${killer.weapon}`) ??
        gameText('IDS_BATTLE_STATS_DAMAGED_BY_0'))
      : undefined
  );
  const outcome = $derived(
    results.won === true
      ? gt('IDS_ADECK_RESULT_POSITIVE')
      : results.won === false
        ? gt('IDS_ADECK_RESULT_NEGATIVE')
        : gt('IDS_BATTLE_FINISHED')
  );
  const reason = $derived(finishReasonText(results.finishReason, results.won));
  const earnings = $derived(economy?.personal ?? null);
</script>

<div class="personal-report">
  <div class="personal-main">
    <div class="personal-meta">
      <div class="meta-main">{mapDisplayLabel(results.mapName)} - {battleLabel(results.battleType)}</div>
      <div class="meta-sub">{gt('IDS_BATTLE_START_TIME').replace('%(battleDate)s', startTimeLabel(results.startTime))}</div>
    </div>

    <div class="outcome" class:won={results.won === true} class:lost={results.won === false}>
      {outcome}
    </div>
    <div class="reason">{reason}</div>

    {#if selfPlayer}
      <div class="kill-line">
        <span class="self-label">
          {#if selfPlayer.clanTag}<span class="clan" style:color={clanColorStyle(selfPlayer.clanColor)}>[{selfPlayer.clanTag}]</span>{/if}{selfPlayer.name}
        </span>
        <span class="ship-label">
          <ShipSilhouette ship={selfPlayer.ship} size="sm" dead={!selfPlayer.isAlive} />
          <span class="tier">{tierLabel(selfPlayer.ship.tier)}</span>
          <span>{selfPlayer.ship.name}</span>
        </span>
        {#if killer}
          {#if killedBy}
            <span class="killed-by">{killedBy}</span>
          {/if}
          {#if killerPlayer}
            <span class="killer-label">
              {#if killerPlayer.clanTag}<span class="clan" style:color={clanColorStyle(killerPlayer.clanColor)}>[{killerPlayer.clanTag}]</span>{/if}{killerPlayer.name}
            </span>
            <span class="ship-label killer-ship">
              <ShipSilhouette ship={killerPlayer.ship} size="sm" dead={!killerPlayer.isAlive} />
              <span class="tier">{tierLabel(killerPlayer.ship.tier)}</span>
              <span>{killerPlayer.ship.name}</span>
            </span>
          {/if}
        {/if}
      </div>
    {:else}
      <div class="kill-line empty">未识别到本人的结算数据。</div>
    {/if}

    <section class="earnings" aria-label={gt('IDS_BATTLE_STATS_TAKEN_TILL_BATTLE')}>
      <h2>{gt('IDS_BATTLE_STATS_TAKEN_TILL_BATTLE')}</h2>
      {#if earnings}
        <div class="earnings-values">
          <div class="earning">
            <b>{intText(earnings.credits)}</b>
            <CurrencyIcon kind="credits" size={26} />
            <span class="earning-label">{gt('IDS_CURRENCY_CREDITS')}</span>
          </div>
          <div class="earning">
            <b>{intText(earnings.shipExp)}</b>
            <CurrencyIcon kind="shipXp" size={24} />
            <span class="earning-label">{gt('IDS_BATTLE_STATS_EXPERIENCE')}</span>
          </div>
          <div class="earning">
            <b class="green">{intText(earnings.freeExp)}</b>
            <CurrencyIcon kind="freeXp" size={24} />
            <span class="earning-label">{gt('IDS_CURRENCY_FREE_XP')}</span>
          </div>
          {#if selfPlayer?.markOfExcellence?.personal}
            <ShipBadge kind="moe" mark={selfPlayer.markOfExcellence.personal} />
          {/if}
          {#if selfPlayer?.markOfExcellence?.division}
            <ShipBadge kind="division" mark={selfPlayer.markOfExcellence.division} />
          {/if}
          {#if selfPlayer?.masterySign && selfPlayer.masterySign !== 'No_Sign'}
            <ShipBadge kind="mastery" sign={selfPlayer.masterySign} />
          {/if}
          {#each selfPlayer?.achievements ?? [] as achievement (achievement.id)}
            <AchievementBadge {achievement} />
          {/each}
        </div>
      {:else}
        <div class="empty-note">这条回放没有可用的经济收益明细。</div>
      {/if}
    </section>

    <section class="performance" aria-label={gt('IDS_BATTLE_EFFICIENCY')}>
      <h2>{gt('IDS_BATTLE_EFFICIENCY')}</h2>
      {#if selfReport}
        <div class="performance-row">
          <div class="damage-tile">
            <b>{intText(selfReport.damage)}</b>
            <span>{gt('IDS_TOTAL_DAMAGE')}</span>
          </div>
          {#each ribbons as ribbon (ribbon.key)}
            <div class="ribbon-cell">
              <RibbonTile {ribbon} />
            </div>
          {/each}
        </div>
      {:else}
        <div class="empty-note">这条回放没有可用的详细战绩字段。</div>
      {/if}
    </section>
  </div>
</div>

<style>
  .personal-report {
    position: relative;
    display: flex;
    flex-direction: column;
    justify-content: center;
    min-height: 100%;
    padding: clamp(32px, 7vh, 88px) clamp(28px, 6vw, 140px) 48px clamp(28px, 16vw, 360px);
    color: var(--text);
  }
  .personal-meta {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 4px;
    margin-bottom: clamp(10px, 1.6vh, 20px);
    color: var(--text-2);
    font-size: 12px;
    text-align: right;
  }
  .meta-main {
    color: var(--text);
    font-size: 14px;
    font-weight: 600;
  }
  .meta-sub {
    color: var(--text-3);
    font-size: 11.5px;
  }
  .personal-main {
    width: min(100%, 1120px);
  }
  .outcome {
    color: #b9c9d4;
    font-size: clamp(58px, 7.6vh, 100px);
    font-weight: 700;
    line-height: 0.98;
    letter-spacing: 0.06em;
    text-shadow: 0 3px 16px rgba(0, 0, 0, 0.32);
  }
  .outcome.won {
    color: #f2c36f;
  }
  .outcome.lost {
    color: #b9c9d4;
  }
  .reason {
    margin-top: 14px;
    color: #d5e1e9;
    font-size: clamp(16px, 1.6vh, 20px);
    font-weight: 600;
  }
  .kill-line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    margin-top: 12px;
    color: var(--text-2);
    font-size: 14px;
  }
  .kill-line.empty {
    color: var(--text-3);
  }
  .self-label,
  .killer-label {
    color: #f0c76e;
    font-weight: 600;
  }
  .killer-label {
    color: #f39b6c;
  }
  .ship-label {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    color: #dbe6ed;
    font-size: 13px;
  }
  .tier {
    color: var(--text-2);
    font: 600 11px/1 var(--font-mono);
    /* Absorbed from the old global `.tier`: keeps the tier column aligned. */
    min-width: 1.2em;
    text-align: center;
  }
  .killed-by {
    color: #b9c9d4;
    font-size: 13px;
  }
  .earnings {
    margin-top: clamp(28px, 4.4vh, 48px);
  }
  .earnings h2,
  .performance h2 {
    margin: 0;
    color: #aebec9;
    font-size: 14px;
    font-weight: 600;
    letter-spacing: 0.04em;
  }
  .earnings-values {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: clamp(18px, 3vw, 42px);
    margin-top: 10px;
  }
  .earning {
    position: relative;
    display: flex;
    align-items: center;
    gap: 5px;
    padding-bottom: 13px;
  }
  .earning b {
    color: #f4f8fb;
    font: 600 clamp(30px, 4.2vh, 50px)/0.95 var(--font-mono);
    font-variant-numeric: tabular-nums;
    letter-spacing: -0.015em;
    text-shadow: 0 2px 12px rgba(0, 0, 0, 0.25);
  }
  .earning b.green {
    color: #b5df79;
  }
  .earning-label {
    position: absolute;
    left: 2px;
    bottom: 0;
    color: var(--text-3);
    font-size: 10px;
    letter-spacing: 0.06em;
  }
  .performance {
    margin-top: clamp(26px, 4vh, 42px);
  }
  .performance-row {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-start;
    gap: clamp(8px, 0.9vw, 14px);
    margin-top: 10px;
  }
  .damage-tile {
    display: flex;
    flex: 0 0 auto;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
    padding-top: 4px;
  }
  .damage-tile b {
    color: #f4f8fb;
    font: 600 clamp(30px, 4.2vh, 50px)/1 var(--font-mono);
    font-variant-numeric: tabular-nums;
    letter-spacing: -0.02em;
    white-space: nowrap;
  }
  .damage-tile span {
    color: var(--text-2);
    font-size: 11.5px;
    letter-spacing: 0.06em;
  }
  .ribbon-cell {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
  }
  .empty-note {
    margin-top: 10px;
    color: var(--text-3);
    font-size: 12px;
  }
  .clan {
    color: var(--text-2);
    font: 600 11px/1 var(--font-mono);
  }
  @media (max-width: 900px) {
    .personal-meta {
      align-items: flex-start;
      margin-bottom: 24px;
      text-align: left;
    }
    .personal-report {
      padding: 28px 22px 40px;
    }
  }
</style>
