<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { useDaemonStore } from "@/stores/daemon";
import type {
  LcdConfig,
  SensorCategory,
  Theme3dReadout,
  Theme3dSettings,
  Theme3dSlotConfig,
  Theme3dSummary,
} from "@/types";
import { useTranslate } from "@/i18n";
import { useConfigStore } from "@/stores/config";
import { useLcdStore } from "@/stores/lcd";
import { useTheme3dStore } from "@/stores/theme3d";
import { enumerateSensorsAsOptions, decodeOption, sourceKey, sourceToConfig } from "@/stores/sensorOptions";
import { AUTOMATIC_CATEGORIES, barMaxSuffix, metricCategory, metricLabelKey } from "@/utils/theme3dMetrics";
import { clampPosition, type PanelPosition } from "@/utils/theme3dPosition";
import NumberField from "@/components/common/NumberField.vue";
import SensorSelect from "@/components/common/SensorSelect.vue";
import Theme3dGrid from "@/components/lcd/Theme3dGrid.vue";
import Theme3dPosition from "@/components/lcd/Theme3dPosition.vue";

const props = defineProps<{ entry: LcdConfig }>();

const t = useTranslate();
const config = useConfigStore();
const lcd = useLcdStore();
const store = useTheme3dStore();
const daemon = useDaemonStore();

const selectedTheme = computed(() => props.entry.theme3d?.theme || null);
const summary = computed(() => store.themes.find((theme) => theme.id === selectedTheme.value) ?? null);

// Categories the daemon finds a sensor for on this machine; null until it answers.
const foundCategories = ref<Set<SensorCategory> | null>(null);
watch([() => daemon.connected, () => daemon.info?.instance_id, () => daemon.socketPath], async (_, __, onCleanup) => {
  foundCategories.value = null;
  if (!daemon.connected) return;
  let current = true;
  onCleanup(() => { current = false; });
  try {
    const sources = await lcd.suggestSensorSources(AUTOMATIC_CATEGORIES);
    if (!current) return;
    foundCategories.value = new Set(AUTOMATIC_CATEGORIES.filter((_, index) => sources[index]));
  } catch {
    // Without an answer the metric table decides.
  }
}, { immediate: true });

function hasAutomaticSensor(metric: string): boolean {
  const category = metricCategory(metric);
  return category !== null && (foundCategories.value?.has(category) ?? true);
}

const MISSING_SENSOR = "missing";

const sensorOptions = computed(() => [
  { label: t("lcd.theme3d.automatic"), value: "" },
  ...enumerateSensorsAsOptions(config.sensors, false),
]);

function selectTheme(theme: Theme3dSummary) {
  const sameTheme = theme.id === selectedTheme.value;
  if (sameTheme && props.entry.path === theme.video_mp4) return;
  props.entry.path = theme.video_mp4;
  props.entry.orientation = 0;
  if (!sameTheme) {
    props.entry.theme3d = {
      theme: theme.id,
      slots: theme.slots.map(() => ({ metric: null, source: null, bar_max: null })),
    };
  }
  config.markDirty();
}

function slotConfig(index: number): Theme3dSlotConfig {
  const settings = (props.entry.theme3d ??= { theme: "", slots: [] });
  while (settings.slots.length <= index) settings.slots.push({ metric: null, source: null, bar_max: null });
  return settings.slots[index];
}

function metricOf(index: number): string {
  return props.entry.theme3d?.slots[index]?.metric ?? summary.value?.slots[index]?.metric ?? "";
}

function barSuffix(index: number): string | null {
  return barMaxSuffix(metricOf(index));
}

function showsBarMax(index: number): boolean {
  return !!summary.value?.slots[index]?.has_bar && barSuffix(index) !== null;
}

const metricOptions = computed(() =>
  (summary.value?.labels ?? []).map((metric) => {
    const key = metricLabelKey(metric);
    return { label: key ? t(key) : metric, value: metric };
  }),
);

