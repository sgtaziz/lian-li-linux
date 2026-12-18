import type { DeviceInfo } from "@/types";

export function screenMotorId(connected: boolean, devices: DeviceInfo[]): string | undefined {
  if (!connected) return;
  const controllers = devices.filter(d => d.family === "HydroShift2OledCurveLed");
  return controllers.length === 1 ? controllers[0].device_id : undefined;
}

export interface Pose {
  angle: number;
  height: number;
}

export interface Waypoint extends Pose {
  hold_ms: number;
}

export interface Preset {
  id: string;
  name: string;
  key: string;
  steps: Waypoint[];
}

export const maxSteps = 16;
export const home: Pose = { angle: 0, height: 98000 / 1771 };

export function validSteps(value: unknown): value is Waypoint[] {
  return Array.isArray(value) && value.length >= 1 && value.length <= maxSteps &&
    value.every(p => p && Number.isFinite(p.angle) && p.angle >= 0 && p.angle <= 45 &&
      Number.isFinite(p.height) && p.height >= 0 && p.height <= 100 &&
      Number.isInteger(p.hold_ms) && p.hold_ms >= 0 && p.hold_ms <= 30000);
}

export function validLibrary(value: unknown): value is Preset[] {
  if (!Array.isArray(value)) return false;
  const ids = new Set<string>(), names = new Set<string>(), keys = new Set<string>();
  for (const p of value) {
    if (!p || typeof p.id !== "string" || !/^[0-9a-f]{32}$/.test(p.id) || ids.has(p.id) ||
        typeof p.name !== "string" || !p.name.trim() || p.name.length > 48 ||
        names.has(p.name.trim().toLowerCase()) || typeof p.key !== "string" ||
        !/^[0-9]?$/.test(p.key) || (p.key && keys.has(p.key)) || !validSteps(p.steps)) return false;
    ids.add(p.id);
    names.add(p.name.trim().toLowerCase());
    keys.add(p.key);
  }
  return true;
}

export function copyPreset(preset: Preset): Preset {
  return { ...preset, steps: preset.steps.map(step => ({ ...step })) };
}

export function shortcutDigit(event: KeyboardEvent): string | null {
  if (event.repeat || event.isComposing || event.defaultPrevented ||
      !event.ctrlKey || !event.altKey || event.shiftKey || event.metaKey ||
      event.getModifierState("AltGraph")) return null;
  return /^Digit([0-9])$/.exec(event.code)?.[1] ?? null;
}

function duration(steps: number): number {
  return Math.ceil(Math.abs(steps) * 1000 / 270);
}

export function plan(start: Pose, steps: Waypoint[]) {
  let end = 0;
  const segments = steps.map((to, index) => {
    const from = index ? steps[index - 1] : start;
    const tilt = duration(Math.round(to.angle * 6) - Math.round(from.angle * 6));
    const lift = duration(Math.round(to.height * 17.71) - Math.round(from.height * 17.71));
    const travel = Math.max(tilt, lift);
    const begin = end;
    end += travel + (travel ? 500 : 0) + to.hold_ms;
    return { from, to, index, tilt, lift, begin, end };
  });
  return { segments, total: end };
}

export function sample(path: ReturnType<typeof plan>, time: number) {
  const segment = path.segments.find(s => time < s.end) ?? path.segments[path.segments.length - 1];
  const { from, to, index, tilt, lift, begin } = segment;
  const fraction = (ms: number) => ms ? Math.max(0, Math.min(1, (time - begin) / ms)) : 1;
  return {
    index,
    angle: from.angle + (to.angle - from.angle) * fraction(tilt),
    height: from.height + (to.height - from.height) * fraction(lift),
  };
}
