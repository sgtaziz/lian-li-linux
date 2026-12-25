<script setup lang="ts">
import { computed, ref } from "vue";
import { useDialog, useMessage } from "naive-ui";
import { useDevicesStore, type DisplaySwitchError } from "@/stores/devices";
import { useConfigStore } from "@/stores/config";
import { useIpc } from "@/composables/useIpc";
import DeviceCard from "@/components/devices/DeviceCard.vue";
import EmptyState from "@/components/common/EmptyState.vue";
import { Cpu, Fan, Lock, Monitor, Palette, Thermometer, Unlock } from "lucide-vue-next";
import { useThermalStore } from "@/stores/thermal";
import { useTranslate } from "@/i18n";

const devices = useDevicesStore();
const config = useConfigStore();
const thermal = useThermalStore();
const dialog = useDialog();
const message = useMessage();
const ipc = useIpc();
const t = useTranslate();
const lockBusy = ref(false);
const hasWirelessDevices = computed(() =>
  devices.displayCards.some((d) => d.device_id.startsWith("wireless:") || d.is_unbound_wireless),
);

async function onToggleBindLock(nextLocked: boolean) {
  const confirmed = await new Promise<boolean>((resolve) => {
    dialog.warning({
      title: t(nextLocked ? "devices.wireless.lockTitle" : "devices.wireless.unlockTitle"),
      content: t(nextLocked ? "devices.wireless.lockContent" : "devices.wireless.unlockContent"),
      positiveText: t(nextLocked ? "devices.wireless.lockConfirm" : "devices.wireless.unlockConfirm"),
      negativeText: t("common.cancel"),
      onPositiveClick: () => resolve(true),
      onNegativeClick: () => resolve(false),
      onClose: () => resolve(false),
      onMaskClick: () => resolve(false),
    });
  });
  if (!confirmed) return;
  lockBusy.value = true;
  try {
    await ipc.request("SetWirelessBindLock", { locked: nextLocked });
    config.config.wireless_bind_locked = nextLocked;
    message.success(t(nextLocked ? "devices.wireless.lockedToast" : "devices.wireless.unlockedToast"));
  } catch (err) {
    message.error(String(err));
  } finally {
    lockBusy.value = false;
  }
}

const empty = computed(() => devices.displayCards.length === 0);

const counts = computed(() => {
  const list = devices.visible;
  return {
    total: list.length,
    cooling: list.filter((d) => d.has_fan || d.has_pump).length,
    lighting: list.filter((d) => d.has_rgb).length,
    screens: list.filter((d) => d.has_lcd).length,
  };
});

function tempTone(celsius: number): string {
  if (celsius < 60) return "cool";
  if (celsius < 80) return "warm";
  return "hot";
}

// Readings exist only while thermal alerts poll sensors; the page adds no sensor polling of its own.
const temps = computed(() =>
  [
    { id: "cpu", label: t("devices.hero.cpu"), value: thermal.cpuTemp, icon: Cpu },
    { id: "gpu", label: t("devices.hero.gpu"), value: thermal.gpuTemp, icon: Thermometer },
  ].filter((temp): temp is typeof temp & { value: number } => temp.value !== null),
);

function switchErrorText(error: DisplaySwitchError): string {
  return "message" in error ? error.message : t("devices.page.switchTimeout", { name: error.timedOutDevice });
}

</script>

<template>
  <div class="page devices-page">
    <n-alert v-for="(error, id) in devices.displaySwitchErrors" :key="id" type="error" closable @close="delete devices.displaySwitchErrors[id]">{{ switchErrorText(error) }}</n-alert>

    <section class="summary">
      <div class="summary-count">
        <span class="count">{{ counts.total }}</span>
        <span class="count-label">{{ t("devices.hero.connected") }}</span>
      </div>
      <div class="chips">
        <span class="chip chip-cooling"><Fan :size="15" />{{ counts.cooling }} {{ t("devices.hero.cooling") }}</span>
        <span class="chip chip-lighting"><Palette :size="15" />{{ counts.lighting }} {{ t("devices.hero.lighting") }}</span>
        <span class="chip chip-screens"><Monitor :size="15" />{{ counts.screens }} {{ t("devices.hero.screens") }}</span>
      </div>
      <div v-if="temps.length" class="temps">
        <span v-for="temp in temps" :key="temp.id" class="chip temp-chip">
          <component :is="temp.icon" :size="15" />{{ temp.label }}
          <strong>{{ Math.round(temp.value) }}°C</strong>
          <span class="tone" :class="`tone-${tempTone(temp.value)}`" />
        </span>
      </div>
    </section>

    <EmptyState v-if="empty" kind="devices" />

    <template v-else>
      <div class="list-header">
        <h2 class="section-title list-title">{{ t("devices.hero.hardware") }}</h2>
        <div v-if="hasWirelessDevices" class="bind-lock-control">
          <component :is="config.config.wireless_bind_locked ? Lock : Unlock" :size="15" />
          <span id="bind-lock-label">{{ t("devices.wireless.lockBound") }}</span>
          <n-switch
            aria-labelledby="bind-lock-label"
            size="small"
            :loading="lockBusy"
            :value="config.config.wireless_bind_locked"
            @update:value="onToggleBindLock"
          />
        </div>
      </div>
      <div class="device-list">
        <DeviceCard
          v-for="d in devices.displayCards"
          :key="d.device_id"
          :device="d"
        />
      </div>
    </template>
  </div>
</template>

<style scoped>
.page {
  width: 100%;
  display: flex;
  flex-direction: column;
  gap: var(--space-4);
}
.summary {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-3) var(--space-6);
  padding: var(--space-3) 20px;
  border-radius: 20px;
  background: var(--md-primary-container);
  color: var(--md-on-primary-container);
}
.summary-count {
  display: flex;
  align-items: baseline;
  gap: var(--space-2);
}
.count {
  font-family: var(--font-display);
  font-size: 28px;
  font-weight: 600;
  line-height: 1;
}
.count-label {
  font-family: var(--font-display);
  font-size: 16px;
  font-weight: 500;
}
.chips,
.temps {
  display: flex;
  flex-wrap: wrap;
  gap: var(--space-2);
}
.temps {
  margin-left: auto;
}
.chip {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 4px 12px;
  border-radius: 12px;
  font-size: var(--font-size-sm);
  font-weight: 600;
  white-space: nowrap;
}
.chip-cooling {
  background: var(--md-secondary-container);
  color: var(--md-on-secondary-container);
}
.chip-lighting {
  background: var(--md-tertiary-container);
  color: var(--md-on-tertiary-container);
}
.chip-screens,
.temp-chip {
  background: var(--md-surface);
  color: var(--md-on-surface);
}
.tone {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: var(--md-outline-variant);
}
.tone-cool { background: var(--temp-cool); }
.tone-warm { background: var(--temp-warm); }
.tone-hot { background: var(--temp-hot); }
.list-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-3);
  margin: var(--space-4) 0 0;
}
.list-title {
  margin: 0;
}
.bind-lock-control {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 6px 12px;
  border-radius: 12px;
  background: var(--md-surface-container-low);
  color: var(--md-on-surface);
  font-size: var(--font-size-sm);
  font-weight: 600;
}
.device-list {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(min(100%, 440px), 1fr));
  gap: var(--space-4);
}
</style>
