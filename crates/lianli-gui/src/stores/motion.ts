import { computed, ref, watch } from "vue";
import { defineStore } from "pinia";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { useDaemonStore } from "@/stores/daemon";
import { useIpc } from "@/composables/useIpc";
import { tr } from "@/i18n";
import type { UiMessage } from "@/utils/backendText";
import { copyPreset, shortcutDigit, validLibrary, validSteps, type Preset, type Waypoint } from "@/utils/screenMotion";

interface Position {
  device_id: string;
  supports_sequences?: boolean;
  calibrated: boolean;
  moving: boolean;
  tilt_steps: number | null;
  height_steps: number | null;
  last_error: string | null;
  last_error_ui?: UiMessage | null;
  sequence?: {
    run_id: string;
    step: number;
    total: number;
    phase: "holding" | "moving";
    cancel_requested: boolean;
  } | null;
}

const storage = "lianli-linux.screen-motion.v1";

export const useMotionStore = defineStore("motion", () => {
  const presets = ref<Preset[]>([]);
  const invalidLibrary = ref(false);
  try {
    const saved = JSON.parse(localStorage.getItem(storage) ?? "[]");
    if (!validLibrary(saved)) invalidLibrary.value = true;
    else presets.value = saved;
  } catch {
    invalidLibrary.value = true;
  }

  const discardDraft = ref<() => boolean | Promise<boolean>>();
  const armed = ref(false);
  const previewing = ref(false);
  const planning = ref(false);
  const pending = ref(false);
  const error = ref("");
  const daemon = useDaemonStore();
  const ipc = useIpc();
  const device = computed(() => daemon.motionDevice);
  const instance = computed(() => daemon.canWrite && device.value ? daemon.info?.instance_id : undefined);
  const status = ref<Position>();
  const idle = computed(() => !!instance.value && status.value?.supports_sequences === true &&
    status.value.moving === false && !pending.value && !previewing.value);
  const pose = computed(() => {
    const p = status.value;
    if (!p?.calibrated || p.moving || p.tilt_steps == null || p.height_steps == null) return;
    return { angle: p.tilt_steps / 6, height: p.height_steps * 100 / 1771 };
  });
  const ready = computed(() => idle.value && !!pose.value && !status.value?.last_error);
  const bound = computed(() => presets.value.filter(p => p.key));

  function replaceLibrary(next: Preset[]) {
    if (invalidLibrary.value || !validLibrary(next)) return false;
    try {
      localStorage.setItem(storage, JSON.stringify(next));
    } catch {
      return false;
    }
    disarm();
    presets.value = next.map(copyPreset);
    return true;
  }

  let timer: ReturnType<typeof setTimeout> | undefined;
  let reading: Promise<void> | undefined;
  let recoveryReads = 0;
  const epoch = ref(0);
  let edits = 0;
  function disarm() {
    edits++;
    armed.value = false;
  }
  function schedule() {
    clearTimeout(timer);
    if (!pending.value && instance.value && (planning.value || armed.value || status.value?.moving || recoveryReads > 0)) {
      timer = setTimeout(refresh, status.value?.moving ? 450 : 4500);
    }
  }

  function refresh(): Promise<void> {
    if (reading) return reading;
    const id = device.value, expected = instance.value, generation = epoch.value;
    if (!expected || !id) return Promise.resolve();
    clearTimeout(timer);
    reading = ipc.request<Position>("GetScreenPosition", { device_id: id }, expected)
      .then(result => {
        if (generation !== epoch.value) return;
        if (result.device_id !== id) throw new Error(tr("motion.changed"));
        status.value = result;
        recoveryReads = result.moving ? 3 : 0;
        if (!result.supports_sequences || result.last_error || (!result.moving && !pose.value)) {
          if (armed.value && !result.last_error) error.value = tr("motion.changed");
          armed.value = false;
        }
      })
      .catch(e => {
        if (generation !== epoch.value) return;
        if (recoveryReads > 0) recoveryReads--;
        if (!status.value?.sequence || !recoveryReads) status.value = undefined;
        armed.value = false;
        error.value = String(e);
      })
      .finally(() => {
        reading = undefined;
        schedule();
      });
    return reading;
  }

  watch([device, instance, () => daemon.socketPath], () => {
    const interrupted = armed.value || pending.value || status.value?.moving;
    epoch.value++;
    armed.value = false;
    status.value = undefined;
    recoveryReads = 0;
    error.value = interrupted ? tr("motion.changed") : "";
    clearTimeout(timer);
    if (planning.value) void refresh();
  }, { flush: "sync" });

  watch(planning, visible => {
    if (visible) void refresh();
    else schedule();
  });

  const origin = computed(() => [epoch.value, status.value?.tilt_steps, status.value?.height_steps].join("/"));
  async function execute(action: "arm" | "calibrate" | "run" | "cancel", start: string,
                         steps?: Waypoint[], shortcutId?: string) {
    const id = device.value, expected = instance.value, generation = epoch.value;
    const cancelId = status.value?.sequence?.run_id;
    if (pending.value || !id || !expected || (action === "cancel" ? !cancelId : !idle.value)) return;
    const version = edits;
    pending.value = true;
    error.value = "";
    clearTimeout(timer);
    try {
      await reading;
      if (generation !== epoch.value) return;
      const params = { device_id: id };
      if (action === "cancel") {
        await ipc.request("CancelScreenSequence", { ...params, run_id: cancelId }, expected);
        return;
      }
      await refresh();
      const current = status.value;
      if (generation !== epoch.value || !current?.supports_sequences || current.moving ||
          origin.value !== start || previewing.value ||
          (action !== "calibrate" && (!pose.value || current.last_error))) {
        if (generation === epoch.value) {
          armed.value = false;
          if (!error.value && !current?.last_error) error.value = tr("motion.changed");
        }
        return;
      }
      if (action === "arm") {
        armed.value = edits === version && bound.value.length > 0;
      } else if (action === "calibrate") {
        armed.value = false;
        await ipc.request("CalibrateScreenPosition", params, expected);
      } else if (validSteps(steps)) {
        if (shortcutId && (edits !== version || !armed.value || !document.hasFocus() ||
            !bound.value.some(p => p.id === shortcutId))) return;
        recoveryReads = 3;
        await ipc.request("RunScreenSequence", {
          ...params, steps,
          expected_tilt_steps: current.tilt_steps,
          expected_height_steps: current.height_steps,
        }, expected);
      }
    } catch (e) {
      if (generation === epoch.value) {
        armed.value = false;
        error.value = String(e);
      }
    } finally {
      if (action !== "arm") await refresh();
      pending.value = false;
      schedule();
    }
  }

  let lastTrigger = -Infinity;
  function trigger(preset: Preset) {
    const now = performance.now();
    const repeated = now - lastTrigger < 1500;
    lastTrigger = now;
    if (repeated || !ready.value || document.querySelector('[role="dialog"], .n-modal-mask')) return;
    void execute("run", origin.value, copyPreset(preset).steps, preset.id);
  }

  function onKey(event: KeyboardEvent) {
    if (!event.isTrusted || !armed.value || !document.hasFocus() ||
        (event.target instanceof Element && event.target.closest("input, textarea, select, [contenteditable]"))) return;
    const digit = shortcutDigit(event);
    const match = bound.value.find(p => p.key === digit);
    if (match) {
      event.preventDefault();
      trigger(match);
    }
  }

  watch(armed, (enabled, _, onCleanup) => {
    if (!enabled || getCurrentWebviewWindow().label !== "main") return;
    window.addEventListener("keydown", onKey);
    onCleanup(() => window.removeEventListener("keydown", onKey));
  });

  return { presets, bound, invalidLibrary, replaceLibrary, discardDraft, armed, previewing, planning, pending, error,
    device, instance, status, idle, pose, ready, origin, refresh, execute, disarm };
});
