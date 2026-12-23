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
  control: (_, { state, possible }) => setControl(state, possible),
  ended: () => {
    ended = true;
    forgetSpot();
  },
}));

let socket;
const send = (data) => {
  if (socket?.readyState === WebSocket.OPEN) socket.send(JSON.stringify(data));
};

function connect() {
  const scheme = location.protocol === "https:" ? "wss" : "ws";
  socket = new WebSocket(`${scheme}://${location.host}${location.pathname}/ws`);
  const opened = socket;
  // Tablets often pretend to be computers; touch as the main input gives them away.
  const touch = navigator.maxTouchPoints > 1 && matchMedia("(pointer: coarse)").matches;
  socket.onopen = () =>
    send({ type: "hello", device: deviceKey(), touch });
  socket.onmessage = async (event) => {
    const data = JSON.parse(event.data);
    // The code is shown only while waiting for approval.
    codeBox.hidden = data.type !== "waiting";
    const handler = handlers.get(data.type);
    if (typeof handler === "function") await handler(opened, data);
  };
  socket.onclose = () => {
    peer?.close();
    show(false);
    // The permission ended with the connection.
    setControl("off", false);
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
  set("control", {
    off: t("Kontrol", "Control"),
    asking: t("Soruluyor", "Asking"),
    on: t("Bırak", "Release"),
  }[control]);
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
  draw();
}

// An open bar or lock button closes after 5 seconds without a touch.
function open(on) {
  clearTimeout(hideTimer);
  const locked = stage.classList.contains("locked");
  stage.classList.toggle("open", on && !locked);
  stage.classList.toggle("peek", on && locked);
  // They would cover each other on a phone.
  if (on) hideMap();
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
  if (!on) {
    letGo();
    fingers.clear();
    dropHandle();
    hideMap();
    return leave();
  }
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
    if (dragged || controlling()) return;
    open(!stage.classList.contains(locked ? "peek" : "open"));
    return;
  }
  if (button === key) {
    if (stage.dataset.bar === "c") lock(false);
    return;
  }
  if (button === handle && carried) return;
  open(true);
  if (button.id === "turn") rotate();
  if (button.id === "fit") save("fill", stage.classList.toggle("fill"));
  if (button.id === "lock") lock(true);
  if (button.id === "control") askControl();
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

/* ---------- Zoom ---------- */

const MAX_ZOOM = 4;
let zoom = 1;
/** How far the middle of the picture is from the middle of the stage. */
let pan = { x: 0, y: 0 };
/** Fingers on the picture, by pointer id. */
const fingers = new Map();
let start;
/** The last touch moved the picture, so it was not a tap. */
let dragged = false;

// A point on the stage. On a rotated page the stage's x axis runs down the screen.
function point(event) {
  const box = stage.getBoundingClientRect();
  return stage.classList.contains("turned")
    ? { x: event.clientY - box.top, y: box.right - event.clientX }
    : { x: event.clientX - box.left, y: event.clientY - box.top };
}

// Scale of the video element, and the size of the picture on the stage.
function measure() {
  const across = stage.clientWidth / video.videoWidth;
  const down = stage.clientHeight / video.videoHeight;
  const fitted = Math.min(across, down);
  const fill = stage.classList.contains("fill") ? Math.max(across, down) / fitted : 1;
  const scale = fill * zoom;
  return {
    scale,
    width: video.videoWidth * fitted * scale,
    height: video.videoHeight * fitted * scale,
  };
}

const clamp = (value, low, high) => Math.min(Math.max(value, low), high);

function draw() {
  if (!video.videoWidth || !stage.clientWidth) return;
  const { scale, width, height } = measure();
  const spareX = Math.max(0, (width - stage.clientWidth) / 2);
  const spareY = Math.max(0, (height - stage.clientHeight) / 2);
  pan = { x: clamp(pan.x, -spareX, spareX), y: clamp(pan.y, -spareY, spareY) };
  video.style.transform =
    scale === 1 ? "" : `translate(${pan.x}px, ${pan.y}px) scale(${scale})`;

  const percent = Math.round(zoom * 100);
  el("percent").textContent = t(`%${percent}`, `${percent}%`);
  el("track").style.setProperty("--at", `${((zoom - 1) / (MAX_ZOOM - 1)) * 100}%`);

  // The part of the picture that is on the stage.
  const seenX = Math.min(1, stage.clientWidth / width);
  const seenY = Math.min(1, stage.clientHeight / height);
  Object.assign(el("frame").style, {
    left: `${(0.5 - pan.x / width - seenX / 2) * 100}%`,
    top: `${(0.5 - pan.y / height - seenY / 2) * 100}%`,
    width: `${seenX * 100}%`,
    height: `${seenY * 100}%`,
  });
}

// The spot at `at` stays under the finger. Without it, the middle of the stage does.
function zoomTo(next, at = { x: stage.clientWidth / 2, y: stage.clientHeight / 2 }) {
  next = clamp(next, 1, MAX_ZOOM);
  const x = at.x - stage.clientWidth / 2;
  const y = at.y - stage.clientHeight / 2;
  const by = next / zoom;
  pan = { x: x - (x - pan.x) * by, y: y - (y - pan.y) * by };
  zoom = next;
  draw();
  showMap();
}

function grip() {
  const [a, b = a] = fingers.values();
  return { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2, apart: Math.hypot(a.x - b.x, a.y - b.y) };
}

stage.addEventListener("pointerdown", (event) => {
  if (!fingers.size) dragged = false;
  // The other mouse buttons mean something only to the computer.
  if ((event.button && !controlling()) || fingers.size === 2) return;
  if (event.target.closest("button, #bar, #map, #note, #unlock")) return;
  if (stage.classList.contains("locked") || note.classList.contains("on")) return;
  if (controlling()) return controlDown(event);
  if (!fingers.size) start = point(event);
  fingers.set(event.pointerId, point(event));
  stage.setPointerCapture(event.pointerId);
});
stage.addEventListener("pointermove", (event) => {
  if (controlling()) return controlMove(event);
  if (!fingers.has(event.pointerId)) return;
  const before = grip();
  fingers.set(event.pointerId, point(event));
  const after = grip();
  if (fingers.size === 1 && !dragged) {
    if (Math.hypot(after.x - start.x, after.y - start.y) < 10) return;
  }
  dragged = true;
  const { width, height } = measure();
  const larger = width > stage.clientWidth + 1 || height > stage.clientHeight + 1;
  if (fingers.size === 1 && !larger) return;
  if (stage.classList.contains("open")) open(false);
  stretch(before, after);
});
for (const type of ["pointerup", "pointercancel"]) {
  stage.addEventListener(type, (event) => {
    if (!fingers.delete(event.pointerId)) return;
    if (controlling()) controlUp(type === "pointercancel");
  });
}

// Follows two fingers, or one that moves the picture.
function stretch(before, after) {
  pan.x += after.x - before.x;
  pan.y += after.y - before.y;
  zoomTo(before.apart ? (zoom * after.apart) / before.apart : zoom, after);
}
// Mouse wheel, and pinching on a laptop's touchpad.
stage.addEventListener(
  "wheel",
  (event) => {
    event.preventDefault();
    if (stage.classList.contains("locked") || note.classList.contains("on")) return;
    if (stage.classList.contains("open")) open(false);
    const lines = event.deltaMode ? event.deltaY * 30 : event.deltaY;
    if (controlling() && !event.ctrlKey && !event.target.closest("#map")) {
      const at = spotOn(point(event));
      if (!onPicture(at)) return;
      const across = event.deltaMode ? event.deltaX * 30 : event.deltaX;
      input("scroll", at, { dx: -across / video.videoWidth, dy: -lines / video.videoHeight });
      return;
    }
    zoomTo(zoom * Math.exp(-lines * (event.ctrlKey ? 0.01 : 0.002)), point(event));
  },
  { passive: false },
);

/* ---------- Controlling the computer ---------- */

// The computer decides; the messages are read in src-tauri/src/viewer/mod.rs.
/** "off", "asking" or "on". */
let control = "off";
/** This device asked, so it wants to know the answer. */
let asked = false;
/** What the fingers are doing: wait, drag, two, scroll, pinch or done. */
let gesture;
let pressTimer;
/** While a button is held, the last place is repeated; see `HOLD_LIMIT` in mod.rs. */
let holdBeat;
let lastTap = { at: -1000 };

const controlling = () =>
  control === "on" && !stage.classList.contains("locked") && !note.classList.contains("on");

let tellTimer;
function tell(text) {
  el("tell").textContent = text;
  stage.classList.add("telling");
  clearTimeout(tellTimer);
  tellTimer = setTimeout(() => stage.classList.remove("telling"), 5000);
}

function askControl() {
  asked = control === "off";
  send({ type: "control", wanted: asked });
  if (asked) tell(t("Bilgisayardan izin ver", "Allow it on the computer"));
}

function setControl(state, possible) {
  const before = control;
  if (before === "on" && state !== "on") letGo();
  control = state;
  el("control").hidden = !possible;
  stage.classList.toggle("asking", state === "asking");
  stage.classList.toggle("controls", state === "on");
  labels();
  if (state === "on") {
    fingers.clear();
    open(false);
    tell(t("Dokun: tıkla · Basılı tut: sağ tıkla · İki parmak: kaydır", "Tap: click · Hold: right-click · Two fingers: scroll"));
  } else if (before === "on" && possible) {
    tell(t("Kontrol kapandı", "Control has ended"));
  } else if (before === "asking" && state === "off" && asked) {
    tell(t("Bilgisayar izin vermedi", "The computer did not allow it"));
  }
  if (state !== "asking") asked = false;
}

// Where a point of the stage is on the picture, from 0 to 1.
function spotOn({ x, y }) {
  const { width, height } = measure();
  return {
    x: (x - stage.clientWidth / 2 - pan.x) / width + 0.5,
    y: (y - stage.clientHeight / 2 - pan.y) / height + 0.5,
  };
}
const onPicture = ({ x, y }) => x >= 0 && x <= 1 && y >= 0 && y <= 1;

function input(action, at, more) {
  clearInterval(holdBeat);
  const { x, y } = at ?? {};
  send({ type: "input", action, x, y, ...more });
}
function hold(action, at, button) {
  input(action, at, { button });
  holdBeat = setInterval(() => send({ type: "input", action: "move", x: at.x, y: at.y }), 1000);
}
function press(at, button) {
  input("down", at, { button });
  input("up");
}

// Lets go of everything, for example when the picture goes away.
function letGo() {
  clearTimeout(pressTimer);
  if (gesture?.kind === "drag") input("up");
  gesture = undefined;
}

function ring({ x, y }) {
  const mark = el("ring");
  mark.style.left = `${x}px`;
  mark.style.top = `${y}px`;
  mark.getAnimations().forEach((animation) => animation.cancel());
  mark.animate({ opacity: [1, 0] }, 450);
}

function controlDown(event) {
  // With the toolbar open, a touch only closes it.
  if (stage.classList.contains("open")) return open(false);
  const from = point(event);
  const at = spotOn(from);
  fingers.set(event.pointerId, from);
  stage.setPointerCapture(event.pointerId);

  if (event.pointerType === "mouse") {
    if (!onPicture(at)) return;
    gesture = { kind: "drag", mouse: true };
    hold("down", at, ["left", "middle", "right"][event.button] ?? "left");
    return;
  }
  if (fingers.size === 2) {
    clearTimeout(pressTimer);
    if (gesture?.kind === "wait") gesture = { kind: "two", from: new Map(fingers) };
    // One finger already drags something; the other is ignored.
    else fingers.delete(event.pointerId);
    return;
  }
  gesture = { kind: "wait", from };
  pressTimer = setTimeout(() => {
    gesture = { kind: "done" };
    if (!onPicture(at)) return;
    navigator.vibrate?.(15);
    ring(from);
    press(at, "right");
  }, 550);
}

function controlMove(event) {
  const now = point(event);
  if (event.pointerType === "mouse" && !fingers.size) {
    if (event.target.closest("button, #bar, #map, #note")) return;
    const at = spotOn(now);
    if (onPicture(at)) input("move", at);
    return;
  }
  if (!fingers.has(event.pointerId) || !gesture) return;
  const before = grip();
  fingers.set(event.pointerId, now);
  const after = grip();

  if (gesture.kind === "wait") {
    if (Math.hypot(now.x - gesture.from.x, now.y - gesture.from.y) < 10) return;
    clearTimeout(pressTimer);
    const at = spotOn(gesture.from);
    gesture = { kind: onPicture(at) ? "drag" : "done" };
    if (gesture.kind === "drag") hold("down", at, "left");
  }
  if (gesture.kind === "drag") hold("move", spotOn(now));
  if (gesture.kind === "two") return tellApart(after);
  if (gesture.kind === "pinch") stretch(before, after);
  if (gesture.kind === "scroll") {
    const { width, height } = measure();
    const dx = gesture.sideways ? (after.x - before.x) / width : 0;
    const dy = gesture.sideways ? 0 : (after.y - before.y) / height;
    input("scroll", gesture.at, { dx, dy });
  }
}

// Two fingers that go the same way scroll; otherwise they zoom.
function tellApart(now) {
  const [a, b] = [...fingers].map(([id, at]) => {
    const from = gesture.from.get(id);
    return { x: at.x - from.x, y: at.y - from.y };
  });
  const [far, near] = [Math.hypot(a.x, a.y), Math.hypot(b.x, b.y)].sort((m, n) => n - m);
  // The fingers report one after the other; wait for the slower one.
  if (far < 10 || (near < 5 && far < 30)) return;
  const at = spotOn(now);
  if (a.x * b.x + a.y * b.y <= 0) gesture = { kind: "pinch" };
  else if (!onPicture(at)) gesture = { kind: "done" };
  else gesture = { kind: "scroll", at, sideways: Math.abs(a.x + b.x) > Math.abs(a.y + b.y) };
}

function controlUp(cancelled) {
  clearTimeout(pressTimer);
  if (gesture?.kind === "drag") input("up");
  if (gesture?.kind === "wait" && !cancelled) {
    let from = gesture.from;
    // Windows sees a double click only if both are at the same place.
    const again =
      performance.now() - lastTap.at < 450 &&
      Math.hypot(from.x - lastTap.x, from.y - lastTap.y) < 24;
    if (again) from = lastTap;
    lastTap = { x: from.x, y: from.y, at: again ? -1000 : performance.now() };
    const at = spotOn(from);
    if (onPicture(at)) {
      ring(from);
      press(at, "left");
    }
  }
  gesture = fingers.size ? { kind: "done" } : undefined;
}

stage.addEventListener("contextmenu", (event) => event.preventDefault());
document.addEventListener("visibilitychange", () => {
  if (document.hidden) letGo();
});

/* ---------- Small map while zooming ---------- */

const map = el("map");
const mini = el("mini");
const canvas = mini.querySelector("canvas");
let mapTimer;
let copyTimer;

function copyPicture() {
  // A tall window must not make the map tall.
  const width = Math.min(188, (110 * video.videoWidth) / video.videoHeight);
  const height = (width * video.videoHeight) / video.videoWidth;
  if (!(width > 0)) return;
  mini.style.width = `${width}px`;
  mini.style.height = `${height}px`;
  if (canvas.width !== Math.round(width * 2) || canvas.height !== Math.round(height * 2)) {
    canvas.width = Math.round(width * 2);
    canvas.height = Math.round(height * 2);
  }
  canvas.getContext("2d").drawImage(video, 0, 0, canvas.width, canvas.height);
}

// Goes away after 5 seconds without zooming or moving; the zoom stays.
function showMap() {
  clearTimeout(mapTimer);
  mapTimer = setTimeout(hideMap, 5000);
  if (stage.classList.contains("zooming")) return;
  stage.classList.add("zooming");
  copyPicture();
  copyTimer = setInterval(copyPicture, 250);
}

function hideMap() {
  clearTimeout(mapTimer);
  clearInterval(copyTimer);
  stage.classList.remove("zooming");
}

// Calls `move` with the place of the finger inside `part`, from 0 to 1.
function follow(part, move) {
  const moved = (event) => {
    if (!part.hasPointerCapture(event.pointerId)) return;
    const at = point(event);
    // Offsets, unlike screen rectangles, are not affected by the rotation.
    const left = map.offsetLeft + map.clientLeft + part.offsetLeft;
    const top = map.offsetTop + map.clientTop + part.offsetTop;
    move(
      clamp((at.x - left) / part.offsetWidth, 0, 1),
      clamp((at.y - top) / part.offsetHeight, 0, 1),
    );
  };
  part.addEventListener("pointerdown", (event) => {
    part.setPointerCapture(event.pointerId);
    moved(event);
  });
  part.addEventListener("pointermove", moved);
}
follow(mini, (x, y) => {
  const { width, height } = measure();
  pan = { x: width * (0.5 - x), y: height * (0.5 - y) };
  draw();
  showMap();
});
follow(el("track"), (x) => zoomTo(1 + x * (MAX_ZOOM - 1)));
el("out").onclick = () => zoomTo(zoom / 1.25);
el("in").onclick = () => zoomTo(zoom * 1.25);
el("out").ariaLabel = t("Uzaklaştır", "Zoom out");
el("in").ariaLabel = t("Yakınlaştır", "Zoom in");
// Touching the map does not open the toolbar.
map.addEventListener("click", (event) => event.stopPropagation());

/* ---------- Handle that opens the toolbar ---------- */

// Only while this device controls the computer: then a tap on the picture is a click.

const handle = el("handle");
let liftTimer;
let liftFrom;
/** The last touch moved the handle, so it was not a tap. */
let carried = false;

// The spot is kept for this session only: in this tab, next to the session's address.
// A new session has a new address, so it starts at the middle of the right side again.
// Its two letters: top, middle or bottom, then left, centre or right.
function savedSpot() {
  try {
    const [session, spot] = (sessionStorage.getItem("spot") ?? "").split(" ");
    return session === location.pathname && /^([tb][lcr]|m[lr])$/.test(spot) ? spot : "mr";
  } catch {
    return "mr";
  }
}
function forgetSpot() {
  try {
    sessionStorage.removeItem("spot");
  } catch {}
}
function putHandle(spot) {
  handle.dataset.spot = spot;
  stage.dataset.handle = spot;
}
function nearestSpot({ x, y }) {
  const away = (spot) =>
    Math.hypot(
      spot.offsetLeft + spot.offsetWidth / 2 - x,
      spot.offsetTop + spot.offsetHeight / 2 - y,
    );
  const spots = [...stage.querySelectorAll(".spot")];
  return spots.reduce((a, b) => (away(b) < away(a) ? b : a)).dataset.spot;
}

function moveHandle({ x, y }) {
  handle.style.left = `${x - handle.offsetWidth / 2}px`;
  handle.style.top = `${y - handle.offsetHeight / 2}px`;
}
function dropHandle() {
  clearTimeout(liftTimer);
  liftFrom = undefined;
  stage.classList.remove("carrying");
  handle.style.left = handle.style.top = "";
}

handle.addEventListener("pointerdown", (event) => {
  if (event.button || liftFrom) return;
  carried = false;
  liftFrom = point(event);
  handle.setPointerCapture(event.pointerId);
  liftTimer = setTimeout(() => {
    carried = true;
    stage.classList.add("carrying");
    navigator.vibrate?.(15);
    moveHandle(liftFrom);
  }, 400);
});
handle.addEventListener("pointermove", (event) => {
  if (!liftFrom) return;
  const at = point(event);
  if (stage.classList.contains("carrying")) moveHandle(at);
  else if (Math.hypot(at.x - liftFrom.x, at.y - liftFrom.y) > 10) clearTimeout(liftTimer);
});
handle.addEventListener("pointerup", (event) => {
  if (stage.classList.contains("carrying")) {
    const spot = nearestSpot(point(event));
    putHandle(spot);
    try {
      sessionStorage.setItem("spot", `${location.pathname} ${spot}`);
    } catch {}
  }
  dropHandle();
});
handle.addEventListener("pointercancel", dropHandle);
handle.addEventListener("contextmenu", (event) => event.preventDefault());
handle.ariaLabel = t("Çubuğu aç", "Open the toolbar");
putHandle(savedSpot());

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
