const en = {
  states: ["connecting", "connected", "closing", "disconnected"], // indexed by WebSocket.readyState
  command: "[host:port | fps 1-30]: show or set the BC Portrait app address or frames per second",
  badFps: "Invalid frames per second, use 1-30",
  badUrl: "Invalid address, example: 127.0.0.1:47321",
  address: "App address",
  fps: "Frames per second (1-30)",
  status: "Status: ",
};

type Messages = typeof en;

const zhTW: Messages = {
  states: ["連線中", "已連線", "關閉中", "未連線"],
  command: "[host:port | fps 1-30]: 顯示或設定 BC Portrait app 的位址或每秒張數",
  badFps: "無效的每秒張數，可用 1-30",
  badUrl: "無效的位址，例如 127.0.0.1:47321",
  address: "App 位址",
  fps: "每秒張數 (1-30)",
  status: "狀態：",
};

const zhCN: Messages = {
  states: ["连接中", "已连接", "关闭中", "未连接"],
  command: "[host:port | fps 1-30]: 显示或设置 BC Portrait 应用的地址或每秒帧数",
  badFps: "无效的每秒帧数，可用 1-30",
  badUrl: "无效的地址，例如 127.0.0.1:47321",
  address: "应用地址",
  fps: "每秒帧数 (1-30)",
  status: "状态：",
};

const fr: Messages = {
  states: ["connexion en cours", "connecté", "fermeture en cours", "déconnecté"],
  command: "[host:port | fps 1-30] : afficher ou définir l'adresse de l'app BC Portrait ou le nombre d'images par seconde",
  badFps: "Nombre d'images par seconde invalide, utilisez 1-30",
  badUrl: "Adresse invalide, exemple : 127.0.0.1:47321",
  address: "Adresse de l'app",
  fps: "Images par seconde (1-30)",
  status: "État : ",
};

const ru: Messages = {
  states: ["подключение", "подключено", "закрытие", "нет подключения"],
  command: "[host:port | fps 1-30]: показать или задать адрес приложения BC Portrait или частоту кадров",
  badFps: "Недопустимая частота кадров, используйте 1-30",
  badUrl: "Недопустимый адрес, пример: 127.0.0.1:47321",
  address: "Адрес приложения",
  fps: "Кадров в секунду (1-30)",
  status: "Состояние: ",
};

const MESSAGES: Partial<Record<string, Messages>> = { TW: zhTW, CN: zhCN, FR: fr, RU: ru };

/** Messages in the game's current language (it can change at runtime), English if we don't have it. */
export const t = (): Messages => MESSAGES[TranslationLanguage] ?? en;