function onMetric(index: number, value: string) {
  if (value === metricOf(index)) return;
  const slot = slotConfig(index);
  slot.metric = value;
  slot.source = null;
  slot.bar_max = null;
  config.markDirty();
}

const sensorValues = computed(() =>
  (summary.value?.slots ?? []).map((_, index) => {
    const source = props.entry.theme3d?.slots[index]?.source;
    if (!source) return "";
    const key = sourceKey(source);
    const sensor = config.sensors.find((s) => sourceKey(sourceToConfig(s.source)) === key);
    return sensor ? JSON.stringify(sensor.source) : MISSING_SENSOR;
  }),
);

function sensorMissing(index: number): boolean {
  return sensorValues.value[index] === MISSING_SENSOR;
}

function sensorOptionsFor(index: number) {
  if (!sensorMissing(index)) return sensorOptions.value;
  return [{ label: t("lcd.theme3d.sensorMissing"), value: MISSING_SENSOR }, ...sensorOptions.value];
}

function needsSensorPick(index: number): boolean {
  return !props.entry.theme3d?.slots[index]?.source && !hasAutomaticSensor(metricOf(index));
}

function missingSensorHint(index: number): string {
  return t(
    hasAutomaticSensor(metricOf(index)) ? "lcd.theme3d.sensorMissingHint" : "lcd.theme3d.sensorMissingNoAutomaticHint",
  );
}

function onSensor(index: number, value: string) {
  if (value === MISSING_SENSOR || value === sensorValues.value[index]) return;
  slotConfig(index).source = decodeOption(value);
  config.markDirty();
}

function onBarMax(index: number, value: number | null) {
  slotConfig(index).bar_max = value;
  config.markDirty();
}

const selectedSlot = ref(0);
const readouts = ref<Theme3dReadout[] | null>(null);
const refreshingLimits = ref(false);
watch(selectedTheme, () => {
  selectedSlot.value = 0;
  readouts.value = null;
});

const readoutSettings = computed(() => {
  const theme = summary.value;
  if (!theme?.slots.length) return null;
  const slots = theme.slots.map((_, index) => {
    const slot = props.entry.theme3d?.slots[index];
    return { metric: slot?.metric ?? null, source: null, bar_max: slot?.bar_max ?? null };
  });
  return JSON.stringify({ theme: theme.id, slots } satisfies Theme3dSettings);
});
watch([readoutSettings, () => store.library], async ([settings], _, onCleanup) => {
  let current = true;
  onCleanup(() => { current = false; });
  refreshingLimits.value = true;
  const rendered = settings
    ? await store.renderReadouts(JSON.parse(settings)).catch((error) => {
        console.warn("3D theme readouts could not be drawn", error);
        return null;
      })
    : null;
  if (!current) return;
  readouts.value = rendered;
  refreshingLimits.value = false;
}, { immediate: true });

// Null until the limits are known, and when the daemon does not report the theme's own positions.
const positions = computed<PanelPosition[] | null>(() => {
  const slots = summary.value?.slots ?? [];
  const shown = slots.flatMap((slot, index) => {
    const position = props.entry.theme3d?.slots[index]?.position ?? slot.position;
    const limits = readouts.value?.[index];
    return position && limits ? [clampPosition(position, limits)] : [];
  });
  return shown.length > 0 && shown.length === slots.length ? shown : null;
});

function setPosition(index: number, position: PanelPosition | null) {
  slotConfig(index).position = position;
  config.markDirty();
}

function onMove(index: number, position: PanelPosition) {
  const limits = readouts.value?.[index];
  if (!limits || refreshingLimits.value) return;
  selectedSlot.value = index;
  setPosition(index, clampPosition(position, limits));
}

function onAxis(index: number, axis: 0 | 1, value: number) {
  const current = positions.value?.[index];
  if (!current) return;
  const next: PanelPosition = [...current];
  next[axis] = value;
  onMove(index, next);
}
</script>

