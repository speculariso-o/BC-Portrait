import { readFileSync } from "node:fs";
import { createContext, runInContext } from "node:vm";
import { expect, test } from "vitest";
import { TICKER_SRC } from "./core";

// Runs the built bundle against minimal BC stubs, catching startup crashes
// (e.g. bundler interop) that the unit tests on core.ts can't see.
test("bundle registers the mod, its hook, the /portrait command and the settings page", () => {
  const mods: string[] = [];
  const settings: string[] = [];
  const hooks: string[] = [];
  const commands: string[] = [];
  const intervals: number[] = [];
  const page: Record<string, unknown> = {
    URL,
    Blob,
    Worker: class {
      postMessage = (ms: number) => intervals.push(ms);
    },
    addEventListener() {},
    localStorage: { getItem: () => null, setItem() {} },
    document: { createElement: () => ({ getContext: () => ({}) }) },
    WebSocket: class {},
    CommandCombine: (c: ICommand) => commands.push(c.Tag),
    PreferenceRegisterExtensionSetting: (s: PreferenceExtensionsSettingItem) => settings.push(s.Identifier),
    bcModSdk: {
      registerMod: (info: { name: string }) => {
        mods.push(info.name);
        return { hookFunction: (name: string) => hooks.push(name) };
      },
    },
  };
  page.window = page;
  runInContext(readFileSync(new URL("../dist/bc-portrait.js", import.meta.url), "utf8"), createContext(page));
  expect(mods).toEqual(["BCPortrait"]);
  expect(hooks).toEqual(["CharacterAppearanceBuildCanvas"]);
  expect(commands).toEqual(["portrait"]);
  expect(settings).toEqual(["BCPortrait"]);
  expect(intervals).toEqual([200]); // default 5 fps
});

test("ticker worker restarts its interval with each posted rate", () => {
  const set: number[] = [];
  const cleared: unknown[] = [];
  const worker: Record<string, any> = {
    setInterval: (_: unknown, ms: number) => set.push(ms), // returns the timer id 1, 2, ...
    clearInterval: (t: unknown) => cleared.push(t),
  };
  runInContext(TICKER_SRC, createContext(worker));
  worker.onmessage({ data: 200 });
  worker.onmessage({ data: 100 });
  expect(set).toEqual([200, 100]);
  expect(cleared).toEqual([undefined, 1]);
});
