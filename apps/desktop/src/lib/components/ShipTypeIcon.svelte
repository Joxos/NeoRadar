<script lang="ts">
  import { classIconSrc } from '../state/gameAssets.svelte';
  import { shipClassLabel } from '../settlement/labels';
  import type { ShipDto } from '../types';

  let { ship }: { ship: ShipDto } = $props();

  // The client's minimap class icons (`gui/fla/minimap/ship_icons`) ship as
  // `#333`/white SVGs for light surfaces; the dark theme inverts them.
  const src = $derived(classIconSrc(ship.class));
</script>

{#if src}
  <img class="ship-type-icon" {src} alt={shipClassLabel(ship.class)} title={shipClassLabel(ship.class)} />
{/if}

<style>
  .ship-type-icon {
    width: 13px;
    height: 23px;
    display: block;
    flex: 0 0 auto;
    overflow: visible;
    user-select: none;
    pointer-events: none;
  }
  /* The unpacked minimap SVG is drawn for light surfaces; invert for dark. */
  :global(html[data-theme="dark"]) .ship-type-icon { filter: invert(1); }
</style>
