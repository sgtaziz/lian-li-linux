<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch, type ComponentPublicInstance } from "vue";
import { onBeforeRouteLeave } from "vue-router";
import { useDialog, useMessage } from "naive-ui";
import { ArrowDown, ArrowUp, Copy, Keyboard, MapPinPlus, Play, Plus, Save, Square, Trash2, Waypoints } from "lucide-vue-next";
import ScreenStage from "@/components/motion/ScreenStage.vue";
import { useTranslate } from "@/i18n";
import { backendText } from "@/utils/backendText";
import { useMotionStore } from "@/stores/motion";
import { copyPreset, home, maxSteps, plan, sample, validSteps, type Preset, type Waypoint } from "@/utils/screenMotion";

const t = useTranslate();
const dialog = useDialog();
const message = useMessage();
const motor = useMotionStore();
const initial = ref(motor.pose ?? home);
const blank = (): Preset => ({ id: "", name: "", key: "", steps: [{ ...initial.value, hold_ms: 0 }] });
const draft = ref(copyPreset(motor.presets[0] ?? blank()));
const original = computed(() => motor.presets.find(p => p.id === draft.value.id));
const dirty = computed(() => JSON.stringify(draft.value) !== JSON.stringify(original.value ?? blank()));
const selected = ref(0);
const point = computed(() => draft.value.steps[selected.value]);
const full = computed(() => draft.value.steps.length >= maxSteps);
const options = computed(() => motor.presets.map(p => ({ label: p.name, value: p.id })));
const keys = computed(() => [
  { label: t("common.none"), value: "" },
  ...Array.from("1234567890", key => ({
    label: "Ctrl + Alt + " + key, value: key,
    disabled: motor.presets.some(p => p.key === key && p.id !== draft.value.id),
  })),
]);
const sequence = computed(() => motor.status?.sequence);
const hint = computed(() => {
  if (!motor.device) return t("motion.offline");
  if (!motor.instance || (motor.status && !motor.status.supports_sequences)) return t("motion.incompatible");
  if (!motor.status) return t("common.loading");
  if (sequence.value) return t(sequence.value.phase === "holding" ? "motion.holding" : "motion.moving",
    { step: sequence.value.step, total: sequence.value.total });
  if (motor.status.moving) return t("motion.busy");
  if (!motor.pose) return t("motion.unknown");
  return t("motion.tracked", { tilt: rounded(motor.pose.angle), lift: rounded(motor.pose.height) });
});
const path = computed(() => plan(motor.pose ?? home, draft.value.steps));
const frame = ref<ReturnType<typeof sample>>();
const view = computed(() => frame.value ?? { ...point.value, index: selected.value });
const progress = ref(0);
let animation = 0;

function rounded(n: number) {
  return Math.round(n * 10) / 10;
}

function stopPreview() {
  cancelAnimationFrame(animation);
  motor.previewing = false;
  frame.value = undefined;
  progress.value = 0;
}

watch(() => motor.pose, pose => {
  if (pose && !draft.value.id && !dirty.value && !motor.previewing &&
      (pose.angle !== initial.value.angle || pose.height !== initial.value.height)) {
    initial.value = pose;
    draft.value = blank();
  }
});

function preview() {
  if (motor.previewing) return stopPreview();
  const timeline = path.value;
  const start = performance.now();
  motor.previewing = true;
  function update(now: number) {
    const time = Math.max(0, now - start);
    frame.value = sample(timeline, time);
    progress.value = Math.min(1, time / Math.max(1, timeline.total));
    if (time < timeline.total) animation = requestAnimationFrame(update);
    else {
      selected.value = timeline.segments.length - 1;
      stopPreview();
    }
  }
  update(start);
}

watch(draft, () => {
  stopPreview();
  motor.disarm();
}, { deep: true });
const list = ref<HTMLElement>();
watch(() => view.value.index, index => {
  const container = list.value;
  const row = container?.children[index] as HTMLElement | undefined;
  if (!container || !row) return;
  const delta = row.getBoundingClientRect().top - container.getBoundingClientRect().top;
  if (delta < 0 || delta + row.offsetHeight > container.clientHeight) container.scrollTop += delta;
}, { flush: "post" });
onMounted(() => {
  motor.planning = true;
  motor.discardDraft = discard;
});
onUnmounted(() => {
  stopPreview();
  motor.planning = false;
  motor.discardDraft = undefined;
});

function axisLabel(axis: "angle" | "height" | "hold_ms") {
  return t(axis === "angle" ? "motion.tilt" : axis === "height" ? "motion.lift" : "motion.hold");
}

