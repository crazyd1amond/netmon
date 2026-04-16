const WS_URL = "ws://127.0.0.1:17345";
const RECONNECT_MS = 5000;

let ws = null;
let lastHostname = "";

function connect() {
  if (ws && ws.readyState <= WebSocket.OPEN) return;

  ws = new WebSocket(WS_URL);

  ws.addEventListener("open", () => {
    console.log("[netmon] connected");
    ws.send(JSON.stringify({ type: "hello", client: "extension", version: "0.1.0" }));
  });

  ws.addEventListener("close", () => {
    console.log("[netmon] disconnected, retrying in", RECONNECT_MS, "ms");
    ws = null;
    setTimeout(connect, RECONNECT_MS);
  });

  ws.addEventListener("error", () => {
    ws.close();
  });
}

function sendVisit(hostname) {
  if (!ws || ws.readyState !== WebSocket.OPEN) return;
  if (hostname === lastHostname) return;
  lastHostname = hostname;
  ws.send(JSON.stringify({ type: "visit", hostname }));
}

function extractHostname(url) {
  try {
    const u = new URL(url);
    if (u.protocol === "http:" || u.protocol === "https:") {
      return u.hostname;
    }
  } catch {}
  return null;
}

chrome.tabs.onUpdated.addListener((_tabId, changeInfo, tab) => {
  if (changeInfo.status === "complete" && tab.active && tab.url) {
    const hostname = extractHostname(tab.url);
    if (hostname) sendVisit(hostname);
  }
});

chrome.tabs.onActivated.addListener(async (activeInfo) => {
  try {
    const tab = await chrome.tabs.get(activeInfo.tabId);
    if (tab.url) {
      const hostname = extractHostname(tab.url);
      if (hostname) sendVisit(hostname);
    }
  } catch {}
});

connect();
