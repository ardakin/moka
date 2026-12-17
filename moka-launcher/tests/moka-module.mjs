// Loads a src/moka/*.ts module for tests: transpiled to ESM, imported from a temp file.
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'
import ts from 'typescript'

const dir = mkdtempSync(join(tmpdir(), 'moka-test-'))

export async function load(name) {
  const source = readFileSync(new URL(`../src/moka/${name}.ts`, import.meta.url), 'utf8')
  const js = ts.transpileModule(source, {
    compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.ESNext },
  }).outputText
  const file = join(dir, `${name}.mjs`)
  writeFileSync(file, js)
  return import(pathToFileURL(file).href)
}

export const schema = JSON.parse(readFileSync(new URL('../src/settings-schema.json', import.meta.url), 'utf8'))
