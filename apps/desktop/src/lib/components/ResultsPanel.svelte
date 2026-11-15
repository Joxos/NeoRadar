<script lang="ts">
  import { num } from '../format';
  import type { BattleResultPlayerDto, BattleResultsDto } from '../types';
  import ShipTypeIcon from './ShipTypeIcon.svelte';

  let {
    results,
    onclose
  }: {
    results: BattleResultsDto;
    onclose: () => void;
  } = $props();

  const allies = $derived(
    results.players.filter((player) => player.ally).sort((a, b) => b.damage - a.damage)
  );
  const enemies = $derived(
    results.players.filter((player) => !player.ally).sort((a, b) => b.damage - a.damage)
  );
  const selfPlayer = $derived(results.players.find((player) => player.selfPlayer) ?? null);
  const outcome = $derived(
    results.won === true ? '胜利' : results.won === false ? '失败' : '对局结束'
  );

  function duration(seconds: number | null): string {
    if (seconds == null) return '—';
    const minutes = Math.floor(seconds / 60);
    const rest = seconds % 60;
    return `${minutes}:${rest.toString().padStart(2, '0')}`;
  }

  function kills(player: BattleResultPlayerDto): string {
    return String(Math.round(player.kills));
  }
</script>

<button class="modal-backdrop" aria-label="关闭结算" onclick={onclose}></button>
<dialog open class="results-panel" aria-labelledby="results-title">
  <header class="settings-head">
    <div>
      <span class="micro">BATTLE RESULTS</span>
      <h2 id="results-title">战斗结算</h2>
    </div>
    <button class="icon-btn" aria-label="关闭结算" onclick={onclose}>
      <svg viewBox="0 0 16 16"><path d="m4 4 8 8M12 4l-8 8" /></svg>
    </button>
  </header>

  <div class="results-summary">
    <div class="result-outcome" class:won={results.won === true} class:lost={results.won === false}>
      <span class="outcome-label">{outcome}</span>
      <span class="outcome-duration">{duration(results.durationSec)}</span>
    </div>
    <div class="result-self" class:hidden={!selfPlayer}>
      {#if selfPlayer}
        <span class="micro">YOU</span>
        <b>{selfPlayer.name}</b>
        <span>{num(selfPlayer.damage)} 伤害 · {kills(selfPlayer)} 击杀 · {num(selfPlayer.exp)} 经验</span>
      {:else}
        <span>未识别到自己的结算数据</span>
      {/if}
    </div>
  </div>

  <div class="results-teams">
    {#each [{ title: '我方', side: 'ally', players: allies }, { title: '敌方', side: 'enemy', players: enemies }] as team (team.side)}
      <section class="result-team {team.side}">
        <header class="result-team-head">
          <span class="team-dot {team.side}"></span>
          <span>{team.title}</span>
          <span class="micro">{team.side === 'ally' ? 'ALLIES' : 'ENEMIES'}</span>
          <span class="result-count">{team.players.length}</span>
        </header>
        <div class="result-col-head">
          <span>玩家 / 舰船</span>
          <span>伤害</span>
          <span>击杀</span>
          <span>经验</span>
        </div>
        {#each team.players as player (player.accountId)}
          <div class="result-row" class:is-self={player.selfPlayer} class:dead={!player.isAlive}>
            <span class="result-person">
              <ShipTypeIcon ship={player.ship} />
              <span class="result-who">
                <span class="result-name">
                  {#if player.clanTag}<span class="clan">[{player.clanTag}]</span>{/if}
                  {player.name}
                  {#if player.selfPlayer}<span class="self-chip">你</span>{/if}
                </span>
                <span class="result-ship">{player.ship.name}</span>
              </span>
            </span>
            <span class="num result-damage">{num(player.damage)}</span>
            <span class="num result-kills">{kills(player)}</span>
            <span class="num result-exp">{num(player.exp)}</span>
          </div>
        {/each}
      </section>
    {/each}
  </div>
</dialog>
