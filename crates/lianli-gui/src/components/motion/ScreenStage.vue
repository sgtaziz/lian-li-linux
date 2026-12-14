<script setup lang="ts">
import { computed, useId } from "vue";
import { MoveVertical, RotateCw } from "lucide-vue-next";

const props = defineProps<{
  angle: number;
  height: number;
  steps: { angle: number; height: number; hold_ms: number }[];
  active: number;
}>();

const id = useId();
const panel = computed(() => {
  // Two flats meet a rounded bend. The middle point is the intersection
  // of their tangents, used as the control point for the curved surface.
  const section = [[-105, -56], [-7, 42], [22, 71], [51, 42], [105, -12]];
  const yaw = (props.angle - 18.5) * Math.PI / 180;
  const sin = Math.sin(yaw);
  const cos = Math.cos(yaw);
  const project = (index: number, y: number) => {
    const [x, z] = section[index];
    const depth = x * sin + z * cos - 54;
    const scale = 860 / (860 - depth * 0.986 + y * 0.165);
    return [scale * (x * cos - z * sin), scale * (y * 0.986 + depth * 0.165)];
  };
  const edge = (y: number, reverse = false) => {
    const points = section.map((_, i) => project(i, y));
    if (reverse) points.reverse();
    const [a, b, c, d, e] = points;
    return `${a} L${b} Q${c} ${d} L${e}`;
  };
  const waves = Array.from({ length: 8 }, (_, i) =>
    `M${project(0, 8 + i * 4)} C${project(0, -36 + i * 3)} ${project(1, 62 - i * 6)} ${project(1, 15 - i * 2)}
     Q${project(2, -34 - i)} ${project(3, -22 + i * 3)} T${project(4, 9 + i * 3)}`,
  );
  return {
    outline: `M${edge(-62)} L${edge(62, true)} Z`,
    glint: project(2, 0)[0],
    waves,
  };
});

const points = computed(() => props.steps.map(step => ({
  x: 28 + step.angle * 84 / 45,
  y: 84 - step.height * 0.68,
})));
const path = computed(() => points.value.map(p => `${p.x},${p.y}`).join(" "));
const selected = computed(() => points.value[props.active]);
</script>

<template>
  <div class="stage">
    <svg class="device" viewBox="-129 -122 258 244" aria-hidden="true">
      <defs>
        <linearGradient :id="id + '-metal'">
          <stop stop-color="#424956" />
          <stop offset=".12" stop-color="#9ca8b9" />
          <stop offset=".36" stop-color="#505b6b" />
          <stop offset=".8" stop-color="#222934" />
          <stop offset="1" stop-color="#748092" />
        </linearGradient>
        <linearGradient :id="id + '-glass'" gradientUnits="userSpaceOnUse" :x1="panel.glint - 145" :x2="panel.glint + 75">
          <stop stop-color="#111924" />
          <stop offset=".51" stop-color="#070b13" />
          <stop offset=".65" stop-color="#283140" />
          <stop offset=".74" stop-color="#101622" />
          <stop offset="1" stop-color="#03070c" />
        </linearGradient>
      </defs>
      <g fill="none" stroke-linecap="round">
        <path d="M-22 -20 V-64 Q-22 -109 38 -109 H125 M17 -18 V-56 Q17 -84 58 -84 H125" stroke="#080c13" stroke-width="16" />
        <path d="M-22 -20 V-64 Q-22 -109 38 -109 H125 M17 -18 V-56 Q17 -84 58 -84 H125" stroke="#26303d" stroke-width="12" stroke-dasharray="1 2.5" />
      </g>
      <g :fill="`url(#${id}-metal)`" stroke="#131924">
        <rect x="-62" y="-61" width="124" height="124" rx="24" />
        <rect x="-57" y="-56" width="114" height="114" rx="20" fill="#151e2a" />
        <rect x="-36" y="-52" width="72" height="104" rx="14" />
      </g>
      <ellipse cy="107" rx="91" ry="8" fill="#000" opacity=".17" />
      <g :transform="`translate(0 ${17 - height * .5})`" stroke-linejoin="round">
        <path :d="panel.outline" transform="translate(0 -3)" :stroke="`url(#${id}-metal)`" stroke-width="14" />
        <path :d="panel.outline" fill="#050811" stroke="#121925" stroke-width="12" />
        <path :d="panel.outline" fill="none" stroke="var(--accent)" stroke-width="6" />
        <path :d="panel.outline" :fill="`url(#${id}-glass)`" stroke="#11161e" stroke-width="3" />
        <g fill="none" stroke="var(--accent)">
          <path :d="panel.waves[3]" stroke-width="18" opacity=".09" />
          <path v-for="(wave, i) in panel.waves" :key="i" :d="wave" :opacity="1 - i * .1" stroke-width="1.4" />
        </g>
      </g>
    </svg>
    <div class="telemetry">
      <div class="value"><RotateCw :size="18" aria-hidden="true" />{{ Math.round(angle) }}°</div>
      <div class="value"><MoveVertical :size="18" aria-hidden="true" />{{ Math.round(height) }}%</div>
      <svg class="plot" viewBox="0 0 126 110" aria-hidden="true">
        <path d="M28 16H112V84H28Z M70 16V84 M28 50H112" fill="none" stroke="var(--border)" />
        <polyline :points="path" fill="none" stroke="var(--accent)" stroke-width="2" stroke-linejoin="round" />
        <circle v-for="(point, i) in points" :key="i" :cx="point.x" :cy="point.y" r="3.5" fill="var(--text-primary)" stroke="var(--bg-base)" />
        <g v-if="selected" :transform="`translate(${selected.x} ${selected.y})`">
          <circle r="11" fill="var(--accent)" stroke="var(--bg-base)" stroke-width="2" />
          <text y="4" fill="var(--md-on-primary)" font-weight="700">{{ active + 1 }}</text>
        </g>
        <text x="28" y="106">0°</text>
        <text x="112" y="106">45°</text>
        <text transform="translate(12 24) rotate(-90)">100%</text>
        <text transform="translate(12 80) rotate(-90)">0%</text>
      </svg>
    </div>
  </div>
</template>

<style scoped>
.stage {
  display: grid;
  grid-template-columns: minmax(0, 1fr) clamp(108px, 30%, 146px);
  align-items: center;
  padding: var(--space-2);
  background: radial-gradient(ellipse at 35% 50%, var(--accent-soft), transparent 62%), var(--bg-base);
  border: 1px solid var(--border);
  border-radius: var(--radius-lg);
}
.device {
  width: 100%;
  height: 244px;
}
.telemetry {
  display: grid;
  gap: var(--space-2);
}
.value {
  display: flex;
  align-items: center;
  gap: var(--space-3);
  padding-left: var(--space-3);
  font: 600 var(--font-size-2xl) var(--font-display);
  font-variant-numeric: tabular-nums;
}
.value svg {
  color: var(--accent);
}
.plot {
  width: 100%;
  text-anchor: middle;
  font-size: 12px;
  fill: var(--text-secondary);
}
</style>
