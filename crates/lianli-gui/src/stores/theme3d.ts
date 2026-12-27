import { defineStore } from "pinia";
import { computed, ref, shallowRef, watch } from "vue";
import { open } from "@tauri-apps/plugin-dialog";
import { useIpc } from "@/composables/useIpc";
import { tr } from "@/i18n";
import { useDaemonStore } from "@/stores/daemon";
import type { Theme3dImportStatus, Theme3dLibrary, Theme3dReadout, Theme3dSettings } from "@/types";
import { backendText } from "@/utils/backendText";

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
      const running = await ipc
        .request<Theme3dImportStatus | null>("GetTheme3dImportStatus", null, daemon.info?.instance_id)
        .catch(() => null);
      if (current === generation && running && !running.finished) void resume(running);
    } catch (reason) {
      if (current !== generation) return;
      library.value = null;
      error.value = String(reason);
    } finally {
      if (current === generation) loading.value = false;
    }
  }

  async function monitor(initial: Theme3dImportStatus, current: number): Promise<void> {
    let status = initial;
    while (!status.finished) {
      await new Promise((resolve) => setTimeout(resolve, 1000));
      if (current !== generation) return;
      const next = await ipc.request<Theme3dImportStatus | null>("GetTheme3dImportStatus", null, daemon.info?.instance_id);
      if (current !== generation) return;
      if (!next || next.operation_id !== initial.operation_id) throw new Error(tr("lcd.theme3d.importChanged"));
      status = next;
    }
    if (status.error) throw new Error(backendText(status.error, status.error_ui));
    importResult.value = { imported: status.imported, skipped: status.skipped, failed: status.failed };
  }

  async function track(start: () => Promise<Theme3dImportStatus | null>) {
    const current = generation;
    importing.value = true;
    importResult.value = null;
    importError.value = "";
    try {
      const initial = await start();
      if (initial && current === generation) await monitor(initial, current);
    } catch (reason) {
      if (current === generation) importError.value = String(reason);
    } finally {
      importing.value = false;
      if (daemon.connected && (current !== generation || importResult.value || importError.value)) await load();
    }
  }

  async function resume(status: Theme3dImportStatus) {
    if (importing.value) return;
    await track(async () => status);
  }

  async function importThemes() {
    if (!canImport.value || loading.value || importing.value) return;
    const instance = daemon.info?.instance_id;
    await track(async () => {
      const source = await open({ directory: true, multiple: false, title: tr("lcd.theme3d.sourceFolder") });
      if (typeof source !== "string") return null;
      return ipc.request<Theme3dImportStatus>("StartTheme3dImport", { source }, instance);
    });
  }

  async function renderReadouts(settings: Theme3dSettings) {
    return ipc.request<Theme3dReadout[]>("RenderTheme3dReadouts", { settings });
  }

  return {
    library,
    themes,
    canImport,
    error,
    loading,
    load,
    importing,
    importResult,
    importError,
    importThemes,
    renderReadouts,
  };
});
