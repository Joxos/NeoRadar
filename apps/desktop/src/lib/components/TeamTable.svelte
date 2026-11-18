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
    <span class="ship-spacer"></span>
    <span class="who">玩家 / 舰船</span>
    <span class="stat-head account">账号<small>场次 · 胜率</small></span>
    <span class="stat-head ship">单船<small>场次 · 胜率 · 场均</small></span>
    <span class="tag-head">成分</span>
  </div>

  <div class="rows" class:is-placeholder={placeholder} role="list" aria-busy={placeholder}>
    {#if placeholder}
      {#each placeholderRows as row, index (row)}
        <div class="row skeleton" style="--i:{index}" aria-hidden="true">
          <span class="stripe"></span>
          <span class="ship-badge skeleton-badge"></span>
          <span class="who">
            <span class="skeleton-line name"></span>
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
          <span
            class="ship-badge"
            title="{tierLabel(player.ship.tier)} 级 · {player.ship.classLabel}"
          >
            <ShipTypeIcon ship={player.ship} />
          </span>
          <span class="who">
            <span class="line1">
              {#if player.clanTag}<span class="clan" style:color={clanColorStyle(player.clanColor)}>[{player.clanTag}]</span>{/if}
              <span class="pname">{player.name}</span>
              {#if player.relation === 'self'}<span class="self-chip">你</span>{/if}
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
            <span class="line2">
              <span class="tier">{tierLabel(player.ship.tier)}</span>
              <span class="ship">{player.ship.name}</span>
              <span class="dot">·</span>
              <span class="shiptype">{player.ship.classLabel}</span>
            </span>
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
