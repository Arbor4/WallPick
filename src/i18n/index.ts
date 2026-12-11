import { enUS } from "./locales/enUS";
import { zhCN, type TranslationDict } from "./locales/zhCN";

export const LOCALES: Record<string, { label: string; dict: TranslationDict }> = {
  "zh-CN": { label: "简体中文", dict: zhCN },
  "en-US": { label: "English", dict: enUS },
};

export type LocaleCode = keyof typeof LOCALES;

export function getDict(lang: string): TranslationDict {
  return LOCALES[lang]?.dict ?? zhCN;
}

export function formatMsg(
  template: string,
  vars: Record<string, string | number>,
): string {
  return Object.entries(vars).reduce(
    (acc, [k, v]) => acc.replaceAll(`{${k}}`, String(v)),
    template,
  );
}
