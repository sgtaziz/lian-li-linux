<script setup lang="ts">
import { onMounted } from "vue";
import { FolderOpen, RefreshCw } from "lucide-vue-next";
import { useTranslate } from "@/i18n";
import { useTheme3dStore } from "@/stores/theme3d";
import type { Theme3dSummary } from "@/types";

defineProps<{ selected: string | null }>();
const emit = defineEmits<{ select: [summary: Theme3dSummary] }>();

const t = useTranslate();
const store = useTheme3dStore();
const GUIDE = "docs/curve-themes.md";

onMounted(() => {
  void store.load();
});
</script>

<template>
  <div class="theme-grid-wrap">
    <div class="theme-grid-head">
      <n-button v-if="store.canImport" size="small" secondary type="primary"
        :loading="store.importing" :disabled="store.loading || store.importing" @click="store.importThemes()">
        <template #icon><FolderOpen :size="14" /></template>
        {{ t("lcd.theme3d.import") }}
      </n-button>
      <n-button size="small" quaternary :loading="store.loading" :disabled="store.loading || store.importing" @click="store.load()">
        <template #icon><RefreshCw :size="14" /></template>
        {{ t("lcd.theme3d.refresh") }}
      </n-button>
    </div>
    <p v-if="store.importing" role="status">{{ t("lcd.theme3d.importing") }}</p>
    <n-alert v-else-if="store.importError" type="error">{{ store.importError }}</n-alert>
    <n-alert v-else-if="store.importResult" :type="store.importResult.failed ? 'warning' : store.importResult.imported ? 'success' : 'info'">
      <span role="status">{{ t("lcd.theme3d.importResult", store.importResult) }}</span>
    </n-alert>
    <n-alert v-if="store.error" type="error">{{ t("lcd.theme3d.loadFailed", { error: store.error }) }}</n-alert>
    <template v-else-if="store.library">
      <p v-if="store.canImport" class="muted">{{ t("lcd.theme3d.importHint") }}</p>
      <div v-else class="theme-folder">
        <p>{{ t("lcd.theme3d.manual", { guide: GUIDE }) }}</p>
        <code>{{ store.library.folder }}</code>
      </div>
      <p v-if="!store.loading && !store.importing && !store.themes.length">{{ t("lcd.theme3d.empty") }}</p>
    </template>
    <div v-if="store.themes.length" class="theme-grid">
      <button
        v-for="theme in store.themes"
        :key="theme.theme_json"
        type="button"
        class="theme-tile"
        :class="{ active: theme.id === selected }"
        @click="emit('select', theme)"
      >
        <img :src="`data:image/jpeg;base64,${theme.preview_jpeg_base64}`" :alt="theme.name" />
        <span class="theme-name">{{ theme.name }}</span>
      </button>
    </div>
  </div>
</template>

<style scoped>
.theme-grid-wrap, .theme-folder {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.theme-grid-wrap p {
  margin: 0;
  overflow-wrap: anywhere;
}
.theme-grid-head {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px;
}
.theme-folder code {
  display: block;
  padding: 8px 10px;
  border-radius: 6px;
  background: var(--md-surface-container-highest);
  font-family: var(--font-mono);
  font-size: 12px;
  overflow-wrap: anywhere;
  user-select: all;
}
.theme-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(160px, 1fr));
  gap: 10px;
}
.theme-tile {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 4px;
  padding: 6px;
  border: 2px solid transparent;
  border-radius: 8px;
  background: transparent;
  color: inherit;
  cursor: pointer;
}
.theme-tile.active {
  border-color: var(--n-color-target, currentColor);
}
.theme-tile img {
  width: 100%;
  aspect-ratio: 2288 / 1080;
  object-fit: cover;
  border-radius: 4px;
  background: #000;
}
.theme-name {
  font-size: 12px;
  text-align: center;
}
</style>
