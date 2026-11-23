<script lang="ts">
  import type { RibbonCountDto } from '../../types';
  import { intText, ribbonLabel } from '../../settlement/labels';
  import { ribbonIconSrc } from '../../state/gameAssets.svelte';

  let { ribbon }: { ribbon: RibbonCountDto } = $props();
  const src = $derived(ribbonIconSrc(ribbon.key));
</script>

{#if src}
  <div class="ribbon-tile" title={`${ribbonLabel(ribbon.key)} x${intText(ribbon.count)}`}>
    <img {src} alt="" />
    <span class="ribbon-count">x{intText(ribbon.count)}</span>
  </div>
  <span class="ribbon-label">{ribbonLabel(ribbon.key)}</span>
{/if}

<style>
  .ribbon-tile {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
    line-height: 0;
  }
  .ribbon-tile img {
    display: block;
    width: clamp(88px, 6.4vw, 116px);
    height: auto;
  }
  .ribbon-count {
    position: absolute;
    right: 8px;
    bottom: 4px;
    color: rgba(255, 255, 255, 0.94);
    font: 600 10.5px/1 var(--font-mono);
    text-shadow: 0 1px 2px rgba(0, 0, 0, 0.55);
  }
  .ribbon-label {
    display: block;
    max-width: 128px;
    overflow: hidden;
    color: var(--text-2);
    font-size: 11px;
    line-height: 1.2;
    text-align: center;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
