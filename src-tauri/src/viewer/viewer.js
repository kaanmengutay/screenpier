/* Page that phones and tablets open: connects, shows the picture and its toolbar.
   It runs as is in the phone's browser, so there is no build step and no import. */

const el = (id) => document.getElementById(id);
const root = document.documentElement;
const video = document.querySelector("video");
const stage = el("stage");
const message = el("message");
const status = el("status");
const codeBox = el("code");
const retry = el("retry");
const info = el("info").querySelector("b");
const note = el("note");
const key = el("key");

// The page opens in the phone's language.
const turkish = navigator.language.toLowerCase().startsWith("tr");
const t = (tr, en) => (turkish ? tr : en);

// Private browsing can refuse storage.
const saved = (name) => {
  try {
    return localStorage.getItem(name) === "1";
  } catch {
    return false;
  }
};
const save = (name, on) => {
  try {
    localStorage.setItem(name, on ? "1" : "0");
  } catch {}
};

/* ---------- Connection ---------- */

let peer;
/** The shared window or screen is still open. */
let live = false;
let ended = false;
let rejected = false;
let disconnected = false;

function render() {
  show(live && video.videoWidth > 0);
  message.hidden = !stage.hidden;
  message.textContent = live
    ? t("Görüntü bekleniyor…", "Waiting for the picture…")
    : t("Paylaşılan pencere kapandı.", "The shared window was closed.");
}

// An approved device is not asked about again when it reconnects.
function deviceKey() {
  const fresh = () =>
    Array.from(crypto.getRandomValues(new Uint8Array(16)), (b) =>
      b.toString(16).padStart(2, "0"),
    ).join("");
  try {
    const key = localStorage.getItem("device") ?? fresh();
    localStorage.setItem("device", key);
    return key;
  } catch {
    return (window.sessionKey ??= fresh());
  }
}

async function offer(socket) {
  peer = new RTCPeerConnection();
  peer.addTransceiver("video", { direction: "recvonly" });
  peer.ontrack = (event) => {
    // Keep latency low.
    if ("jitterBufferTarget" in event.receiver) {
      event.receiver.jitterBufferTarget = 0;
    }
    video.srcObject = event.streams[0] ?? new MediaStream([event.track]);
    video.play().catch(() => {});
  };
  peer.onconnectionstatechange = () => {
    if (peer.connectionState === "failed") socket.close();
  };
  await peer.setLocalDescription(await peer.createOffer());
  socket.send(
    JSON.stringify({ type: "offer", sdp: peer.localDescription.sdp }),
  );
}

// Messages from the computer; the sender is src-tauri/src/viewer/mod.rs.
const handlers = new Map(Object.entries({
  waiting: (_, { code }) => {
    message.textContent = t("Bilgisayardan onay bekleniyor. Orada bu kodu görmelisin:", "Waiting for approval on the computer. You should see this code there:");
    codeBox.textContent = code;
  },
  approved: (socket) => offer(socket),
  rejected: () => {
    rejected = true;
  },
  disconnected: () => {
    disconnected = true;
  },
  answer: (_, { sdp }) => peer.setRemoteDescription({ type: "answer", sdp }),
  state: (_, data) => {
    live = data.live;
    render();
  },
  bar: (_, { style }) => {
    stage.dataset.bar = style;
    labels();
    place();
    open(!stage.classList.contains("locked"));
  },
  ended: () => {
    ended = true;
  },
}));

