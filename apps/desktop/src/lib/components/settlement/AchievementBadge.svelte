<script lang="ts">
  import { gt, intText } from '../../settlement/labels';
  import { achievementIconSrc, achievementName } from '../../state/gameAssets.svelte';
  import type { BattleAchievementDto } from '../../types';

  let { achievement }: { achievement: BattleAchievementDto } = $props();

  const src = $derived(achievementIconSrc(achievement.id));
  const name = $derived(
    achievementName(achievement.id) ?? `${gt('IDS_ACHIEVEMENT_TYPE_COMMON')} #${achievement.id}`
  );
</script>

{#if src}
  <span class="ach-badge" title={name}>
    <img class="ach-icon" {src} alt={name} />
    {#if achievement.count > 1}<i class="ach-count">x{intText(achievement.count)}</i>{/if}
  </span>
{/if}

<style>
  .ach-badge {
    position: relative;
    display: grid;
    place-items: center;
    width: 56px;
    height: 56px;
  }
  .ach-icon {
    width: 56px;
    height: 56px;
    filter: drop-shadow(0 2px 4px rgba(0, 0, 0, 0.4));
  }
  .ach-count {
    position: absolute;
    right: -2px;
    bottom: -2px;
    color: #f1d59b;
    font: 600 10px/1 var(--font-mono);
    font-style: normal;
    text-shadow: 0 1px 2px #000;
  }
</style>