// Naive UI renders the focusable slider handle without an accessible name.
function nameSlider(slider: unknown, name: string) {
  const el = (slider as ComponentPublicInstance | null)?.$el;
  if (el instanceof HTMLElement) el.querySelector('[role="slider"]')?.setAttribute("aria-label", name);
}

function confirm(title: string, content: string, action: string) {
  return new Promise<boolean>(resolve => {
    dialog.warning({
      title, content, positiveText: action, negativeText: t("common.cancel"),
      autoFocus: false, onPositiveClick: () => resolve(true), onAfterLeave: () => resolve(false),
    });
  });
}

function discard() {
  return !dirty.value || confirm(t("motion.discard"), t("motion.discardBody"), t("motion.discardAction"));
}
onBeforeRouteLeave(discard);

async function load(id?: string) {
  if (!(await discard())) return;
  selected.value = 0;
  initial.value = motor.pose ?? home;
  draft.value = copyPreset(motor.presets.find(p => p.id === id) ?? blank());
}

function save(asCopy = false) {
  const next = copyPreset(draft.value);
  next.name = next.name.trim();
  if (asCopy) {
    next.id = "";
    next.key = "";
    const base = next.name;
    let number = 2;
    while (motor.presets.some(p => p.name.toLowerCase() === next.name.toLowerCase())) {
      const suffix = " (" + number++ + ")";
      next.name = base.slice(0, 48 - suffix.length) + suffix;
    }
  }
  const others = motor.presets.filter(p => p.id !== next.id);
  if (!next.name || others.some(p => p.name.toLowerCase() === next.name.toLowerCase())) {
    return message.warning(t("motion.nameError"));
  }
  if (next.key && others.some(p => p.key === next.key)) return message.warning(t("motion.bindingError"));
  if (!next.id) next.id = Array.from(crypto.getRandomValues(new Uint8Array(16)),
    byte => byte.toString(16).padStart(2, "0")).join("");
  const library = original.value && !asCopy
    ? motor.presets.map(p => p.id === next.id ? next : p) : [...others, next];
  if (!motor.replaceLibrary(library)) return message.error(t("motion.storageError"));
  draft.value = next;
  message.success(t("common.saved"));
}

async function removePreset() {
  const saved = original.value;
  if (!saved || !(await confirm(t("motion.remove"), t("motion.removeBody", { name: saved.name }), t("common.delete")))) return;
  if (!motor.replaceLibrary(motor.presets.filter(p => p.id !== saved.id))) return message.error(t("motion.storageError"));
  selected.value = 0;
  draft.value = copyPreset(motor.presets[0] ?? blank());
}

async function append(capture = false) {
  if (capture) await motor.refresh();
  if (full.value || motor.previewing || (capture && !motor.ready)) return;
  const next = capture && motor.pose ? { ...motor.pose, hold_ms: 0 } : { ...point.value };
  selected.value = draft.value.steps.push(next) - 1;
}

function reorder(offset: number) {
  const steps = draft.value.steps;
  const index = selected.value;
  const [current] = steps.splice(index, 1);
  if (offset) steps.splice(index + offset, 0, current);
  selected.value = Math.min(index + offset, steps.length - 1);
}

async function physical(action: "arm" | "calibrate" | "run", single = false) {
  const origin = motor.origin;
  const steps: Waypoint[] = single ? [{ ...point.value, hold_ms: 0 }] : copyPreset(draft.value).steps;
  const title = action === "arm" ? t("motion.arm") : action === "calibrate" ? t("motion.calibrate")
    : single ? t("motion.moveOne") : t("motion.run");
  const prompt = action === "arm"
    ? t("motion.armBody", {
        start: hint.value,
        keys: motor.bound.map(p => p.name + " (Ctrl + Alt + " + p.key + ")").join(", "),
      })
    : action === "calibrate" ? t("motion.calibrateBody")
    : t("motion.runBody", { start: hint.value, count: steps.length });
  if (await confirm(title, prompt, t("motion.clear"))) await motor.execute(action, origin, steps);
}
</script>