function connect() {
  const scheme = location.protocol === "https:" ? "wss" : "ws";
  const socket = new WebSocket(`${scheme}://${location.host}${location.pathname}/ws`);
  // Tablets often pretend to be computers; touch as the main input gives them away.
  const touch = navigator.maxTouchPoints > 1 && matchMedia("(pointer: coarse)").matches;
  socket.onopen = () =>
    socket.send(JSON.stringify({ type: "hello", device: deviceKey(), touch }));
  socket.onmessage = async (event) => {
    const data = JSON.parse(event.data);
    // The code is shown only while waiting for approval.
    codeBox.hidden = data.type !== "waiting";
    const handler = handlers.get(data.type);
    if (typeof handler === "function") await handler(socket, data);
  };
  socket.onclose = () => {
    peer?.close();
    show(false);
    codeBox.hidden = true;
    message.hidden = false;
    if (rejected) {
      message.textContent = t("Bilgisayar bu cihaza izin vermedi. Bilgisayarda engeli kaldır, sonra tekrar dene.", "The computer did not allow this device. Unblock it on the computer, then try again.");
      retry.hidden = false;
    } else if (disconnected) {
      message.textContent = t("Bağlantı bilgisayardan kesildi. Tekrar bağlanmak için bilgisayarda yeniden izin verilmesi gerekir.", "The computer disconnected this device. To connect again, it has to be allowed there again.");
      retry.hidden = false;
    } else if (ended) {
      message.textContent = t("Oturum sona erdi.", "The session has ended.");
    } else {
      message.textContent = t("Bağlantı koptu, yeniden deneniyor…", "Connection lost, trying again…");
      setTimeout(connect, 1500);
    }
  };
}

retry.onclick = () => {
  retry.hidden = true;
  rejected = false;
  disconnected = false;
  message.textContent = t("Bağlanıyor…", "Connecting…");
  connect();
};

/* ---------- Frame rate shown in the corner ---------- */

let decoded = 0;
setInterval(async () => {
  if (!peer || stage.hidden) {
    status.textContent = "";
    return;
  }
  for (const report of (await peer.getStats()).values()) {
    if (report.type === "inbound-rtp" && report.kind === "video") {
      status.textContent = `${report.framesDecoded - decoded} ${t("kare/sn", "fps")}`;
      decoded = report.framesDecoded;
    }
  }
}, 1000);

/* ---------- Picture and toolbar ---------- */

// On iPhone the page cannot go full screen; only the video's own player opens.
const enter = root.requestFullscreen ?? root.webkitRequestFullscreen;
const exitFullscreen = () =>
  (document.exitFullscreen ?? document.webkitExitFullscreen).call(document);
const fullscreen = () => document.fullscreenElement ?? document.webkitFullscreenElement;
let hideTimer;
let noted = false;

stage.dataset.bar = "a";
stage.classList.toggle("turned", saved("turned"));
stage.classList.toggle("fill", saved("fill"));

function labels() {
  const set = (id, text) => (el(id).querySelector("span").textContent = text);
  set("full", fullscreen() ? t("Çık", "Exit") : t("Tam ekran", "Full screen"));
  set("turn", t("Döndür", "Rotate"));
  set("fit", stage.classList.contains("fill") ? t("Sığdır", "Fit") : t("Doldur", "Fill"));
  set("lock", t("Kilitle", "Lock"));
  set("key", t("Kilidi aç", "Unlock"));
  el("hint").textContent = {
    a: t("Açmak için basılı tut", "Hold to unlock"),
    b: t("Açmak için yukarı kaydır", "Swipe up to unlock"),
    c: t("Ekran kilitli", "Screen locked"),
  }[stage.dataset.bar];
}

// If there is empty space at the sides, bar B moves to the side.
function place() {
  if (!video.videoWidth) return;
  const side = stage.clientWidth / stage.clientHeight > video.videoWidth / video.videoHeight;
  stage.classList.toggle("side", side);
  const picture = (stage.clientWidth * video.videoHeight) / video.videoWidth;
  const under = Math.min((stage.clientHeight + picture) / 2 + 12, stage.clientHeight - 80);
  stage.style.setProperty("--under", `${under}px`);
  info.textContent = `${video.videoWidth} × ${video.videoHeight}`;
}

// An open bar or lock button closes after 5 seconds without a touch.
function open(on) {
  clearTimeout(hideTimer);
  const locked = stage.classList.contains("locked");
  stage.classList.toggle("open", on && !locked);
  stage.classList.toggle("peek", on && locked);
  if (on) hideTimer = setTimeout(() => open(false), 5000);
}

// When the picture goes away the bar goes too; the phone must not stay stuck in
// full screen and orientation lock.
function leave() {
  try {
    screen.orientation?.unlock?.();
  } catch {}
  if (fullscreen()) exitFullscreen();
}

function show(on) {
  if (stage.hidden === !on) return;
  stage.hidden = !on;
  note.classList.remove("on");
  if (!on) return leave();
  place();
  open(!stage.classList.contains("locked"));
}

