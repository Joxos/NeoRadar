<script lang="ts">
  import { Flag, ShieldCheck, TriangleAlert } from '@lucide/svelte';

  import {
    clanColorStyle,
    known,
    num,
    pct,
    statColor,
    tagOf,
    teamLabel,
    tierLabel,
    watchLabel
  } from '../format';
  import type { AggregateDto, PlayerDto, Side } from '../types';
  import { shipClassLabel } from '../settlement/labels';
  import ShipTypeIcon from './ShipTypeIcon.svelte';

  let {
    players,
    side,
    aggregate,
    onhover,
    onmenu,
    onleave
  }: {
    players: PlayerDto[] | null;
    side: Side;
    aggregate: AggregateDto | null;
    onhover: (player: PlayerDto, side: Side, rect: DOMRect) => void;
    onmenu: (player: PlayerDto, event: MouseEvent) => void;
    onleave: () => void;
  } = $props();

  const placeholder = $derived(!players || players.length === 0);
  const roster = $derived(players ?? []);
  const placeholderRows = Array.from({ length: 12 }, (_, index) => index);
</script>

<section class="team {side}">
  <header class="team-head">
    <div class="team-top">
      <div class="team-title">
        <span class="team-dot {side}"></span>
        {teamLabel(side)}
        <span class="micro">{side === 'ally' ? 'ALLIES' : 'ENEMIES'}</span>
        <span class="team-count">{placeholder ? '—' : roster.length}</span>
      </div>
      <div class="team-agg">
        <div class="agg"><span>账号 WR</span><b>{pct(aggregate?.avgAccountWinrate ?? null)}</b></div>
        <div class="agg"><span>单船 WR</span><b>{pct(aggregate?.avgShipWinrate ?? null)}</b></div>
        <div class="agg"><span>场均伤害</span><b>{num(aggregate?.avgShipDmg ?? null)}</b></div>
      </div>
    </div>
  </header>

  <div class="col-head">
    <span class="stripe-spacer"></span>
    <span class="identity-head player-head">玩家</span>
    <span class="identity-head ship-head">舰船</span>
    <span class="stat-head account">账号<small>场次 · 胜率</small></span>
    <span class="stat-head ship">单船<small>场次 · 胜率 · 场均</small></span>
    <span class="tag-head">成分</span>
  </div>

  <div class="rows" class:is-placeholder={placeholder} role="list" aria-busy={placeholder}>
    {#if placeholder}
      {#each placeholderRows as row, index (row)}
        <div class="row skeleton" style="--i:{index}" aria-hidden="true">
          <span class="stripe"></span>
          <span class="identity-cell player-cell">
            <span class="skeleton-line name"></span>
          </span>
          <span class="identity-cell ship-cell">
            <span class="skeleton-line ship"></span>
          </span>
          <span class="stat-col account">
            <span class="skeleton-line stat"></span>
            <span class="skeleton-line stat short"></span>
          </span>
          <span class="stat-col ship">
            <span class="skeleton-line stat"></span>
            <span class="skeleton-line stat short"></span>
            <span class="skeleton-line stat"></span>
          </span>
          <span class="tag-block skeleton-tag"></span>
        </div>
      {/each}
    {:else}
      {#each roster as player, index (player.accountId ?? player.name)}
        {@const tag = tagOf(player)}
        <div
          class="row"
          role="listitem"
          class:is-hidden={player.hidden}
          class:is-self={player.relation === 'self'}
          class:watch-positive={player.watchStatus === 'positive'}
          class:watch-negative={player.watchStatus === 'negative'}
          class:watch-cheater={player.watchStatus === 'cheater'}
          style="--i:{index}"
          onmouseenter={(event: MouseEvent) =>
            onhover(player, side, (event.currentTarget as HTMLElement).getBoundingClientRect())}
          onmouseleave={onleave}
          oncontextmenu={(event: MouseEvent) => {
            event.preventDefault();
            onmenu(player, event);
          }}
        >
          <span class="stripe"></span>
          <span class="identity-cell player-cell">
            {#if player.clanTag}<span class="clan identity-text" style:color={clanColorStyle(player.clanColor)}>[{player.clanTag}]</span>{/if}
            <span class="pname identity-text">{player.name}</span>
            {#if player.watchStatus !== 'none'}
              <span class="watch-inline {player.watchStatus}" title={watchLabel(player.watchStatus)}>
                {#if player.watchStatus === 'positive'}
                  <ShieldCheck size={11} strokeWidth={2} />
                {:else if player.watchStatus === 'negative'}
                  <Flag size={11} strokeWidth={2} />
                {:else}
                  <TriangleAlert size={11} strokeWidth={2} />
                {/if}
              </span>
            {/if}
          </span>
          <span class="identity-cell ship-cell">
            <span class="ship-kind" title={shipClassLabel(player.ship.class)}>
              <ShipTypeIcon ship={player.ship} />
            </span>
            <span class="tier identity-text">{tierLabel(player.ship.tier)}</span>
            <span class="ship identity-text">{player.ship.name}</span>
          </span>
          <span class="stat-col account">
            <span class="stat-value battles">{num(known(player.stats.account.battles))}</span>
            <span class="stat-value wr" style="color:{statColor(known(player.stats.account.winrate))}">
              {pct(known(player.stats.account.winrate))}
            </span>
          </span>
          <span class="stat-col ship">
            <span class="stat-value battles">{num(known(player.stats.ship.battles))}</span>
            <span class="stat-value wr" style="color:{statColor(known(player.stats.ship.winrate))}">
              {pct(known(player.stats.ship.winrate))}
            </span>
            <span class="stat-value dmg">{num(known(player.stats.ship.avgDmg))}</span>
          </span>
          <span
            class="tag-block"
            style="background:{tag.background};color:{tag.color}"
            title={tag.label}
          >
            {#if tag.icon}<span class="tag-icon">{tag.icon}</span>{/if}
          </span>
        </div>
      {/each}
    {/if}
  </div>
</section>

<style>
  .team {
    flex: 3 1 var(--roster-min);
    min-width: 0;
    max-width: var(--roster-max);
    display: flex;
    flex-direction: column;
    min-height: 0;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: 8px;
    overflow: hidden;
  }
  .team-head { padding: 10px 12px 8px; border-bottom: 1px solid var(--line); }
  .team-top { display: flex; align-items: flex-end; justify-content: space-between; gap: 10px; }
  .team-title { display: flex; align-items: center; gap: 8px; font-size: 14px; font-weight: 600; white-space: nowrap; }
  .team-dot { width: 8px; height: 8px; border-radius: 2px; flex: 0 0 auto; }
  .team-dot.ally { background: var(--ally); box-shadow: 0 0 12px color-mix(in srgb, var(--ally) 40%, transparent); }
  .team-dot.enemy { background: var(--enemy); box-shadow: 0 0 12px color-mix(in srgb, var(--enemy) 40%, transparent); }
  .team-count { font: 11px/1 var(--font-mono); color: var(--text-3); }
  .team-agg { display: flex; align-items: flex-end; gap: 14px; }
  .agg { display: flex; flex-direction: column; gap: 3px; }
  .agg span { font-size: 9.5px; letter-spacing: 0.08em; text-transform: uppercase; color: var(--text-3); }
  .agg b { font: 600 var(--f-agg)/1 var(--font-mono); font-variant-numeric: tabular-nums; color: var(--text); }

  .col-head {
    display: flex;
    align-items: stretch;
    gap: var(--row-gap);
    height: 38px;
    padding-right: var(--row-pad);
    border-bottom: 1px solid var(--line);
    background: color-mix(in srgb, var(--surface-2) 55%, transparent);
    color: var(--text-3);
    font-size: var(--f-label);
    letter-spacing: 0.04em;
    white-space: nowrap;
  }
  .identity-head { min-width: 0; display: flex; align-items: center; }
  .identity-head.player-head { flex: 1.15 1 120px; }
  .identity-head.ship-head { flex: 1 1 110px; }
  .stat-head {
    flex: 0 0 auto;
    display: flex;
    flex-direction: column;
    justify-content: center;
    align-items: flex-end;
    gap: 1px;
    text-align: right;
    color: var(--text-2);
  }
  .stat-head.account { width: var(--w-account); }
  .stat-head.ship { width: var(--w-ship); }
  .stat-head small { font-size: 8.5px; color: var(--text-3); letter-spacing: 0; font-weight: 400; }
  .tag-head { flex: 0 0 var(--tag-size); width: var(--tag-size); display: flex; align-items: center; justify-content: center; color: var(--text-3); }
  .stripe-spacer { width: 3px; height: 10px; flex: 0 0 auto; }

  .rows { display: flex; flex-direction: column; flex: 1 1 auto; min-height: 0; }
  .row {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--row-gap);
    flex: 1 1 0;
    min-height: 54px;
    padding-right: var(--row-pad);
    border-bottom: 1px solid var(--line);
    transition: background 120ms ease;
  }
  .row:last-child { border-bottom: 0; }
  .row:hover { background: var(--surface-2); }
  .row .stripe { width: 3px; flex: 0 0 3px; align-self: stretch; background: transparent; }
  .row.watch-positive .stripe { background: var(--good); }
  .row.watch-negative .stripe { background: var(--bad); }
  .row.watch-cheater .stripe { background: var(--cheater); }
  .row.is-self { background: color-mix(in srgb, var(--accent) 5%, transparent); }
  .row.is-self:hover { background: color-mix(in srgb, var(--accent) 8%, var(--surface-2)); }

  .identity-cell {
    display: flex;
    align-items: center;
    gap: 5px;
    min-width: 0;
    font-size: var(--f-identity);
    line-height: 1.2;
  }
  .identity-cell.player-cell { flex: 1.15 1 120px; }
  .identity-cell.ship-cell { flex: 1 1 110px; gap: 9px; }
  .identity-text {
    font-size: inherit;
    line-height: inherit;
  }
  .clan {
    flex: 0 0 auto;
    color: var(--text-2);
    font-family: var(--font-mono);
    font-weight: 600;
  }
  .pname {
    flex: 1 1 auto;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--text);
    font-weight: 600;
  }
  .ship-kind { flex: 0 0 auto; display: grid; place-items: center; }
  .tier {
    min-width: 1.2em;
    text-align: center;
    font-family: var(--font-mono);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    color: var(--text-2);
  }
  .ship {
    flex: 1 1 auto;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--text-2);
  }
  .watch-inline { flex: 0 0 auto; width: 12px; height: 12px; display: grid; place-items: center; }
  .watch-inline :global(svg) { width: 11px; height: 11px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .watch-inline.positive { color: var(--good); }
  .watch-inline.negative { color: var(--bad); }
  .watch-inline.cheater { color: var(--cheater); }

  .stat-col {
    flex: 0 0 var(--w-account);
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 1px;
    font-family: var(--font-mono);
    font-variant-numeric: tabular-nums;
    line-height: 1.16;
  }
  .stat-col.account { flex-basis: var(--w-account); }
  .stat-col.ship { flex-basis: var(--w-ship); }
  .stat-value { font-size: calc(var(--f-stat) - 1px); white-space: nowrap; }
  .stat-value.battles { color: var(--text-2); }
  .stat-value.wr { font-weight: 600; }
  .stat-value.dmg { color: var(--text); }
  .tag-block {
    flex: 0 0 var(--tag-size);
    width: var(--tag-size);
    height: var(--tag-size);
    align-self: center;
    border-radius: 0;
    display: grid;
    place-items: center;
  }
  .tag-icon { font-size: 26px; line-height: 1; filter: drop-shadow(0 1px 0 rgba(0, 0, 0, 0.25)); }
  .is-hidden .identity-cell, .is-hidden .stat-col { opacity: 0.55; }

  /* Single roster layout; the enemy board only reverses the row direction. */
  .team.enemy .row,
  .team.enemy .col-head {
    flex-direction: row-reverse;
    padding-left: var(--row-pad);
    padding-right: 0;
  }
  /* The roster columns are mirrored. Header/stat alignment follows the
     mirrored reading direction, while the player cell keeps clan -> name.
     The ship cell deliberately puts [tier + name] before the class icon. */
  .team.enemy .identity-head { justify-content: flex-end; text-align: right; }
  .team.enemy .identity-cell { justify-content: flex-end; text-align: right; }
  .team.enemy .pname { flex: 0 1 auto; text-align: right; }
  .team.enemy .ship-cell .ship { flex: 0 1 auto; text-align: right; order: 2; }
  .team.enemy .ship-cell .tier { order: 1; }
  .team.enemy .ship-cell .ship-kind { order: 3; }
  .team.enemy .stat-head,
  .team.enemy .stat-col { align-items: flex-start; text-align: left; }
  .team.enemy .team-top { flex-direction: row-reverse; }
  .team.enemy .team-agg { flex-direction: row-reverse; }
  .team.enemy .team-title { flex-direction: row-reverse; }

  /* The ship icon is rendered by ShipTypeIcon, so it is reached via :global. */
  .team.ally :global(.ship-type-icon) { transform: rotate(90deg); }
  .team.enemy :global(.ship-type-icon) { transform: rotate(-90deg); }

  /* ---------- loading placeholders ---------- */
  .row.skeleton { pointer-events: none; }
  .skeleton-line {
    display: block;
    height: 8px;
    border-radius: 4px;
    background: var(--surface-3);
  }
  .skeleton-line.name { width: min(140px, 82%); height: 12px; }
  .skeleton-line.ship { width: min(110px, 76%); }
  .skeleton-line.stat { width: 46px; }
  .skeleton-line.stat.short { width: 32px; }
  .row.skeleton .stat-col { gap: 6px; }
  .skeleton-tag { background: var(--surface-3); border: 1px dashed var(--line-strong); }

  @keyframes row-in {
    from { opacity: 0; transform: translateY(4px); }
    to { opacity: 1; transform: none; }
  }
  .row { animation: row-in 220ms ease both; animation-delay: calc(var(--i, 0) * 12ms); }

  @media (max-width: 1280px) {
    .team-agg { gap: 12px; }
  }
  @media (max-width: 1080px) {
    .team-agg .agg:nth-child(3) { display: none; }
  }
</style>
