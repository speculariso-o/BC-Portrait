import { readFileSync } from "node:fs";
import { createContext, runInContext } from "node:vm";
import { expect, test } from "vitest";

// Runs the built bundle against minimal BC stubs, catching startup crashes
// (e.g. bundler interop) that the unit tests on core.ts can't see.
test("bundle registers the mod, its hook and the /portrait command", () => {
  const mods: string[] = [];
  const hooks: string[] = [];
  const commands: string[] = [];
  const page: Record<string, unknown> = {
    URL,
    addEventListener() {},
    localStorage: { getItem: () => null, setItem() {} },
    document: { createElement: () => ({ getContext: () => ({}) }) },
    WebSocket: class {},
    CommandCombine: (c: ICommand) => commands.push(c.Tag),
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
});
