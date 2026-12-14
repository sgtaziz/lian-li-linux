import type { LcdConfig, MediaType, Theme3dSettings } from "@/types";

export type MediaChoice = MediaType | "theme3d";

/** Mirrors `LcdConfig::theme3d_settings`: a 3D theme is a video entry that carries `theme3d`. */
export function isTheme3d(entry: LcdConfig): entry is LcdConfig & { type: "video"; theme3d: Theme3dSettings } {
  return entry.type === "video" && entry.theme3d != null;
}
