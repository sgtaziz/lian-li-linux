const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const ts = require("typescript");
const { baseCompile } = require("@intlify/message-compiler");
const { createI18n } = require("vue-i18n");
const { createPinia, setActivePinia } = require("pinia");
const { nextTick } = require("vue");

function transpile(source) {
  return ts.transpileModule(source, {
    compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2021 },
  }).outputText;
}

require.extensions[".ts"] = (module, filename) => {
  module._compile(transpile(fs.readFileSync(filename, "utf8")), filename);
};

function flatten(value, prefix = "", result = {}) {
  for (const [key, entry] of Object.entries(value)) {
    const name = prefix ? `${prefix}.${key}` : key;
    if (typeof entry === "string") result[name] = entry;
    else flatten(entry, name, result);
  }
  return result;
}

async function main() {
  const en = require("../src/i18n/locales/en/index.ts").default;
  const es = require("../src/i18n/locales/es/index.ts").default;
  const english = flatten(en);
  const spanish = flatten(es);
  assert.deepEqual(Object.keys(spanish).sort(), Object.keys(english).sort());
  for (const [key, message] of Object.entries(spanish)) {
    assert.ok(message.trim(), `${key}: empty translation`);
    const params = (text) => [...text.matchAll(/\{([a-zA-Z_]\w*)\}/g)].map((match) => match[1]).sort();
    assert.deepEqual(params(message), params(english[key]), `${key}: interpolation changed`);
    baseCompile(message, { onError(error) { throw new Error(`${key}: ${error.message}`); } });
  }

  const localeSource = fs.readFileSync(path.join(__dirname, "../src/i18n/index.ts"), "utf8");
  assert.match(localeSource, /messages:\s*\{\s*en,\s*es,/);
  assert.match(localeSource, /SUPPORTED_LOCALES\s*=\s*\["en",\s*"es",\s*"zh-CN"\]/);
  const source = transpile(fs.readFileSync(path.join(__dirname, "../src/stores/language.ts"), "utf8"));
  const effects = [];
  for (const [system, saved, expected] of [
    ["es-MX", null, "es"], ["es-ES", null, "es"], ["es-419", null, "es"],
    ["ES_mx", null, "es"], ["en-US", "es", "es"], ["es-MX", "en", "en"],
    ["es-MX", "system", "es"], ["zh-CN", null, "zh-CN"],
    ["fr-FR", null, "en"], ["en-US", "invalid", "en"],
  ]) {
    const storage = new Map(saved ? [["lianli-linux.language", saved]] : []);
    const listeners = {};
    const document = { documentElement: { lang: "" } };
    const i18n = createI18n({ legacy: false, locale: "en", fallbackLocale: "en", messages: { en, es } });
    const context = {
      exports: {},
      require: (name) => name === "@/i18n"
        ? { i18n, SUPPORTED_LOCALES: ["en", "es", "zh-CN"] } : require(name),
      navigator: { languages: [system], language: system }, document,
      localStorage: { getItem: (key) => storage.get(key) ?? null, setItem: (key, value) => storage.set(key, value) },
      window: { addEventListener: (event, callback) => { listeners[event] = callback; } },
    };
    setActivePinia(createPinia());
    vm.runInNewContext(source, context);
    const store = context.exports.useLanguageStore();
    assert.equal(store.locale, expected, `${system}, saved=${saved}`);
    assert.equal(document.documentElement.lang, expected);
    store.set("es");
    await nextTick();
    assert.equal(storage.get("lianli-linux.language"), "es");
    assert.equal(i18n.global.locale.value, "es");
    assert.equal(i18n.global.t("nav.settings"), "Configuración");
    assert.equal(i18n.global.t("editor.browser.byAuthor", { author: "marvin" }), "por marvin");
    listeners.storage({ key: "lianli-linux.language", newValue: "en" });
    await nextTick();
    assert.equal(store.locale, "en");
    assert.equal(document.documentElement.lang, "en");
    effects.push(() => i18n.dispose());
  }
  effects.forEach((dispose) => dispose());
  console.log(`PASS: ${Object.keys(spanish).length} Spanish messages, matching keys/parameters, message syntax, 10 locale/preferences scenarios and cross-window changes`);
}

main().catch((error) => { console.error(error); process.exitCode = 1; });
