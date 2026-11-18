<script lang="ts">
  import { classIconSrc } from '../state/gameAssets.svelte';
  import type { ShipDto } from '../types';

  let { ship }: { ship: ShipDto } = $props();

  // The client's minimap class icons (`gui/fla/minimap/ship_icons`) ship as
  // `#333`/white SVGs for light surfaces; the dark theme inverts them.
  const src = $derived(classIconSrc(ship.class));
</script>

{#if src}
  <img class="ship-type-icon" {src} alt={ship.classLabel} title="{ship.classLabel}" />
{/if}
