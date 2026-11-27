import { cropRect, normalizeUrl } from "./core";

declare const __VERSION__: string;

const STORAGE_KEY = "bc-portrait.url";
const DEFAULT_URL = "ws://127.0.0.1:47321/";

let url = normalizeUrl(localStorage.getItem(STORAGE_KEY) ?? "") ?? DEFAULT_URL;
let ws: WebSocket | undefined;
let lastFrame = "";
let timer = 0;

const out = document.createElement("canvas");
out.width = 500;
out.height = 1000;
const ctx = out.getContext("2d")!;

/** The player as drawn on screen, cropped to 500x1000. */
function capture(src: HTMLCanvasElement): string {
  const hr = Player.HeightRatio;
  const yOffset = CharacterAppearanceYOffset(Player, hr);
  const r = cropRect(hr, CharacterAppearanceXOffset(Player, hr), yOffset, yOffset >= 0 || ServerPlayerIsInChatRoom(), src.width);
  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.clearRect(0, 0, 500, 1000);
  if (CharacterAppearsInverted(Player)) ctx.setTransform(-1, 0, 0, -1, 500, 1000);
  ctx.drawImage(src, r.sx, r.sy, r.sw, r.sh, r.dx, r.dy, r.dw, r.dh);
  return out.toDataURL("image/png");
}

function send() {
  timer = 0;
  const src = typeof Player === "undefined" ? null : Player.Canvas;
  if (ws?.readyState !== WebSocket.OPEN || !src) return;
  const frame = capture(src);
  if (frame !== lastFrame) ws.send((lastFrame = frame));
}

// ponytail: ≤5 fps trailing throttle; lower the interval if animated items feel choppy
function schedule() {
  timer ||= window.setTimeout(send, 200);
}

// The app shows only the tab the player focused last (several accounts may be open):
// claim the overlay on focus and resend this tab's portrait.
function claim() {
  if (ws?.readyState !== WebSocket.OPEN) return;
  if (document.hasFocus()) ws.send("focus");
  lastFrame = "";
  schedule();
}

function connect() {
  ws = new WebSocket(url);
  ws.onopen = claim;
  ws.onclose = () => setTimeout(connect, 3000);
}

addEventListener("focus", claim);

const mod = bcModSdk.registerMod({
  name: "BCPortrait",
  fullName: "BC Portrait",
  version: __VERSION__,
});

mod.hookFunction("CharacterAppearanceBuildCanvas", 0, (args, next) => {
  const result = next(args);
  if (args[0] === Player) schedule();
  return result;
});

const STATES = ["連線中", "已連線", "關閉中", "未連線"];

CommandCombine({
  Tag: "portrait",
  Description: "[host:port]: 顯示或設定 BC Portrait app 的位址",
  Action(arg) {
    if (arg.trim()) {
      const next = normalizeUrl(arg);
      if (!next) return ChatRoomSendLocal(`BC Portrait: 無效的位址 "${arg}"，例如 127.0.0.1:47321`);
      localStorage.setItem(STORAGE_KEY, (url = next));
      ws?.close(); // onclose reconnects to the new url
    }
    ChatRoomSendLocal(`BC Portrait: ${url} (${STATES[ws?.readyState ?? 3]})`);
  },
});

connect();
