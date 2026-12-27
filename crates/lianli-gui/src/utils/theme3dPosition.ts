import type { Theme3dReadout } from "@/types";

/** Landscape pixels from the top left, as in `Theme3dSlotConfig::position`. */
export type PanelPosition = [number, number];

export const PANEL_SIZE: PanelPosition = [2288, 1080];

export type PositionLimits = Pick<Theme3dReadout, "min" | "max">;

export const PANEL_LIMITS: PositionLimits = { min: [0, 0], max: [PANEL_SIZE[0] - 1, PANEL_SIZE[1] - 1] };

export function clampPosition(position: PanelPosition, { min, max }: PositionLimits): PanelPosition {
  const clamp = (axis: 0 | 1) => Math.min(max[axis], Math.max(min[axis], Math.round(position[axis])));
  return [clamp(0), clamp(1)];
}

/** Where the 90 degree bend starts and ends, from the screen profile in L-Connect's 3D preview. */
export const BEND_EDGES = [1141, 1611] as const;
