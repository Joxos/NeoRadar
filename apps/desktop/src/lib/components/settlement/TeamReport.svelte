<script lang="ts">
  import type {
    BattleResultPlayerDto,
    BattleResultsDto,
    PlayerDto,
    PlayerStatsDto,
    StatDto
  } from '../../types';
  import { gt, intText } from '../../settlement/labels';
  import { clanColorStyle, tierLabel, watchLabel } from '../../format';
  import {
    achievementIconSrc,
    achievementName,
    teamIconSrc
  } from '../../state/gameAssets.svelte';
  import ShipSilhouette from './ShipSilhouette.svelte';

  let {
    results,
    rosterPlayers = [],
    onmenu
  }: {
    results: BattleResultsDto;
    /** Live roster participants; they carry stats, server and watch status. */
    rosterPlayers?: PlayerDto[];
    onmenu: (player: PlayerDto, event: MouseEvent) => void;
  } = $props();

  // Column widths and header tooltips mirror the client's team-score table
  // (`TeamListSortButton`/`SimpleUIListTeamResultRowRenderer` in
  // `gui/unbound/markup.xml`): kills/planes/exp/achievements, exp desc default.
  const COLUMNS = [
    {
      kind: 'frag',
      key: 'kills',
      title: '按照战舰击毁数来排序'
    },
    {
      kind: 'avia',
      key: 'planes',
      title: '按照飞机击毁数来排序'
    },
    {
      kind: 'exp',
      key: 'exp',
      title: '按照经验来排序'
    },
    {
      kind: 'achievement',
      key: 'achievements',
      title: '按照在战斗中所获得的成就数来排序'
    }
  ] as const;

  type SortKey = (typeof COLUMNS)[number]['key'];

  /** Per-board sort, like the client's two `UIListController`s. */
  const sorts = $state<Record<'ally' | 'enemy', { key: SortKey; asc: boolean }>>({
    ally: { key: 'exp', asc: false },
    enemy: { key: 'exp', asc: false }
  });

  function toggleSort(side: 'ally' | 'enemy', key: SortKey): void {
    const current = sorts[side];
    if (current.key === key) {
      current.asc = !current.asc;
    } else {
      sorts[side] = { key, asc: false };
    }
  }

  function sortValue(player: BattleResultPlayerDto, key: SortKey): number {
    switch (key) {
      case 'kills':
        return player.kills;
      case 'planes':
        return player.planesKilled;
      case 'achievements':
        return player.achievements.reduce((total, entry) => total + entry.count, 0);
      default:
        return player.exp;
    }
  }

  const sides = $derived([
    { ally: true, players: results.players.filter((player) => player.ally) },
    { ally: false, players: results.players.filter((player) => !player.ally) }
  ]);

  /** Label each multi-player pre-battle group within its own team. */
  const divisionTags = $derived.by(() => {
    const tags = new Map<number, string>();
    for (const side of sides) {
      const counts = new Map<number, number>();
      for (const player of side.players) {
        if (player.divisionId) {
          counts.set(player.divisionId, (counts.get(player.divisionId) ?? 0) + 1);
        }
      }
      let index = 0;
      // Assign by roster order, not the current sort, so a group keeps its
      // letter when the user re-sorts the table.
      for (const player of side.players) {
        if (
          player.divisionId &&
          (counts.get(player.divisionId) ?? 0) > 1 &&
          !tags.has(player.divisionId)
        ) {
          tags.set(player.divisionId, String.fromCharCode(65 + index));
          index += 1;
        }
      }
    }
    return tags;
  });

  function sorted(side: {
    ally: boolean;
    players: BattleResultPlayerDto[];
  }): BattleResultPlayerDto[] {
    const { key, asc } = sorts[side.ally ? 'ally' : 'enemy'];
    return [...side.players].sort(
      (left: BattleResultPlayerDto, right: BattleResultPlayerDto) =>
        (sortValue(left, key) - sortValue(right, key) || right.damage - left.damage) *
        (asc ? 1 : -1)
    );
  }

  const UNAVAILABLE: StatDto = { state: 'unavailable', value: null };
  const NO_STATS: PlayerStatsDto = {
    account: { battles: UNAVAILABLE, winrate: UNAVAILABLE, avgExp: UNAVAILABLE, avgDmg: UNAVAILABLE },
    ship: { battles: UNAVAILABLE, winrate: UNAVAILABLE, avgDmg: UNAVAILABLE },
    soloWinrate: UNAVAILABLE,
    div2Winrate: UNAVAILABLE,
    div3Winrate: UNAVAILABLE
  };

  /** Right-click targets the roster participant so tagging works like the roster. */
  function menuPlayer(player: BattleResultPlayerDto): PlayerDto {
    return (
      rosterPlayers.find((candidate) => candidate.accountId === player.accountId) ?? {
        accountId: player.accountId,
        name: player.name,
        clanTag: player.clanTag,
        clanColor: player.clanColor,
        masterySign: player.masterySign,
        markOfExcellence: player.markOfExcellence,
        relation: player.selfPlayer ? 'self' : player.ally ? 'ally' : 'enemy',
        server: rosterPlayers[0]?.server ?? '',
        ship: player.ship,
        stats: NO_STATS,
        watchStatus: 'none',
        hidden: false
      }
    );
  }
