import { cropRect, normalizeUrl, parseFps, TICKER_SRC } from "./core";

declare const __VERSION__: string;

const STORAGE_KEY = "bc-portrait.url";
const FPS_KEY = "bc-portrait.fps";
const DEFAULT_URL = "ws://127.0.0.1:47321/";

let url = normalizeUrl(localStorage.getItem(STORAGE_KEY) ?? "") ?? DEFAULT_URL;
let fps = parseFps(localStorage.getItem(FPS_KEY) ?? "") ?? 5;
let ws: WebSocket | undefined;
let lastFrame = "";
let dirty = false;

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

// Runs at `fps`. Sends the portrait if the game rebuilt it since the last tick.
function tick() {
  if (ws?.readyState !== WebSocket.OPEN || typeof Player === "undefined" || !Player.Canvas) return;
  // A hidden tab stops the game's drawing, so its animations stop rebuilding the canvas.
  // Draw the player off-screen to keep them going.
  if (document.hidden && !ScreenIsLoading) {
    const n = DrawLastCharacters.length;
    DrawCharacter(Player, -1e4, -1e4, 1);
    DrawLastCharacters.length = n; // nothing resets it while hidden
  }
  if (!dirty) return;
  dirty = false;
  const frame = capture(Player.Canvas);
  if (frame !== lastFrame) ws.send((lastFrame = frame));
}

// Hidden tabs throttle page timers to 1/s or less; timers in a worker keep their rate.
const ticker = new Worker(URL.createObjectURL(new Blob([TICKER_SRC], { type: "text/javascript" })));
ticker.onmessage = tick;
ticker.postMessage(1000 / fps);

// The app shows only the tab the player focused last (several accounts may be open):
// claim the overlay on focus and resend this tab's portrait.
function claim() {
  if (ws?.readyState !== WebSocket.OPEN) return;
  if (document.hasFocus()) ws.send("focus");
  lastFrame = "";
  dirty = true;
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
  if (args[0] === Player) dirty = true;
  return result;
});

const STATES = ["連線中", "已連線", "關閉中", "未連線"];

function setUrl(next: string) {
  if (next === url) return;
  localStorage.setItem(STORAGE_KEY, (url = next));
  ws?.close(); // onclose reconnects to the new url
}

function setFps(next: number) {
  localStorage.setItem(FPS_KEY, String((fps = next)));
  ticker.postMessage(1000 / fps);
}

CommandCombine({
  Tag: "portrait",
  Description: "[host:port | fps 1-30]: 顯示或設定 BC Portrait app 的位址或每秒張數",
  Action(arg) {
    const [cmd, value] = arg.trim().split(/\s+/);
    if (cmd === "fps") {
      if (value) {
        const next = parseFps(value);
        if (!next) return ChatRoomSendLocal(`BC Portrait: 無效的 fps "${value}"，可用 1-30`);
        setFps(next);
      }
    } else if (cmd) {
      const next = normalizeUrl(arg);
      if (!next) return ChatRoomSendLocal(`BC Portrait: 無效的位址 "${arg}"，例如 127.0.0.1:47321`);
      setUrl(next);
    }
    ChatRoomSendLocal(`BC Portrait: ${url} (${STATES[ws?.readyState ?? 3]})，${fps} fps`);
  },
});

// Preferences → Extensions → BC Portrait. Values apply when leaving the page.
const URL_INPUT = "bc-portrait-url";
const FPS_INPUT = "bc-portrait-fps";
let settingsError = "";

PreferenceRegisterExtensionSetting({
  Identifier: "BCPortrait",
  ButtonText: "BC Portrait",
  Image: "Icons/Camera.png",
  load() {
    settingsError = "";
    ElementCreateInput(URL_INPUT, "text", url, 200);
    ElementCreateInput(FPS_INPUT, "number", String(fps), 2);
  },
  run() {
    DrawCharacter(Player, 50, 50, 0.9);
    DrawButton(1815, 75, 90, 90, "", "White", "Icons/Exit.png");
    MainCanvas.textAlign = "left";
    DrawText("BC Portrait", 500, 125, "Black", "Gray");
    DrawText("App 位址", 500, 250, "Black", "Gray");
    DrawText("每秒張數 (1-30)", 500, 350, "Black", "Gray");
    DrawText(`狀態：${STATES[ws?.readyState ?? 3]}`, 500, 450, "Black", "Gray");
    if (settingsError) DrawText(settingsError, 500, 550, "Red", "Black");
    MainCanvas.textAlign = "center";
    ElementPosition(URL_INPUT, 1250, 250, 600);
    ElementPosition(FPS_INPUT, 1250, 350, 600);
  },
  click() {
    if (MouseIn(1815, 75, 90, 90)) PreferenceSubscreenExit();
  },
  exit() {
    const nextUrl = normalizeUrl(ElementValue(URL_INPUT));
    const nextFps = parseFps(ElementValue(FPS_INPUT));
    if (!nextUrl) settingsError = "無效的位址，例如 127.0.0.1:47321";
    else if (!nextFps) settingsError = "無效的每秒張數，可用 1-30";
    else {
      setUrl(nextUrl);
      setFps(nextFps);
      return true;
    }
    return false; // stay on the page until the input is fixed
  },
  unload() {
    ElementRemove(URL_INPUT);
    ElementRemove(FPS_INPUT);
  },
});

connect();
