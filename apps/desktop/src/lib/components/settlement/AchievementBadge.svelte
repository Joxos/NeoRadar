<script lang="ts">
  import { intText } from '../../settlement/labels';
  import {
    achievementDescription,
    achievementIconSrc,
    achievementName,
    achievementRestriction,
    achievementType
  } from '../../state/gameAssets.svelte';
  import type { BattleAchievementDto } from '../../types';

  let { achievement }: { achievement: BattleAchievementDto } = $props();

  // Client template: `AchievementTooltip` in
  // `gui/unbound2/pc/tooltip/tooltip_achievements.unbound` (icon + name + type
  // + 获得 + 条件描述 + 限制). The 总分/最近获得/所使用的战舰 rows of that
  // template need account data the replay does not carry, so they are omitted.
  const src = $derived(achievementIconSrc(achievement.id));
  const name = $derived(achievementName(achievement.id) ?? `成就 #${achievement.id}`);
  const type = $derived(achievementType(achievement.id));
  const description = $derived(achievementDescription(achievement.id));
  const restriction = $derived(achievementRestriction(achievement.id));
</script>

{#if src}
  <span class="ach-badge">
    <img class="ach-icon" {src} alt={name} />
    {#if achievement.count > 1}<i class="ach-count">x{intText(achievement.count)}</i>{/if}
    <span class="ach-tip" role="tooltip">
      <span class="tip-head">
        <img class="tip-icon" {src} alt="" />
        <span class="tip-title">
          <b>{name}</b>
          {#if type}<i>{type}</i>{/if}
        </span>
      </span>
      <span class="tip-gained">✓ 获得</span>
      {#if description}
        <span class="tip-desc">{description}</span>
      {/if}
      {#if restriction}
        <span class="tip-note">{restriction}</span>
      {/if}
    </span>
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
  .ach-tip {
    position: absolute;
    bottom: calc(100% + 10px);
    left: 50%;
    z-index: 30;
    display: none;
    width: 320px;
    padding: 10px 12px;
    border: 1px solid rgba(255, 255, 255, 0.16);
    border-radius: 4px;
    background: rgba(12, 18, 24, 0.96);
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.45);
    transform: translateX(-50%);
    text-align: left;
  }
  .ach-badge:hover .ach-tip {
    display: block;
  }
  .tip-head {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .tip-icon {
    width: 48px;
    height: 48px;
  }
  .tip-title {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .tip-title b {
    color: #f2c36f;
    font-size: 13px;
  }
  .tip-title i {
    color: #b7c4cf;
    font-size: 11px;
    font-style: normal;
  }
  .tip-gained {
    display: block;
    margin-top: 7px;
    padding-top: 6px;
    border-top: 1px solid rgba(255, 255, 255, 0.14);
    color: #e8c887;
    font-size: 11.5px;
  }
  .tip-desc {
    display: block;
    margin-top: 7px;
    padding-top: 6px;
    border-top: 1px solid rgba(255, 255, 255, 0.14);
    color: #cfd9e0;
    font-size: 11.5px;
    line-height: 1.55;
  }
  .tip-note {
    display: block;
    margin-top: 6px;
    color: #93a2af;
    font-size: 11px;
    line-height: 1.5;
  }
</style>
