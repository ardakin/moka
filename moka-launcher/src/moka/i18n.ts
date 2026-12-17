// Moka launcher languages: the same set as VODKA's launcher. Every catalog is bundled (they are
// small), so switching language is instant and never waits on a load.
import en from './locales/en'
import tr from './locales/tr'
import ar from './locales/ar'
import zhCN from './locales/zh-CN'
import zhTW from './locales/zh-TW'
import es from './locales/es'
import ptBR from './locales/pt-BR'
import fr from './locales/fr'
import de from './locales/de'
import ru from './locales/ru'
import it from './locales/it'
import pl from './locales/pl'
import ja from './locales/ja'
import ko from './locales/ko'

export type Key = keyof typeof en
export type Messages = Record<Key, string>
export type Lang = 'en' | 'tr' | 'ar' | 'zh-CN' | 'zh-TW' | 'es' | 'pt-BR' | 'fr' | 'de' | 'ru' | 'it' | 'pl' | 'ja' | 'ko'

/** Shown in the picker in their own language, in VODKA's order. */
export const LANGS: { id: Lang; name: string }[] = [
  { id: 'en', name: 'English' },
  { id: 'ar', name: 'العربية' },
  { id: 'zh-CN', name: '简体中文' },
  { id: 'zh-TW', name: '繁體中文' },
  { id: 'es', name: 'Español' },
  { id: 'pt-BR', name: 'Português (Brasil)' },
  { id: 'fr', name: 'Français' },
  { id: 'de', name: 'Deutsch' },
  { id: 'ru', name: 'Русский' },
  { id: 'it', name: 'Italiano' },
  { id: 'pl', name: 'Polski' },
  { id: 'tr', name: 'Türkçe' },
  { id: 'ja', name: '日本語' },
  { id: 'ko', name: '한국어' },
]

const CATALOGS: Record<Lang, Messages> = {
  en, tr, ar, 'zh-CN': zhCN, 'zh-TW': zhTW, es, 'pt-BR': ptBR, fr, de, ru, it, pl, ja, ko,
}

export function catalog(lang: Lang): Messages {
  return CATALOGS[lang]
}

/** A message with {0}, {1} ... filled in. */
export function t(lang: Lang, key: Key, ...args: (string | number)[]): string {
  const text = CATALOGS[lang]?.[key] ?? en[key]
  return text.replace(/\{(\d)\}/g, (mark, n) => (args[Number(n)] === undefined ? mark : String(args[Number(n)])))
}

const isLang = (value: string | null): value is Lang => value !== null && Object.hasOwn(CATALOGS, value)

/** The first OS language Moka has, the way VODKA maps it (zh by script, pt to Brazilian). */
export function systemLang(tags: readonly string[]): Lang {
  for (const tag of tags) {
    try {
      const locale = new Intl.Locale(tag.replaceAll('_', '-'))
      const code = locale.language
      if (code === 'zh') return locale.maximize().script === 'Hant' ? 'zh-TW' : 'zh-CN'
      if (code === 'pt') return 'pt-BR'
      if (isLang(code)) return code
    } catch {
      // A malformed OS language tag: try the next one.
    }
  }
  return 'en'
}

/** The stored choice when it is a language; "auto", nothing or junk follow the system. */
export function pickLang(stored: string | null, tags: readonly string[]): Lang {
  return isLang(stored) ? stored : systemLang(tags)
}

export function dirOf(lang: Lang): 'rtl' | 'ltr' {
  return lang === 'ar' ? 'rtl' : 'ltr'
}

/** "a, b or c" in the language's own words. */
export function orList(lang: Lang, items: string[]): string {
  return new Intl.ListFormat(lang, { type: 'disjunction' }).format(items)
}
