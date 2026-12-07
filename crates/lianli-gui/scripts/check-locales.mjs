import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";
import ts from "typescript";

const require = createRequire(import.meta.url);
const { baseCompile } = require(require.resolve("@intlify/message-compiler", { paths: [require.resolve("vue-i18n")] }));

require.extensions[".ts"] = (module, filename) => {
  const source = readFileSync(filename, "utf8");
  module._compile(ts.transpileModule(source, { compilerOptions: { module: ts.ModuleKind.CommonJS } }).outputText, filename);
};

const localesDir = new URL("../src/i18n/locales/", import.meta.url);
const load = (locale) => flatten(require(fileURLToPath(new URL(`${locale}/index.ts`, localesDir))).default);

function flatten(value, prefix = "", result = {}) {
  for (const [key, entry] of Object.entries(value)) {
    const name = prefix ? `${prefix}.${key}` : key;
    if (typeof entry === "string") result[name] = entry;
    else flatten(entry, name, result);
  }
  return result;
}

const placeholders = (message) => [...message.matchAll(/\{\s*([A-Za-z_]\w*)\s*\}/g)].map((match) => match[1]).sort();

const english = load("en");
const locales = readdirSync(localesDir, { withFileTypes: true })
  .filter((entry) => entry.isDirectory() && entry.name !== "en")
  .map((entry) => entry.name);
const problems = [];
for (const locale of ["en", ...locales]) {
  const messages = locale === "en" ? english : load(locale);
  if (locale !== "en") assert.deepEqual(Object.keys(messages).sort(), Object.keys(english).sort(), `${locale}: keys differ from en`);
  for (const [key, message] of Object.entries(messages)) {
    if (!message.trim()) problems.push(`${locale} ${key}: empty message`);
    baseCompile(message, { onError: (error) => problems.push(`${locale} ${key}: ${error.message}`) });
    if (locale !== "en" && placeholders(message).join() !== placeholders(english[key]).join()) {
      problems.push(`${locale} ${key}: placeholders differ from en`);
    }
  }
}
assert.deepEqual(problems, []);
