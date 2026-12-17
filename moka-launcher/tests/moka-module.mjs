// Loads a src/moka/*.ts module for tests: every src/moka module is transpiled to ESM in a temp
// folder (relative imports pointed at the .mjs copies), then the asked-for one is imported.
import { mkdirSync, mkdtempSync, readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join, relative } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import ts from 'typescript'

const root = fileURLToPath(new URL('../src/moka/', import.meta.url))
const dir = mkdtempSync(join(tmpdir(), 'moka-test-'))

function sources(folder) {
  return readdirSync(folder, { withFileTypes: true }).flatMap(d =>
    d.isDirectory() ? sources(join(folder, d.name)) : d.name.endsWith('.ts') ? [join(folder, d.name)] : [],
  )
}

for (const file of sources(root)) {
  const js = ts.transpileModule(readFileSync(file, 'utf8'), {
    compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.ESNext },
  }).outputText.replace(/(from\s+['"])(\.{1,2}\/[^'"]+)(['"])/g, '$1$2.mjs$3')
  const out = join(dir, relative(root, file)).replace(/\.ts$/, '.mjs')
  mkdirSync(dirname(out), { recursive: true })
  writeFileSync(out, js)
}

export async function load(name) {
  return import(pathToFileURL(join(dir, `${name}.mjs`)).href)
}

export const schema = JSON.parse(readFileSync(new URL('../src/settings-schema.json', import.meta.url), 'utf8'))