// Rotates the phone's screen. Browsers allow this only in full screen and not on
// every device (iPhone); if it fails, the picture itself is rotated.
async function rotate() {
  if (screen.orientation?.lock && enter) {
    try {
      if (!fullscreen()) await enter.call(root);
      const next = screen.orientation.type.startsWith("portrait") ? "landscape" : "portrait";
      await screen.orientation.lock(next);
      stage.classList.remove("turned");
      save("turned", false);
      place();
      labels();
      return;
    } catch {}
  }
  save("turned", stage.classList.toggle("turned"));
  place();
  labels();
}

stage.addEventListener("click", (event) => {
  if (note.classList.contains("on") || performance.now() - unlockedAt < 600) return;
  const button = event.target.closest("button");
  const locked = stage.classList.contains("locked");
  if (!button) {
    open(!stage.classList.contains(locked ? "peek" : "open"));
    return;
  }
  if (button === key) {
    if (stage.dataset.bar === "c") lock(false);
    return;
  }
  open(true);
  if (button.id === "turn") rotate();
  if (button.id === "fit") save("fill", stage.classList.toggle("fill"));
  if (button.id === "lock") lock(true);
  if (button.id === "full") {
    if (fullscreen()) exitFullscreen();
    else if (enter) enter.call(root);
    else if (noted) video.webkitEnterFullscreen?.();
    else note.classList.add("on");
  }
  place();
  labels();
});
video.onresize = () => {
  render();
  place();
};
addEventListener("resize", place);
document.addEventListener("fullscreenchange", labels);
document.addEventListener("webkitfullscreenchange", labels);

/* ---------- Note before the iPhone player opens ---------- */

el("no").onclick = () => note.classList.remove("on");
el("yes").onclick = () => {
  noted = true;
  note.classList.remove("on");
  video.webkitEnterFullscreen?.();
};

note.querySelector("b").textContent = t("iPhone’un kendi oynatıcısında açılacak", "Opens in the iPhone’s own player");
note.querySelector("p").textContent = t("Orada bu çubuk görünmez. Geri dönmek için oynatıcıyı kapat.", "The toolbar is not shown there. Close the player to come back.");
el("no").textContent = t("Vazgeç", "Cancel");
el("yes").textContent = t("Aç", "Open");

/* ---------- Touch lock ---------- */

let holdTimer;
let unlockedAt = -1000;

function lock(on) {
  stage.classList.toggle("locked", on);
  // The click fired as the unlocking finger lifts must not close the bar again.
  if (!on) unlockedAt = performance.now();
  open(true);
}

// A: hold for 1 second. B: swipe up.
let from;
const release = () => {
  clearTimeout(holdTimer);
  key.classList.remove("holding");
  from = undefined;
};
key.addEventListener("pointerdown", (event) => {
  from = { x: event.clientX, y: event.clientY };
  key.setPointerCapture(event.pointerId);
  clearTimeout(hideTimer);
  if (stage.dataset.bar !== "a") return;
  key.classList.add("holding");
  holdTimer = setTimeout(() => {
    release();
    lock(false);
  }, 1000);
});
key.addEventListener("pointermove", (event) => {
  if (stage.dataset.bar !== "b" || !from) return;
  // On a rotated page, "up" is the right side of the screen.
  const up = stage.classList.contains("turned") ? event.clientX - from.x : from.y - event.clientY;
  if (up > 40) {
    release();
    lock(false);
  }
});
for (const type of ["pointerup", "pointercancel"]) {
  key.addEventListener(type, () => {
    release();
    if (stage.classList.contains("locked")) open(true);
  });
}
key.addEventListener("contextmenu", (event) => event.preventDefault());

/* ---------- Start ---------- */

// Keep the screen on. Browsers allow this only in secure mode (HTTPS).
async function awake() {
  if (document.visibilityState !== "visible") return;
  try {
    await navigator.wakeLock?.request("screen");
  } catch {}
}
document.addEventListener("visibilitychange", awake);
awake();

if (!enter && !video.webkitEnterFullscreen) el("full").hidden = true;
labels();
message.textContent = t("Bağlanıyor…", "Connecting…");
retry.textContent = t("Tekrar dene", "Try again");
root.lang = turkish ? "tr" : "en";
connect();