<template>
  <div class="motion-page">
    <div class="library">
      <n-select :value="draft.id || null" :options="options" :placeholder="t('motion.library')"
        :aria-label="t('motion.library')" :disabled="!options.length" @update:value="load" />
      <n-button secondary @click="load()"><template #icon><Plus :size="17" /></template>{{ t("motion.new") }}</n-button>
      <n-input v-model:value="draft.name" :maxlength="48" :placeholder="t('motion.name')" :aria-label="t('motion.name')" />
      <n-button type="primary" :disabled="motor.invalidLibrary || !dirty || !draft.name.trim()" @click="save()">
        <template #icon><Save :size="16" /></template>{{ t("motion.save") }}
      </n-button>
      <n-button circle quaternary :disabled="!original || motor.invalidLibrary" :title="t('motion.copy')"
        :aria-label="t('motion.copy')" @click="save(true)"><Copy :size="16" /></n-button>
      <n-button circle quaternary :disabled="!original || motor.invalidLibrary" :title="t('motion.remove')"
        :aria-label="t('motion.remove')" @click="removePreset"><Trash2 :size="16" /></n-button>
    </div>

    <n-alert v-if="motor.invalidLibrary" type="error">{{ t("motion.invalidLibrary") }}</n-alert>
    <n-alert v-if="motor.error" type="error" closable @close="motor.error = ''">{{ motor.error }}</n-alert>
    <n-alert v-if="motor.status?.last_error" type="warning">{{ backendText(motor.status.last_error, motor.status.last_error_ui) }}</n-alert>

    <div class="panel hardware">
      <div>
        <strong role="status"><span class="dot" :class="{ ready: motor.pose, busy: motor.status?.moving }" />{{ hint }}</strong>
        <p>{{ t(sequence ? "motion.cancelledHint" : "motion.caution") }}</p>
      </div>
      <n-button v-if="sequence" type="warning" :disabled="motor.pending || sequence.cancel_requested"
        @click="motor.execute('cancel', motor.origin)">
        {{ t(sequence.cancel_requested ? "motion.cancelling" : "motion.cancel") }}
      </n-button>
      <div v-else class="row">
        <n-button secondary :disabled="!motor.idle" @click="physical('calibrate')">{{ t("motion.calibrate") }}</n-button>
        <n-button type="primary" :disabled="!motor.ready || !validSteps(draft.steps)" @click="physical('run')">
          <template #icon><Waypoints :size="17" /></template>{{ t("motion.run") }}
        </n-button>
      </div>
    </div>

    <div class="editor">
      <section class="panel">
        <div class="row">
          <h2>{{ t("motion.simulation") }}</h2>
          <span class="time">{{ t("motion.estimate", { time: (path.total / 1000).toFixed(1) }) }}</span>
          <n-button secondary type="primary" size="small" :disabled="motor.pending || motor.status?.moving || !path.total" @click="preview">
            <template #icon><Square v-if="motor.previewing" :size="14" /><Play v-else :size="15" /></template>
            {{ t(motor.previewing ? "motion.stop" : "motion.preview") }}
          </n-button>
        </div>
        <ScreenStage :angle="view.angle" :height="view.height" :steps="draft.steps" :active="view.index" />
        <div class="track"><div :style="{ transform: 'scaleX(' + progress + ')' }" /></div>
        <p>{{ t("motion.previewNote") }}</p>
      </section>

      <section class="panel">
        <div class="row">
          <h2>{{ t("motion.steps") }} <small>{{ draft.steps.length }} / {{ maxSteps }}</small></h2>
          <n-button secondary size="small" :disabled="full || motor.previewing" @click="append()">
            <template #icon><Plus :size="16" /></template>{{ t("motion.add") }}
          </n-button>
          <n-button secondary size="small" :title="t('motion.teachHint')" :aria-label="t('motion.teach')"
            :disabled="full || !motor.ready" @click="append(true)">
            <template #icon><MapPinPlus :size="16" /></template>{{ t("motion.teach") }}
          </n-button>
        </div>
        <div ref="list" class="points">
          <button v-for="(step, i) in draft.steps" :key="i" type="button" class="point"
            :aria-pressed="view.index === i" :disabled="motor.previewing" @click="selected = i">
            <b>{{ i + 1 }}</b>
            <span>{{ rounded(step.angle) }}°</span><span>{{ rounded(step.height) }}%</span>
            <span>{{ t("motion.seconds", { time: step.hold_ms / 1000 }) }}</span>
          </button>
        </div>
        <div class="row controls">
          <strong>{{ t("motion.step", { index: selected + 1 }) }}</strong>
          <n-button size="small" quaternary circle :title="t('motion.earlier')" :aria-label="t('motion.earlier')"
            :disabled="!selected || motor.previewing" @click="reorder(-1)"><ArrowUp :size="16" /></n-button>
          <n-button size="small" quaternary circle :title="t('motion.later')" :aria-label="t('motion.later')"
            :disabled="selected === draft.steps.length - 1 || motor.previewing" @click="reorder(1)"><ArrowDown :size="16" /></n-button>
          <n-button size="small" quaternary circle :title="t('common.remove')" :aria-label="t('common.remove')"
            :disabled="draft.steps.length === 1 || motor.previewing" @click="reorder(0)"><Trash2 :size="15" /></n-button>
          <n-button size="small" secondary :disabled="!motor.ready" @click="physical('run', true)">{{ t("motion.moveOne") }}</n-button>
        </div>

        <div class="axes">
          <template v-for="axis in (['angle', 'height', 'hold_ms'] as const)" :key="axis">
            <label :for="'point-' + axis">{{ axisLabel(axis) }}</label>
            <n-slider :ref="slider => nameSlider(slider, axisLabel(axis))" :value="point[axis]" :max="axis === 'angle' ? 45 : axis === 'height' ? 100 : 30000"
              :step="axis === 'hold_ms' ? 100 : 1" :disabled="motor.previewing" :tooltip="false"
              @update:value="point[axis] = $event" />
            <n-input-number size="small" :value="axis === 'hold_ms' ? point.hold_ms / 1000 : rounded(point[axis])"
              :input-props="{ id: 'point-' + axis }" :min="0" :max="axis === 'angle' ? 45 : axis === 'height' ? 100 : 30"
              :step="axis === 'hold_ms' ? 0.1 : 1" :precision="axis === 'hold_ms' ? 3 : 1" :disabled="motor.previewing"
              :show-button="false" :clearable="false"
              @update:value="v => { if (v != null) point[axis] = axis === 'hold_ms' ? Math.round(v * 1000) : v; }">
              <template #suffix>{{ axis === "angle" ? "°" : axis === "height" ? "%" : "s" }}</template>
            </n-input-number>
          </template>
        </div>
      </section>
    </div>

    <section class="panel keyboard">
      <div class="row">
        <Keyboard :size="20" />
        <h2>{{ t("motion.keys") }}</h2>
        <n-select v-model:value="draft.key" :options="keys" :aria-label="t('motion.shortcut')" />
        <n-button v-if="!motor.armed" secondary type="primary" :disabled="!original || dirty || !motor.ready || !motor.bound.length"
          @click="physical('arm')">{{ t("motion.arm") }}</n-button>
        <n-button v-else secondary type="warning" @click="motor.disarm()">{{ t("motion.disarm") }}</n-button>
      </div>
      <p>{{ t("motion.keyNote") }}</p>
    </section>
  </div>
