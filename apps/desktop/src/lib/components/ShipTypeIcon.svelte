<script lang="ts">
  import { shipClassColor } from '../format';
  import type { ShipDto } from '../types';

  let { ship }: { ship: ShipDto } = $props();

  const ICONS: Record<string, { outer: string; inner: string }> = {
    BB: {
      outer: 'M10.5 5.80813L5.5 0.252579L0.5 5.80813V19.5H10.5V5.80813Z',
      inner:
        'M10 6V12.4418L1 7.84971V6L5.5 1L10 6ZM1 10.8497V8.41104L10 13.0032V15.4418L1 10.8497ZM1 11.411V19H10V16.0032L1 11.411Z'
    },
    CA: {
      outer: 'M10.5 5.80813L5.5 0.252579L0.5 5.80813V19.5H10.5V5.80813Z',
      inner:
        'M10 13.4418V6L5.5 1L1 6V8.84971L10 13.4418ZM10 14.0032L1 9.41104V19H10V14.0032Z'
    },
    DD: {
      outer: 'M0.350342 19.5L5.49992 0.0460548L10.6495 19.5H0.350342Z',
      inner: 'M10 19L5.5 2L1 19H10Z'
    },
    CV: {
      outer: 'M10.5 5.80813L5.5 0.252579L0.5 5.80813V19.5H10.5V5.80813Z',
      inner:
        'M10 7.50478V6L5.5 1L1 6V7.50478L10 7.50478ZM10 8.00478L5.74999 8.00478V19H5.24999V8.00478H1V19H10V8.00478Z'
    },
    SS: {
      outer: 'M0.350342 19.5L5.49992 0.0460587L10.6495 19.5H0.350342Z',
      inner:
        'M9.47185 17.0048L10 19H1L1.52815 17.0048L9.47185 17.0048ZM9.3395 16.5048L5.5 1.99999L1.6605 16.5048L9.3395 16.5048Z'
    }
  };

  const icon = $derived(ICONS[ship.class] ?? ICONS.CA);
  const color = $derived(shipClassColor(ship.class));
</script>

<svg
  class="ship-type-icon"
  style="--type:{color}"
  viewBox="0 0 11 20"
  fill="none"
  xmlns="http://www.w3.org/2000/svg"
  aria-hidden="true"
>
  <path class="ship-type-outer" fill-rule="evenodd" d={icon.outer} />
  <path class="ship-type-inner" fill-rule="evenodd" d={icon.inner} />
</svg>
