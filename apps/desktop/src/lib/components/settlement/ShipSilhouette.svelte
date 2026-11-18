<script lang="ts">
  import { shipIconSrc } from '../../state/gameAssets.svelte';
  import type { ShipDto } from '../../types';

  let {
    ship,
    dead = false,
    mirrored = false,
    size = 'md'
  }: {
    ship: ShipDto;
    /** Sunk ships use the client's `ship_dead_icons` art. */
    dead?: boolean;
    mirrored?: boolean;
    size?: 'xs' | 'sm' | 'md' | 'lg';
  } = $props();

  const src = $derived(shipIconSrc(ship.id, dead));
</script>

{#if src}
  <span class="ship-silhouette {size}" class:mirrored title={ship.name}>
    <img {src} alt="" />
  </span>
{/if}

<style>
  .ship-silhouette {
    display: inline-flex;
    flex: 0 0 auto;
    line-height: 0;
  }
  .ship-silhouette.mirrored img {
    transform: scaleX(-1);
  }
  .ship-silhouette img {
    display: block;
    width: auto;
    height: 22px;
  }
  .ship-silhouette.xs img {
    height: 13px;
  }
  .ship-silhouette.sm img {
    height: 18px;
  }
  .ship-silhouette.lg img {
    height: 34px;
  }
</style>
