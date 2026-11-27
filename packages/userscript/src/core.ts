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

/**
 * Source/destination rects that crop the 500x1850 character canvas into the 500x1000 image
 * the game shows on screen. Mirrors DrawCharacter (Scripts/Drawing.js) with Zoom=1, X=Y=0.
 */
export function cropRect(heightRatio: number, xOffset: number, yOffset: number, cutOff: boolean) {
  const CanvasUpperOverflow = 700;
  const dy = cutOff ? 0 : yOffset;
  return {
    sx: 0,
    sy: CanvasUpperOverflow + (cutOff ? -yOffset / heightRatio : 0),
    sw: 500,
    sh: 1000 / heightRatio + (cutOff ? 0 : -yOffset / heightRatio),
    dx: xOffset,
    dy,
    dw: 500 * heightRatio,
    dh: 1000 - dy,
  };
}
