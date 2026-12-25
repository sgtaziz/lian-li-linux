<script setup lang="ts">
import { computed, ref } from "vue";
import { useDevicesStore } from "@/stores/devices";
import { useAioStore } from "@/stores/aio";
import { useDeviceNamesStore } from "@/stores/deviceNames";
import AioCard from "@/components/aio/AioCard.vue";
import EmptyState from "@/components/common/EmptyState.vue";

const devices = useDevicesStore();
const aio = useAioStore();
const names = useDeviceNamesStore();

const aios = computed(() => devices.aioDevices);
const wirelessAios = computed(() =>
  devices.list.filter((device) => device.family === "WirelessAio" || (device.device_id.startsWith("wireless:") && device.startup_image))
);

const unbindingId = ref<string | null>(null);
async function unlockWiredLcd(deviceId: string) {
  unbindingId.value = deviceId;
  try {
    await aio.unbindWireless(deviceId.replace(/^wireless:/, ""));
  } finally {
    unbindingId.value = null;
  }
}
</script>

<template>
  <div class="page aio-page">
    <div v-for="device in wirelessAios" :key="device.device_id" class="card wireless-banner">
      <span>{{ names.label(device.device_id, device.name) }} (Wireless RF active)</span>
      <n-button
        size="small"
        type="primary"
        :loading="unbindingId === device.device_id"
        @click="unlockWiredLcd(device.device_id)"
      >
        Unlock LCD
      </n-button>
    </div>

    <AioCard v-for="d in aios" :key="d.device_id" :device="d" />
    <EmptyState v-if="!aios.length" kind="aio" />
  </div>
</template>

<style scoped>
.aio-page {
  display: flex;
  flex-direction: column;
  gap: var(--space-4);
}
.wireless-banner {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-3);
  padding: var(--space-3) var(--space-4);
}
</style>
