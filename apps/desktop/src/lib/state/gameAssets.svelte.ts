import { loadGameAssets } from '../ipc';
import type {
  BattleResultsDto,
  BattlefieldDto,
  GameAssetDto,
  GameAssetsDto
} from '../types';

/**
 * Shared view of the unpacked game assets (see
 * `neoradar_infrastructure::game_assets`). All game art the UI shows comes
 * from here; when `current` is null nothing game-owned is rendered, so the app
 * never falls back to synthesized art.
 */
export const gameAssets: { current: GameAssetsDto | null } = $state({ current: null });

const dataUri = (asset: GameAssetDto | null | undefined): string | undefined =>
  asset ? `data:${asset.mime};base64,${asset.data}` : undefined;

export function shipIconSrc(shipId: number, dead = false): string | undefined {
  const dto = gameAssets.current;
  return dataUri((dead ? dto?.shipDeadIcons : dto?.shipIcons)?.[String(shipId)]);
}

export function classIconSrc(shipClass: string): string | undefined {
  return dataUri(gameAssets.current?.classIcons[shipClass]);
}

export function teamIconSrc(kind: string): string | undefined {
  return dataUri(gameAssets.current?.teamIcons[kind]);
}

export function ribbonIconSrc(key: string): string | undefined {
  return dataUri(gameAssets.current?.ribbonIcons[key]);
}

export function achievementIconSrc(id?: number): string | undefined {
  const dto = gameAssets.current;
  return id == null
    ? dataUri(dto?.achievementIcon)
    : dataUri(dto?.achievementIcons[String(id)]);
}

export function achievementName(id: number): string | undefined {
  return gameAssets.current?.achievementNames[String(id)];
}

export function achievementType(id: number): string | undefined {
  return gameAssets.current?.achievementTypes[String(id)];
}

export function achievementDescription(id: number): string | undefined {
  return gameAssets.current?.achievementDescriptions[String(id)];
}

export function achievementRestriction(id: number): string | undefined {
  return gameAssets.current?.achievementRestrictions[String(id)];
}

export function masteryIconSrc(sign: string | null | undefined): string | undefined {
  return sign ? dataUri(gameAssets.current?.masteryIcons[sign]) : undefined;
}

export function moeIconSrc(division: boolean, grade: number): string | undefined {
  return dataUri(gameAssets.current?.moeIcons[`${division ? 'd' : 'p'}${grade}`]);
}

/** A localized tooltip string unpacked from the client's `global.mo`. */
export function gameText(key: string): string | undefined {
  return gameAssets.current?.texts[key];
}

/** Requests the assets needed by the current battle/results, once per change. */
export async function refreshGameAssets(
  battle: BattlefieldDto | null,
  results: BattleResultsDto | null
): Promise<void> {
  const players = [
    ...(battle?.allies ?? []),
    ...(battle?.enemies ?? []),
    ...(results?.players ?? [])
  ];
  const shipIds = players.map((player) => player.ship.id);
  const achievementIds = (results?.players ?? [])
    .flatMap((player) => player.achievements)
    .map((achievement) => achievement.id);
  const ribbonKeys = (results?.selfReport?.ribbons ?? []).map((ribbon) => ribbon.key);
  const masterySigns = [
    ...new Set(players.map((player) => player.masterySign).filter((sign): sign is string => !!sign))
  ];
  const moeMarks = players
    .flatMap((player) =>
      (['personal', 'division'] as const).map((kind) => {
        const mark = player.markOfExcellence?.[kind];
        return mark ? { division: kind === 'division', grade: mark.grade, nation: player.ship.nation } : null;
      })
    )
    .filter((mark): mark is NonNullable<typeof mark> => mark !== null);
  try {
    gameAssets.current = await loadGameAssets({
      shipIds: [...new Set(shipIds)],
      achievementIds: [...new Set(achievementIds)],
      ribbonKeys: [...new Set(ribbonKeys)],
      masterySigns,
      moeMarks
    });
  } catch {
    gameAssets.current = null;
  }
}