</template>

<style scoped>
.motion-page {
  display: grid;
  gap: 14px;
  max-width: 1280px;
  container-type: inline-size;
  font-variant-numeric: tabular-nums;
}
.panel {
  min-width: 0;
  padding: 17px 20px;
  background: var(--bg-surface);
  border-radius: 20px;
}
.editor, .library, .axes {
  display: grid;
  gap: 12px;
  align-items: center;
}
.library {
  grid-template-columns: minmax(120px, 1fr) auto minmax(140px, 1fr) auto auto auto;
  gap: 8px;
}
.editor { grid-template-columns: repeat(2, minmax(0, 1fr)); align-items: stretch; }
.editor section { display: flex; flex-direction: column; gap: 12px; }
.hardware, .row, h2, strong {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px;
}
.hardware { justify-content: space-between; }
.hardware > div:first-child { flex: 1 1 280px; }
.hardware p, .keyboard p { margin-top: 5px; }
h2 {
  margin: 0 auto 0 0;
  font: 550 18px var(--font-display);
}
p, small, .time {
  margin: 0;
  color: var(--text-secondary);
  font: 400 13px/1.4 var(--font-sans);
}
.dot { background: var(--text-muted); width: 8px; height: 8px; border-radius: 50%; }
.ready { background: var(--success); }
.busy { background: var(--warning); }
.track { height: 3px; background: var(--border); }
.track div { height: 100%; background: var(--accent); transform-origin: left; }
.controls strong { margin-right: auto; }
.axes { grid-template-columns: auto 1fr 84px; gap: 10px 14px; }
.axes label { color: var(--text-secondary); }
.points {
  flex: 1 0 104px;
  max-height: 158px;
  overflow-y: auto;
}
.point {
  width: 100%;
  padding: 6px 12px;
  border: none;
  border-radius: 10px;
  background: transparent;
  color: var(--text-secondary);
  font: inherit;
  display: grid;
  align-items: center;
  grid-template-columns: 32px repeat(3, 1fr);
  cursor: pointer;
}
.point:focus-visible { outline: 2px solid var(--accent); outline-offset: -2px; }
.point:hover { background: var(--bg-elevated); }
.point[aria-pressed=true] { background: var(--accent-soft); color: var(--accent); }
.point b {
  display: grid;
  place-items: center;
  width: 24px;
  height: 24px;
  border-radius: 50%;
  background: var(--bg-hover);
  font-size: 12px;
}
.point[aria-pressed=true] b { background: var(--accent); color: var(--md-on-primary); }
.keyboard .n-select { width: 154px; }
@container (max-width: 770px) {
  .editor { grid-template-columns: minmax(0, 1fr); }
  .library { display: flex; flex-wrap: wrap; }
  .library > .n-select, .library > .n-input { flex: 1 0 50%; }
}
</style>
