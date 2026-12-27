<script setup lang="ts">
import { ref } from "vue";
import { useTranslate } from "@/i18n";
import type { Theme3dReadout } from "@/types";
import { BEND_EDGES, PANEL_SIZE, type PanelPosition } from "@/utils/theme3dPosition";

const props = defineProps<{
  preview: string;
  positions: PanelPosition[];
  readouts: Theme3dReadout[] | null;
  selected: number;
}>();
const emit = defineEmits<{ select: [index: number]; move: [index: number, position: PanelPosition] }>();

const t = useTranslate();
const stage = ref<HTMLElement | null>(null);
const drag = ref<{ index: number; pointer: number; from: PanelPosition; start: PanelPosition } | null>(null);

const pressedStage = ref(false);

const KEY_STEP = 10;
const KEY_MOVES: Record<string, PanelPosition> = {
  ArrowLeft: [-KEY_STEP, 0],
  ArrowRight: [KEY_STEP, 0],
  ArrowUp: [0, -KEY_STEP],
  ArrowDown: [0, KEY_STEP],
};

function panelPoint(event: MouseEvent): PanelPosition {
  const box = stage.value!.getBoundingClientRect();
  return [
    ((event.clientX - box.left) / box.width) * PANEL_SIZE[0],
    ((event.clientY - box.top) / box.height) * PANEL_SIZE[1],
  ];
}

// Some engines send the click that ends a drag to the stage instead of the dragged readout.
function onStageClick(event: MouseEvent) {
  if (pressedStage.value) placeSelected(event);
}

function placeSelected(event: MouseEvent) {
  const [x, y] = panelPoint(event);
  const readout = props.readouts?.[props.selected];
  const offset = readout
    ? [readout.anchor[0] - readout.size[0] / 2, readout.anchor[1] - readout.size[1] / 2]
    : [0, 0];
  emit("move", props.selected, [x + offset[0], y + offset[1]]);
}

function onPointerDown(event: PointerEvent, index: number) {
  if (event.button !== 0 || drag.value) return;
  (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
  drag.value = { index, pointer: event.pointerId, from: panelPoint(event), start: props.positions[index] };
  emit("select", index);
}

function onPointerMove(event: PointerEvent) {
  const current = drag.value;
  if (!current || current.pointer !== event.pointerId) return;
  const [x, y] = panelPoint(event);
  const next: PanelPosition = [current.start[0] + x - current.from[0], current.start[1] + y - current.from[1]];
  if (next[0] === current.start[0] && next[1] === current.start[1]) return;
  emit("move", current.index, next);
}

function endDrag(event: PointerEvent) {
  if (drag.value?.pointer === event.pointerId) drag.value = null;
}

function onKeydown(event: KeyboardEvent, index: number) {
  const move = KEY_MOVES[event.key];
  if (!move) return;
  event.preventDefault();
  const [x, y] = props.positions[index];
  emit("move", index, [x + move[0], y + move[1]]);
}

function percent(value: number, axis: 0 | 1): string {
  return `${(value / PANEL_SIZE[axis]) * 100}%`;
}

function placement(index: number) {
  const [x, y] = props.positions[index];
  const readout = props.readouts?.[index];
  if (!readout) return { left: percent(x, 0), top: percent(y, 1) };
  return {
    left: percent(x - readout.anchor[0], 0),
    top: percent(y - readout.anchor[1], 1),
    width: percent(readout.size[0], 0),
    height: percent(readout.size[1], 1),
  };
}
</script>

<template>
  <div class="position-picker">
    <div
      ref="stage"
      class="stage"
      @pointerdown="pressedStage = $event.target === stage"
      @click.self="onStageClick"
    >
      <img class="backdrop" :src="`data:image/jpeg;base64,${preview}`" alt="" draggable="false" />
      <span
        v-for="edge in BEND_EDGES"
        :key="edge"
        class="bend-edge"
        :style="{ left: percent(edge, 0) }"
        aria-hidden="true"
      />
      <button
        v-for="(_, index) in positions"
        :key="index"
        type="button"
        class="handle"
        :class="{
          marker: !readouts?.[index],
          active: positions.length > 1 && index === selected,
          dragging: drag?.index === index,
        }"
        :style="placement(index)"
        :aria-label="t('lcd.theme3d.slot', { n: index + 1 })"
        :aria-pressed="index === selected"
        @focus="emit('select', index)"
        @pointerdown="onPointerDown($event, index)"
        @pointermove="onPointerMove"
        @pointerup="endDrag"
        @pointercancel="endDrag"
        @lostpointercapture="endDrag"
        @keydown="onKeydown($event, index)"
      >
        <img
          v-if="readouts?.[index]"
          :src="`data:image/png;base64,${readouts[index].image_png_base64}`"
          alt=""
          draggable="false"
        />
        <template v-else>{{ index + 1 }}</template>
      </button>
    </div>
    <p class="muted hint">{{ t("lcd.theme3d.positionHint") }}</p>
  </div>
</template>

<style scoped>
.position-picker {
  display: flex;
  flex-direction: column;
  gap: 6px;
  max-width: 860px;
}
.stage {
  position: relative;
  aspect-ratio: 2288 / 1080;
  overflow: hidden;
  border-radius: 8px;
  background: #000;
  cursor: crosshair;
  user-select: none;
}
.stage img {
  display: block;
  width: 100%;
  height: 100%;
  pointer-events: none;
}
.backdrop {
  object-fit: cover;
}
.bend-edge {
  position: absolute;
  top: 0;
  bottom: 0;
  border-left: 1px dotted rgb(255 255 255 / 60%);
  pointer-events: none;
}
.handle {
  position: absolute;
  padding: 0;
  border: 0;
  border-radius: 4px;
  background: transparent;
  outline: 1px dashed transparent;
  outline-offset: 2px;
  cursor: grab;
  touch-action: none;
}
.handle:hover,
.handle.active {
  outline-color: rgb(255 255 255 / 60%);
}
.handle:focus-visible,
.handle.dragging {
  outline: 1px solid var(--md-primary);
}
.handle.dragging {
  cursor: grabbing;
}
.marker {
  width: 24px;
  height: 24px;
  transform: translate(-50%, -50%);
  border: 2px solid #fff;
  border-radius: 50%;
  background: rgb(0 0 0 / 65%);
  color: #fff;
  font-size: 12px;
  font-weight: 600;
}
.marker.active {
  background: var(--md-primary);
  color: var(--md-on-primary);
}
.hint {
  margin: 0;
  font-size: 12px;
}
</style>