</script>

<div class="team-report">
  {#each sides as side (side.ally)}
    <section class="team-board" class:mirrored={!side.ally} aria-label={side.ally ? gt('IDS_ALLY_TEAM') : gt('IDS_BATTLE_STATS_ENEMIES')}>
      <div class="team-grid" role="list">
        <header class="team-head">
          <div class="division-head" aria-hidden="true"></div>
          <div class="head-title">{side.ally ? gt('IDS_ALLY_TEAM') : gt('IDS_BATTLE_STATS_ENEMIES')}</div>
          {#each COLUMNS as column (column.kind)}
            {@const sort = sorts[side.ally ? 'ally' : 'enemy']}
            <button
              class="head-icon"
              class:active={sort.key === column.key}
              title={column.title}
              aria-label={column.title}
              onclick={() => toggleSort(side.ally ? 'ally' : 'enemy', column.key)}
            >
              {#if teamIconSrc(column.kind)}
                <img src={teamIconSrc(column.kind)} alt="" />
              {/if}
              {#if sort.key === column.key}
                <i class="sort-caret">{sort.asc ? '▲' : '▼'}</i>
              {/if}
            </button>
          {/each}
        </header>

        {#each sorted(side) as player, index (player.accountId)}
          {@const target = menuPlayer(player)}
          <div
            class="team-row"
            role="listitem"
            class:mirrored={!side.ally}
            class:is-self={player.selfPlayer}
            class:dead={!player.isAlive}
            style:--i={index}
            oncontextmenu={(event: MouseEvent) => {
              event.preventDefault();
              onmenu(target, event);
            }}
          >
          <span class="division-cell">
            {#if player.divisionId && divisionTags.get(player.divisionId)}
              <span class="division-code" title="预编队/组队">{divisionTags.get(player.divisionId)}</span>
            {/if}
          </span>
          <div class="player-cell">
            {#if player.clanTag}<span class="clan" style:color={clanColorStyle(player.clanColor)}>[{player.clanTag}]</span>{/if}
            <span class="player-name" class:hollow-name={!player.isAlive}>{player.name}</span>
            {#if target.watchStatus !== 'none'}
              <span class="watch-dot {target.watchStatus}" title={watchLabel(target.watchStatus)}></span>
            {/if}
          </div>
          <div class="ship-img">
            <ShipSilhouette ship={player.ship} mirrored={!side.ally} dead={!player.isAlive} />
          </div>
          <span class="ship-tier">{tierLabel(player.ship.tier)}</span>
          <span class="ship-name" class:hollow-name={!player.isAlive}>{player.ship.name}</span>
          <span class="num-cell">{player.kills > 0 ? intText(player.kills) : ''}</span>
          <span class="num-cell">{player.planesKilled > 0 ? intText(player.planesKilled) : ''}</span>
          <span class="num-cell exp-cell">{intText(player.exp)}</span>
          <span class="ach-cell">
            {#if player.achievements.length > 0 && achievementIconSrc()}
              <span class="ach-badge">
                <img src={achievementIconSrc()} alt={gt('IDS_ACHIEVEMENT_TYPE_COMMON')} />
                <span class="ach-tip">
                  <b>{gt(player.selfPlayer ? 'IDS_MY_ACHIEVEMENTS' : 'IDS_PLAYERS_ACHIEVEMENTS')}</b>
                  {#each player.achievements as achievement (achievement.id)}
                    <span class="ach-line">
                      {#if achievementIconSrc(achievement.id)}
                        <img class="ach-line-icon" src={achievementIconSrc(achievement.id)} alt="" />
                      {/if}
                      <i>{`${gt('IDS_ACHIEVEMENT_TYPE_COMMON')} #${achievement.id}`}</i>
                      {#if achievement.count > 1}<em>×{intText(achievement.count)}</em>{/if}
                    </span>
                  {/each}
                </span>
              </span>
            {/if}
          </span>
        </div>
        {/each}
      </div>
    </section>
  {/each}
</div>

<style>
  .team-report {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: clamp(14px, 1.6vw, 28px);
    width: min(100%, 1320px);
    min-height: 100%;
    align-content: center;
    margin: 0 auto;
    padding: clamp(18px, 3vh, 34px) clamp(16px, 2.4vw, 40px) 30px;
  }
  .team-board {
    min-width: 0;
  }
  /* One grid per board: the header and every row adopt the same tracks via
     subgrid, so the header can never drift from the data columns. */
  .team-grid {
    display: grid;
    grid-template-columns: 22px minmax(140px, 1.3fr) 122px 30px minmax(110px, 1fr) 34px 34px 66px 35px;
  }
  .mirrored .team-grid {
    grid-template-columns: 35px 66px 34px 34px minmax(110px, 1fr) 30px 122px minmax(140px, 1.3fr) 22px;
  }
  .team-head,
  .team-row {
    grid-column: 1 / -1;
    display: grid;
    grid-template-columns: subgrid;
    align-items: center;
  }
  /* The enemy board shows the same cells mirrored. */
  .team-row.mirrored > :nth-child(1) { order: 9; }
  .team-row.mirrored > :nth-child(2) { order: 8; }
  .team-row.mirrored > :nth-child(3) { order: 7; }
  .team-row.mirrored > :nth-child(4) { order: 6; }
  .team-row.mirrored > :nth-child(5) { order: 5; }
  .team-row.mirrored > :nth-child(6) { order: 4; }
  .team-row.mirrored > :nth-child(7) { order: 3; }
  .team-row.mirrored > :nth-child(8) { order: 2; }
  .team-row.mirrored > :nth-child(9) { order: 1; }
  .mirrored .team-head > :nth-child(1) { order: 6; }
  .mirrored .team-head > :nth-child(2) { order: 5; }
  .mirrored .team-head > :nth-child(3) { order: 4; }
  .mirrored .team-head > :nth-child(4) { order: 3; }
  .mirrored .team-head > :nth-child(5) { order: 2; }
  .mirrored .team-head > :nth-child(6) { order: 1; }
  .team-head {
    height: 38px;
    margin-bottom: 3px;
    border-radius: 3px;
    color: #eef3f6;
    background: linear-gradient(90deg, #397768, #2c5f54);
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.16);
  }
  .team-head.mirrored {
    background: linear-gradient(90deg, #7d3e35, #64322b);
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.14);
  }
  .head-title {
    grid-column: span 4;
    padding: 0 12px;
    font-size: 14px;
    font-weight: 700;
    letter-spacing: 0.06em;
  }
  .mirrored .team-head .head-title {
    text-align: right;
  }
  .head-icon {
    position: relative;
    display: grid;
    place-items: center;
    height: 100%;
    border: 0;
    background: transparent;
    cursor: pointer;
  }
  .head-icon:hover {
    background: rgba(255, 255, 255, 0.1);
  }
  .head-icon.active {
    background: rgba(255, 255, 255, 0.16);
  }
  .head-icon img {
    width: 19px;
    height: 19px;
    pointer-events: none;
  }
  .sort-caret {
    position: absolute;
    right: 2px;
    bottom: 1px;
    color: rgba(255, 255, 255, 0.85);
    font-size: 7px;
    font-style: normal;
    line-height: 1;
    pointer-events: none;
  }
  .team-row {
    position: relative;
    min-height: clamp(34px, 4.35vh, 43px);
    border-bottom: 1px solid rgba(255, 255, 255, 0.05);
    background: linear-gradient(90deg, rgba(14, 25, 33, 0.66), rgba(14, 25, 33, 0.28));
    color: #dfe9ef;
    font-size: 12.5px;
    animation: team-row-in 180ms ease both;
    animation-delay: calc(var(--i, 0) * 10ms);
  }
  .team-row:nth-child(odd) {
    background: linear-gradient(90deg, rgba(21, 35, 45, 0.7), rgba(15, 28, 37, 0.32));
  }
  .team-row.mirrored {
    background: linear-gradient(90deg, rgba(32, 22, 23, 0.45), rgba(17, 25, 32, 0.62));
  }
  .team-row.mirrored:nth-child(odd) {
    background: linear-gradient(90deg, rgba(37, 25, 26, 0.52), rgba(20, 30, 38, 0.66));
  }
  .team-row.is-self {
    background: linear-gradient(90deg, rgba(96, 74, 32, 0.44), rgba(27, 34, 40, 0.35));
  }
  .player-cell {
    display: flex;
    align-items: baseline;
    gap: 5px;
    min-width: 0;
    padding: 0 12px;
  }
  .player-name {
    overflow: hidden;
    color: #f0f5f8;
    font-size: clamp(12px, 1.15vw, 14px);
    font-weight: 600;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .clan {
    flex: 0 0 auto;
    color: #d8b36b;
    font: 600 11px/1 var(--font-mono);
  }
  .division-cell {
    display: flex;
    align-items: center;
    justify-content: center;
    min-width: 0;
  }
  .division-code {
    display: grid;
    place-items: center;
    width: 16px;
    height: 16px;
    border: 1px solid rgba(125, 233, 243, 0.36);
    border-radius: 3px;
    background: rgba(125, 233, 243, 0.08);
    color: #9fe8ef;
    font: 700 9.5px/1 var(--font-mono);
  }
  .is-self .player-name {
    color: #f1cf86;
  }
  .mirrored .player-cell {
    justify-content: flex-end;
    text-align: right;
  }
  .watch-dot {
    flex: 0 0 auto;
    width: 7px;
    height: 7px;
    border-radius: 50%;
  }
  .watch-dot.positive { background: var(--good); }
  .watch-dot.negative { background: var(--bad); }
  .watch-dot.cheater { background: var(--cheater); }
  .ship-img {
    display: flex;
    align-items: center;
    justify-content: center;
    min-width: 0;
  }
  .ship-tier {
    color: #9fb0bc;
    font: 600 10.5px/1 var(--font-mono);
    text-align: center;
  }
  .ship-name {
    overflow: hidden;
    padding: 0 8px;
    color: #cfdde5;
    font-size: 12.5px;
    text-overflow: ellipsis;
    white-space: nowrap;
    text-align: center;
  }
  .num-cell {
    padding: 0 5px;
    color: #c6d4dd;
    font: 12.5px/1 var(--font-mono);
    font-variant-numeric: tabular-nums;
    text-align: center;
  }
  .exp-cell {
    color: #eef4f8;
    font-weight: 600;
  }
  .ach-cell {
    display: flex;
    align-items: center;
    justify-content: center;
    min-width: 0;
  }
  .ach-badge {
    position: relative;
    display: grid;
    place-items: center;
  }
  .ach-badge > img {
    width: 21px;
    height: 21px;
    filter: drop-shadow(0 1px 1px rgba(0, 0, 0, 0.4));
  }
  /* `EarnedAchievementsByPlayerTooltip`: one line per earned achievement. */
  .ach-tip {
    position: absolute;
    bottom: calc(100% + 8px);
    left: 50%;
    z-index: 30;
    display: none;
    width: max-content;
    max-width: 280px;
    padding: 8px 12px;
    border: 1px solid rgba(255, 255, 255, 0.16);
    border-radius: 4px;
    background: rgba(12, 18, 24, 0.96);
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.45);
    transform: translateX(-50%);
  }
  .ach-badge:hover .ach-tip {
    display: block;
  }
  .ach-tip b {
    display: block;
    padding-bottom: 5px;
    margin-bottom: 6px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.14);
    color: #f2f7fa;
    font-size: 11.5px;
  }
  .ach-line {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 2px 0;
    color: #e8c887;
    font-size: 11.5px;
    white-space: nowrap;
  }
  .ach-line-icon {
    width: 18px;
    height: 18px;
  }
  .ach-line i {
    font-style: normal;
  }
  .ach-line em {
    color: #cfd9e0;
    font: 600 10px/1 var(--font-mono);
    font-style: normal;
  }
  @keyframes team-row-in {
    from { opacity: 0; transform: translateY(3px); }
    to { opacity: 1; transform: none; }
  }
  @media (max-width: 1180px) {
    .team-grid {
      grid-template-columns: 20px minmax(110px, 1.2fr) 100px 26px minmax(90px, 1fr) 30px 30px 56px 32px;
    }
    .mirrored .team-grid {
      grid-template-columns: 32px 56px 30px 30px minmax(90px, 1fr) 26px 100px minmax(110px, 1.2fr) 20px;
    }
    .player-name,
    .ship-name {
      font-size: 11.5px;
    }
  }
</style>