<template>
  <div class="theme3d-panel">
    <Theme3dGrid :selected="selectedTheme" @select="selectTheme" />
    <n-alert v-if="selectedTheme && !summary && store.library && !store.loading && !store.importing && !store.error" type="warning">
      {{ t("lcd.theme3d.missingTheme", { theme: selectedTheme }) }}
    </n-alert>
    <Theme3dPosition
      v-if="summary && positions && readouts"
      :preview="summary.preview_jpeg_base64"
      :positions="positions"
      :readouts="readouts"
      :selected="selectedSlot"
      @select="(index) => (selectedSlot = index)"
      @move="onMove"
    />
    <div v-if="summary" class="slots">
      <div v-for="(_, index) in summary.slots" :key="index" class="slot">
        <h4 class="slot-title">{{ t("lcd.theme3d.slot", { n: index + 1 }) }}</h4>
        <div class="field">
          <label class="muted">{{ t("lcd.theme3d.shows") }}</label>
          <n-select
            size="small"
            :value="metricOf(index)"
            :options="metricOptions"
            @update:value="(v: string) => onMetric(index, v)"
          />
        </div>
        <div class="field">
          <label class="muted">{{ t("lcd.theme3d.sensor") }}</label>
          <SensorSelect
            size="small"
            filterable
            :value="sensorValues[index]"
            :options="sensorOptionsFor(index)"
            @update:value="(v: string) => onSensor(index, v)"
          />
          <p v-if="sensorMissing(index)" class="muted hint">{{ missingSensorHint(index) }}</p>
          <p v-if="needsSensorPick(index)" class="muted hint">{{ t("lcd.theme3d.noAutomaticSensor") }}</p>
        </div>
        <div v-if="showsBarMax(index)" class="field">
          <label class="muted">{{ t("lcd.theme3d.barMax") }}</label>
          <NumberField
            :model-value="entry.theme3d?.slots[index]?.bar_max ?? null"
            :label="t('lcd.theme3d.barMax')"
            :unit="barSuffix(index) ?? undefined"
            :min="0"
            :max="1000000"
            :precision="2"
            @update:model-value="(v) => onBarMax(index, v)"
          />
          <n-button
            v-if="entry.theme3d?.slots[index]?.bar_max != null"
            size="tiny"
            quaternary
            @click="onBarMax(index, null)"
          >
            {{ t("lcd.theme3d.barMaxReset") }}
          </n-button>
        </div>
        <div v-if="positions && readouts" class="field">
          <div class="axes">
            <div class="field">
              <label class="muted">{{ t("lcd.theme3d.horizontal") }}</label>
              <NumberField
                :model-value="positions[index][0]"
                :label="t('lcd.theme3d.horizontal')"
                unit="px"
                :min="readouts[index].min[0]"
                :max="readouts[index].max[0]"
                :disabled="refreshingLimits"
                @update:model-value="(v) => onAxis(index, 0, v)"
              />
            </div>
            <div class="field">
              <label class="muted">{{ t("lcd.theme3d.vertical") }}</label>
              <NumberField
                :model-value="positions[index][1]"
                :label="t('lcd.theme3d.vertical')"
                unit="px"
                :min="readouts[index].min[1]"
                :max="readouts[index].max[1]"
                :disabled="refreshingLimits"
                @update:model-value="(v) => onAxis(index, 1, v)"
              />
            </div>
          </div>
          <n-button
            v-if="entry.theme3d?.slots[index]?.position"
            size="tiny"
            quaternary
            @click="setPosition(index, null)"
          >
            {{ t("lcd.theme3d.positionReset") }}
          </n-button>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.theme3d-panel {
  display: flex;
  flex-direction: column;
  gap: 16px;
}
.slots {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
  gap: 16px;
}
.slot {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.slot-title {
  margin: 0;
  font-size: 13px;
}
.field {
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.hint {
  margin: 0;
  font-size: 12px;
}
.axes {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 8px;
}
</style>
