<script lang="ts">
  import type { ShipDto } from '../types';

  let { ship }: { ship: ShipDto } = $props();

  /**
   * Paths are the client's own minimap class icons (WoWS 15.10,
   * `gui/fla/minimap/ship_icons/minimap_*.svg`), kept upright at their native
   * 9×16 ratio. The SVG is monochrome: the light theme uses the source colours
   * (#333 / white), the dark theme inverts them through CSS variables.
   */
  const ICONS: Record<string, { outer: string; inner: string[] }> = {
    BB: {
      outer: 'M4.5 0.5L9 5.62426V16H0V5.62426L4.5 0.5Z',
      inner: [
        'M1 6L4.5 2L8 6V9L1 6Z',
        'M1 15V10L8 13V15H1Z',
        'M1 7.45604V8.54401L8 11.544V10.456L1 7.45604Z'
      ]
    },
    CA: {
      outer: 'M4.5 0.5L9 5.62426V16H0V5.62426L4.5 0.5Z',
      inner: ['M8 6L4.5 2L1 6V7L8 10V6Z', 'M1 15H8V12L1 9V15Z']
    },
    DD: {
      outer: 'M9 16L4.5 0L0 16H9Z',
      inner: ['M1.25 15H7.75L4.5 3L1.25 15Z']
    },
    CV: {
      outer: 'M4.5 0.5L9 5.62426V16H0V5.62426L4.5 0.5Z',
      inner: ['M8 6L4.5 2L1 6V7H8V6Z', 'M8 8H5V15H8V8Z', 'M4 8H1V15H4V8Z']
    },
    SS: {
      outer: 'M9 16L4.5 0L0 16H9Z',
      inner: ['M7.20833 13L7.75 15H1.25L1.79167 13H7.20833Z', 'M6.9375 12L4.5 3L2.0625 12H6.9375Z']
    }
  };

  const icon = $derived(ICONS[ship.class] ?? ICONS.CA);
</script>

<svg
  class="ship-type-icon"
  viewBox="0 0 9 16"
  fill="none"
  xmlns="http://www.w3.org/2000/svg"
  preserveAspectRatio="xMidYMid meet"
  aria-hidden="true"
>
  <path class="ship-type-outer" fill-rule="evenodd" d={icon.outer} />
  {#each icon.inner as path, index (index)}
    <path class="ship-type-inner" fill-rule="evenodd" d={path} />
  {/each}
</svg>
