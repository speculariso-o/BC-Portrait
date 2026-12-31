import { afterEach, expect, test, vi } from "vitest";
import { t } from "./i18n";

afterEach(() => vi.unstubAllGlobals());

test.each([
  ["EN", "App address"],
  ["TW", "App 位址"],
  ["CN", "应用地址"],
  ["FR", "Adresse de l'app"],
  ["RU", "Адрес приложения"],
  ["DE", "App address"], // unsupported → English
])("follows the game language %s", (lang, address) => {
  vi.stubGlobal("TranslationLanguage", lang);
  expect(t().address).toBe(address);
  expect(t().states).toHaveLength(4);
});
