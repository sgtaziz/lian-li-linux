import type { MessageKey } from "@/i18n";
import type { SensorCategory } from "@/types";

export type Theme3dUnit = "Percent" | "Celsius" | "Rpm" | "Watt" | "Volt" | "Ghz" | "Gb" | "Speed";

interface Theme3dMetric {
  unit: Theme3dUnit;
  category: SensorCategory | null;
}

// Mirrors METRICS in lianli-shared/src/theme3d.rs. The daemon fills a slot that
// has no sensor with the source it picks for the category, if this machine has one.
export const THEME3D_METRICS: Record<string, Theme3dMetric> = {
  CPULOAD: { unit: "Percent", category: "cpu_usage" },
  GPULOAD: { unit: "Percent", category: "gpu_usage" },
  RAMLOAD: { unit: "Percent", category: "mem_usage" },
  DRVLOAD: { unit: "Percent", category: null },
  CPUTEMP: { unit: "Celsius", category: "cpu_temp" },
  GPUTEMP: { unit: "Celsius", category: "gpu_temp" },
  HDDTEMP: { unit: "Celsius", category: null },
  CPUFAN: { unit: "Rpm", category: null },
  GPUFAN: { unit: "Rpm", category: null },
  PUMPLIANLI: { unit: "Rpm", category: null },
  CPUPWR: { unit: "Watt", category: null },
  GPUPWR: { unit: "Watt", category: null },
  CPUVOLTAGE: { unit: "Volt", category: null },
  GPUVOLTAGE: { unit: "Volt", category: null },
  CPUCLOCK_G: { unit: "Ghz", category: null },
  GPUCLOCK_G: { unit: "Ghz", category: "gpu_clock_core" },
  RAM_GB: { unit: "Gb", category: "mem_used" },
  UPSPEED: { unit: "Speed", category: "network_tx" },
  DOWNDSPEED: { unit: "Speed", category: "network_rx" },
};

const THEME3D_METRIC_LABELS: Record<string, MessageKey> = {
  CPULOAD: "lcd.theme3d.metrics.cpuUsage",
  GPULOAD: "lcd.theme3d.metrics.gpuUsage",
  RAMLOAD: "lcd.theme3d.metrics.memoryUsage",
  DRVLOAD: "lcd.theme3d.metrics.driveUsage",
  CPUTEMP: "lcd.theme3d.metrics.cpuTemperature",
  GPUTEMP: "lcd.theme3d.metrics.gpuTemperature",
  HDDTEMP: "lcd.theme3d.metrics.driveTemperature",
  CPUFAN: "lcd.theme3d.metrics.cpuFanSpeed",
  GPUFAN: "lcd.theme3d.metrics.gpuFanSpeed",
  PUMPLIANLI: "lcd.theme3d.metrics.pumpSpeed",
  CPUPWR: "lcd.theme3d.metrics.cpuPower",
  GPUPWR: "lcd.theme3d.metrics.gpuPower",
  CPUVOLTAGE: "lcd.theme3d.metrics.cpuVoltage",
  GPUVOLTAGE: "lcd.theme3d.metrics.gpuVoltage",
  CPUCLOCK_G: "lcd.theme3d.metrics.cpuClock",
  GPUCLOCK_G: "lcd.theme3d.metrics.gpuCoreClock",
  RAM_GB: "lcd.theme3d.metrics.memoryUsed",
  UPSPEED: "lcd.theme3d.metrics.networkUpload",
  DOWNDSPEED: "lcd.theme3d.metrics.networkDownload",
};

export function metricLabelKey(metric: string): MessageKey | null {
  return Object.prototype.hasOwnProperty.call(THEME3D_METRIC_LABELS, metric) ? THEME3D_METRIC_LABELS[metric] : null;
}

const BAR_MAX_SUFFIX: Partial<Record<Theme3dUnit, string>> = {
  Ghz: "GHz",
  Volt: "V",
  Speed: "MB/s",
  Rpm: "RPM",
  Watt: "W",
  Gb: "GB",
};

export function barMaxSuffix(metric: string): string | null {
  const unit = THEME3D_METRICS[metric]?.unit;
  return unit ? (BAR_MAX_SUFFIX[unit] ?? null) : null;
}

export const AUTOMATIC_CATEGORIES: SensorCategory[] = [
  ...new Set(Object.values(THEME3D_METRICS).flatMap((metric) => (metric.category ? [metric.category] : []))),
];

export function metricCategory(metric: string): SensorCategory | null {
  return THEME3D_METRICS[metric]?.category ?? null;
}
