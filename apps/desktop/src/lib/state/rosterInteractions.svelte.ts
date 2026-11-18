import type { PlayerDto, Side } from '../types';
import type { BattleSession } from './battleSession.svelte';

export interface HoveredRow {
  player: PlayerDto;
  side: Side;
  rect: DOMRect;
}

export interface PlayerMenuState {
  player: PlayerDto;
  x: number;
  y: number;
}

const DETAIL_WIDTH = 326;
const DETAIL_HEIGHT = 230;
const DETAIL_GAP = 10;
const VIEWPORT_PADDING = 16;

/**
 * Roster-only interaction state: hovered player detail card and context menu.
 * Both are purely visual; the actions they trigger are delegated to the
 * battle session.
 */
export class RosterInteractions {
  hover = $state<HoveredRow | null>(null);
  menu = $state<PlayerMenuState | null>(null);
  /** Pinned account-data card opened from the context menu. */
  account = $state<PlayerDto | null>(null);

  detailPosition = $derived.by(() => {
    const current = this.hover;
    if (!current) {
      return null;
    }
    const left =
      current.side === 'ally'
        ? current.rect.right + DETAIL_GAP
        : current.rect.left - DETAIL_WIDTH - DETAIL_GAP;
    return {
      left: Math.max(
        VIEWPORT_PADDING,
        Math.min(window.innerWidth - DETAIL_WIDTH - VIEWPORT_PADDING, left)
      ),
      top: Math.max(
        VIEWPORT_PADDING,
        Math.min(window.innerHeight - DETAIL_HEIGHT, current.rect.top - 6)
      )
    };
  });

  #session: BattleSession;

  constructor(session: BattleSession) {
    this.#session = session;
  }

  onRowHover = (player: PlayerDto, side: Side, rect: DOMRect): void => {
    if (this.menu) {
      return;
    }
    this.hover = { player, side, rect };
  };

  onRowLeave = (): void => {
    this.hover = null;
  };

  onRowMenu = (player: PlayerDto, event: MouseEvent): void => {
    this.openMenu(player, event.clientX, event.clientY);
  };

  openMenu(player: PlayerDto, x: number, y: number): void {
    this.hover = null;
    this.menu = { player, x, y };
  }

  closeMenu(): void {
    this.menu = null;
  }

  openAccount = (): void => {
    const current = this.menu;
    if (!current) {
      return;
    }
    this.menu = null;
    this.account = current.player;
  };

  closeAccount(): void {
    this.account = null;
  }

  /** Closes any roster layer, e.g. before opening settings. */
  dismiss(): void {
    this.menu = null;
    this.hover = null;
    this.account = null;
  }

  selectWatch = (status: string): void => {
    const current = this.menu;
    if (!current) {
      return;
    }
    this.menu = null;
    void this.#session.toggleWatch(current.player, status);
  };

  copyStats = (): void => {
    const current = this.menu;
    if (!current) {
      return;
    }
    this.menu = null;
    void this.#session.copyPlayerStats(current.player);
  };
}
