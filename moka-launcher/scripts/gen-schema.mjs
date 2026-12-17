// Moka: builds settings-schema.json from LMB's launch.ps1 option table ($spec) and
// settings-template.ini, so the launcher's pages follow the engine's own lists.
// Usage: node scripts/gen-schema.mjs <launch.ps1> <settings-template.ini> <overrides.json> <out.json>
import { readFileSync, writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

const SPEC_LINE = /^\s+([a-z0-9_]+)\s*=\s*@\(\s*'((?:[^']|'')*)'\s*,\s*'((?:[^']|'')*)'\s*,\s*'((?:[^']|'')*)'\s*\)/

const unquote = text => text.replaceAll("''", "'")

// Simple alternations like ^(off|on)$ become a value list; anything else keeps only the pattern.
function choices(pattern) {
  const m = /^\^\(([a-z0-9 .%_-]+(?:\|[a-z0-9 .%_-]+)*)\)\$$/i.exec(pattern)
  return m ? m[1].split('|') : null
}

export function parseSpec(text) {
  const lines = text.split(/\r?\n/)
  const start = lines.findIndex(line => /^\$spec = \[ordered\]@\{/.test(line))
  if (start < 0) throw new Error('launch.ps1: no $spec table')
  const entries = []
  for (const line of lines.slice(start + 1)) {
    if (/^\}/.test(line)) break
    const m = SPEC_LINE.exec(line)
    if (!m) continue
    const [, key, def, pattern, description] = m
    const pat = unquote(pattern)
    entries.push({
      key,
      file: 'options',
      default: unquote(def),
      pattern: pat,
      values: choices(pat),
      live: false,
      help: { en: unquote(description) },
    })
  }
  return entries
}

export function parseTemplate(text) {
  const entries = []
  let section = null
  let comments = []
  for (const raw of text.split(/\r?\n/)) {
    const line = raw.trim()
    const head = /^\[([^\]]+)\]$/.exec(line)
    if (head) {
      section = head[1]
      comments = []
      continue
    }
    if (line.startsWith(';')) {
      comments.push(line.replace(/^;\s?/, ''))
      continue
    }
    const kv = /^([a-z0-9_]+)\s*=\s*(.*)$/.exec(line)
    if (kv) {
      const valuesLine = comments.find(c => c.startsWith('Values:')) ?? ''
      // The list ends at the first ". " that starts a sentence; "1.5" stays whole.
      const listText = valuesLine.replace(/^Values:\s*/, '').split(/\.\s+(?=[A-Z])/)[0].replace(/\.$/, '')
      const items = listText.split(',').map(v => v.trim()).filter(Boolean)
      const span = items.map(v => /^(-?[0-9.]+) to (-?[0-9.]+)$/.exec(v)).find(Boolean)
      const free = items.some(v => /^an? /.test(v)) // "a folder's path": any text
      entries.push({
        key: kv[1],
        file: 'settings',
        section,
        default: kv[2],
        pattern: null,
        values: items.length && !span && !free ? items : null,
        range: span ? [Number(span[1]), Number(span[2])] : null,
        live: /Takes effect at once/.test(valuesLine),
        help: { en: comments.find(c => !c.startsWith('Values:')) ?? '' },
      })
    }
    if (!line) comments = []
  }
  return entries
}

export function buildSchema(spec, template, overrides) {
  return [...spec, ...template].map(entry => {
    const o = overrides[entry.key] ?? {}
    return {
      ...entry,
      page: o.page ?? 'advanced',
      live: o.live ?? entry.live,
      help: { ...entry.help, ...(o.help ?? {}) },
    }
  })
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [specPath, templatePath, overridesPath, outPath] = process.argv.slice(2)
  if (!outPath) {
    console.error('usage: gen-schema.mjs <launch.ps1> <settings-template.ini> <overrides.json> <out.json>')
    process.exit(2)
  }
  const schema = buildSchema(
    parseSpec(readFileSync(specPath, 'utf8')),
    parseTemplate(readFileSync(templatePath, 'utf8')),
    JSON.parse(readFileSync(overridesPath, 'utf8')),
  )
  writeFileSync(outPath, JSON.stringify(schema, null, 2) + '\n')
  console.log(`${schema.length} settings written to ${outPath}`)
}
