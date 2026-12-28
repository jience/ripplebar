import GLib from 'gi://GLib';
import Gio from 'gi://Gio';

export const languages = {system: '跟随系统', 'zh-CN': '简体中文', en: 'English',
    'zh-TW': '繁體中文', ja: '日本語', ko: '한국어'};

export function resolveLanguage(lang, system = GLib.get_language_names()[0]) {
    if (lang !== 'system' && Object.hasOwn(languages, lang))
        return lang;
    if (/^zh/i.test(system))
        return /[-_](TW|HK|MO|Hant)/i.test(system) ? 'zh-TW' : 'zh-CN';
    return /^(ja|ko)/i.test(system) ? system.slice(0, 2).toLowerCase() : 'en';
}

const file = Gio.File.new_for_uri(import.meta.url).get_parent().get_child('strings.tsv');
const [columns, ...rows] = new TextDecoder().decode(file.load_contents(null)[1]).trimEnd().split('\n');
const catalog = new Map(rows.map(row => row.split('\t')).map(fields => [fields[0], fields]));
export function translator(language) {
    const column = columns.split('\t').indexOf(resolveLanguage(language));
    return key => catalog.get(key)?.[column] ?? key;
}
