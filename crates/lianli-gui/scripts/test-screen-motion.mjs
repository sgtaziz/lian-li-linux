import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import ts from "typescript";

const source = await readFile(new URL("../src/utils/screenMotion.ts", import.meta.url), "utf8");
const js = ts.transpileModule(source, {
  compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.ES2022 },
}).outputText;
const { copyPreset, plan, sample, screenMotorId, shortcutDigit, validLibrary, validSteps } =
  await import(`data:text/javascript;base64,${Buffer.from(js).toString("base64")}`);

const motor = { family: "HydroShift2OledCurveLed", device_id: "curve-motor" };
const panel = { family: "HydroShift2OledCurveLcd", device_id: "curve-panel" };
const desktop = { family: "HydroShift2LcdDesktop", device_id: "desktop" };
assert.equal(screenMotorId(true, []), undefined);
assert.equal(screenMotorId(true, [panel, desktop, { family: "HydroShift2Lcd" }]), undefined);
assert.equal(screenMotorId(false, [motor]), undefined);
assert.equal(screenMotorId(true, [motor, { ...motor, device_id: "other" }]), undefined);
assert.equal(screenMotorId(true, [motor, panel]), motor.device_id);
assert.equal(screenMotorId(true, [desktop, motor]), motor.device_id);
assert.equal(screenMotorId(true, [motor]), motor.device_id);

const start = { angle: 0, height: 0 };
const end = { angle: 45, height: 100, hold_ms: 30000 };
const preset = { id: "a".repeat(32), name: "Sample", key: "1", steps: [end] };
assert.ok(validSteps(Array(16).fill(end)));
assert.ok(!validSteps(Array(17).fill(end)));
assert.ok(!validSteps([]));
assert.ok(!validSteps([null]));
for (const bad of [{ angle: -1 }, { angle: 46 }, { height: 101 }, { height: NaN },
  { hold_ms: "1" }, { hold_ms: 0.5 }, { hold_ms: 30001 }]) {
  assert.ok(!validSteps([end, { ...end, ...bad }]));
}
assert.ok(validLibrary([preset]));
const copy = copyPreset(preset);
copy.steps[0].height = 9;
assert.equal(end.height, 100);
const sibling = { ...preset, name: "Other", key: "2", id: "b".repeat(32) };
assert.ok(validLibrary([preset, sibling]));
for (const invalid of [{ id: preset.id }, { id: "../x" }, { name: "SAMPLE" }, { key: "1" }, { key: "12" }]) {
  assert.ok(!validLibrary([preset, { ...sibling, ...invalid }]));
}
const event = { ctrlKey: true, altKey: true, code: "Digit4", getModifierState: () => false };
assert.equal(shortcutDigit(event), "4");
for (const change of [{ altKey: false }, { repeat: true }, { isComposing: true }, { metaKey: true },
  { defaultPrevented: true }, { code: "ArrowRight" }, { getModifierState: () => true }]) {
  assert.equal(shortcutDigit({ ...event, ...change }), null);
}
const path = plan(start, [end, { ...end, hold_ms: 1000 }]);
const arrival = Math.ceil(1771 * 1000 / 270) + 500;
assert.equal(path.total, arrival + 31000);
assert.equal(sample(path, 1000).angle, 45);
assert.ok(sample(path, 1000).height < 20);
assert.equal(sample(path, arrival + 29999).index, 0);
assert.equal(sample(path, arrival + 30000).index, 1);
assert.deepEqual(sample(path, path.total), { index: 1, angle: 45, height: 100 });
assert.equal(plan(start, [{ ...start, hold_ms: 500 }]).total, 500);
console.log("Motion preset validation, shortcuts, independent axes, dwell timing and limits passed");
