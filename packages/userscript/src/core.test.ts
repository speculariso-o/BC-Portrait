import { expect, test } from "vitest";
import { cropRect, normalizeUrl } from "./core";

test("normalizeUrl", () => {
  expect(normalizeUrl("127.0.0.1:47321")).toBe("ws://127.0.0.1:47321/");
  expect(normalizeUrl("  wss://example.com:1/x ")).toBe("wss://example.com:1/x");
  expect(normalizeUrl("http://127.0.0.1:47321")).toBeNull();
  expect(normalizeUrl("")).toBeNull();
  expect(normalizeUrl("ws://")).toBeNull();
});

test("cropRect: normal height is the 1000px body area", () => {
  expect(cropRect(1, 0, 0, true)).toEqual({ sx: 0, sy: 700, sw: 500, sh: 1000, dx: 0, dy: 0, dw: 500, dh: 1000 });
});

test("cropRect: shrunk and lowered character", () => {
  // hr 0.8, pushed down by 100 → source starts 125px higher in the canvas, drawn 400 wide
  expect(cropRect(0.8, 50, 100, true)).toEqual({ sx: 0, sy: 575, sw: 500, sh: 1250, dx: 50, dy: 0, dw: 400, dh: 1000 });
});

test("cropRect: raised character outside chat keeps the overflow above", () => {
  expect(cropRect(1, 0, -200, false)).toEqual({ sx: 0, sy: 700, sw: 500, sh: 1200, dx: 0, dy: -200, dw: 500, dh: 1200 });
});

test("cropRect: widened canvas (Echo's 1000px) crops the centered 500px", () => {
  expect(cropRect(1, 0, 0, true, 1000)).toEqual({ sx: 250, sy: 700, sw: 500, sh: 1000, dx: 0, dy: 0, dw: 500, dh: 1000 });
});
