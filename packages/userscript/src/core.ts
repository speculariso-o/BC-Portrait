/** "host:port" or "ws(s)://host:port" → normalized ws URL, or null if not a ws/wss URL. */
export function normalizeUrl(input: string): string | null {
  const s = input.trim();
  if (!s) return null;
  try {
    const url = new URL(s.includes("://") ? s : `ws://${s}`);
    return url.protocol === "ws:" || url.protocol === "wss:" ? url.href : null;
  } catch {
    return null;
  }
}

/** Worker that posts every N ms, N being the last number posted to it. */
export const TICKER_SRC = "let t;onmessage=e=>{clearInterval(t);t=setInterval(()=>postMessage(0),e.data)}";

/** "/portrait fps" argument → frames per second, or null unless an integer 1–30. */
// ponytail: 30 caps the per-frame PNG encode on the game thread; raise it if that measures cheap
export function parseFps(input: string): number | null {
  const n = Number(input);
  return Number.isInteger(n) && n >= 1 && n <= 30 ? n : null;
}

/**
 * Source/destination rects that crop the character canvas into the 500x1000 image the game
 * shows on screen. Mirrors DrawCharacter (Scripts/Drawing.js) with Zoom=1, X=Y=0.
 * Some mods (e.g. Echo's clothing ext) widen the canvas and keep the character centered,
 * so the source is the middle 500px of whatever width the canvas has.
 */
export function cropRect(heightRatio: number, xOffset: number, yOffset: number, cutOff: boolean, canvasWidth = 500) {
  const CanvasUpperOverflow = 700;
  const dy = cutOff ? 0 : yOffset;
  return {
    sx: (canvasWidth - 500) / 2,
    sy: CanvasUpperOverflow + (cutOff ? -yOffset / heightRatio : 0),
    sw: 500,
    sh: 1000 / heightRatio + (cutOff ? 0 : -yOffset / heightRatio),
    dx: xOffset,
    dy,
    dw: 500 * heightRatio,
    dh: 1000 - dy,
  };
}
