import { defineStore } from "pinia";
import { computed, ref, shallowRef, watch } from "vue";
import { useIpc } from "@/composables/useIpc";
import { tr } from "@/i18n";
import { useDaemonStore } from "@/stores/daemon";
import type { Theme3dLibrary } from "@/types";
import { invoke } from "@/utils/backendText";

type ImportResult = { imported: number; skipped: number; failed: number };

export const useTheme3dStore = defineStore("theme3d", () => {
  const ipc = useIpc();
  const daemon = useDaemonStore();
  const library = shallowRef<Theme3dLibrary | null>(null);
  const themes = computed(() => library.value?.themes ?? []);
  const canImport = computed(() => library.value?.can_import === true && daemon.canWrite);
  const error = ref("");
  const loading = ref(false);
  const importing = ref(false);
  const importResult = ref<ImportResult | null>(null);
  const importError = ref("");
  let generation = 0;

  watch([() => daemon.connected, () => daemon.info?.instance_id, () => daemon.socketPath], () => {
    generation++;
    library.value = null;
    loading.value = false;
    error.value = "";
    importResult.value = null;
    importError.value = "";
    if (daemon.connected && !importing.value) void load();
  });

  async function load() {
    if (loading.value || importing.value) return;
    const current = generation;
    loading.value = true;
    error.value = "";
    try {
      const result = await ipc.request<Theme3dLibrary>("List3dThemes", null, daemon.info?.instance_id);
      if (current === generation) library.value = result;
    } catch (reason) {
      if (current !== generation) return;
      library.value = null;
      error.value = String(reason);
    } finally {
      if (current === generation) loading.value = false;
    }
  }

  async function importThemes() {
    if (!canImport.value || loading.value || importing.value) return;
    const current = generation;
    importing.value = true;
    importResult.value = null;
    importError.value = "";
    try {
      const result = await invoke<ImportResult | null>("import_curve_themes", {
        title: tr("lcd.theme3d.sourceFolder"),
      });
      if (current === generation) importResult.value = result;
    } catch (reason) {
      if (current === generation) importError.value = String(reason);
    } finally {
      importing.value = false;
      if (daemon.connected && (current !== generation || importResult.value || importError.value)) await load();
    }
  }

  return { library, themes, canImport, error, loading, load, importing, importResult, importError, importThemes };
});
