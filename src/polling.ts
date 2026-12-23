/** Asks Rust for sessions and previews, as long as somebody can see the window. */

import { fail } from "./components/toast";
import { hasImage, loadImage, sessionImage } from "./images";
import { refreshSessions } from "./sessions";
import { currentTab, state } from "./state";

const SESSIONS_EVERY = 1000;
/** Previews of the open session, and of the home page. */
const OPEN_PREVIEW_EVERY = 150;
const HOME_PREVIEW_EVERY = 1000;
/** Previews are requested in steps, not for every width while the window is resized. */
const PREVIEW_STEP = 160;

/** Nobody can see a hidden or minimized window, so it asks for nothing. */
let resting = document.hidden;
let sessionTimer: number | undefined;
let previewTimer: number | undefined;

export function setupPolling() {
  document.addEventListener("visibilitychange", () => {
    if (resting === document.hidden) return;
    resting = document.hidden;
    window.clearTimeout(sessionTimer);
    window.clearTimeout(previewTimer);
    if (!resting) start();
  });
  start();
}

function start() {
  pollSessions();
  pollPreviews();
}

// The next query must not start before the previous one finishes.
async function pollSessions() {
  await refreshSessions().catch(fail);
  window.clearTimeout(sessionTimer);
  if (!resting) sessionTimer = window.setTimeout(pollSessions, SESSIONS_EVERY);
}

async function pollPreviews() {
  const tab = currentTab();
  const shown = tab
    ? state.sessions.filter((session) => session.id === tab.session)
    : state.sessions;
  for (const session of shown) {
    if (session.live) await loadPreview(session.id);
  }
  window.clearTimeout(previewTimer);
  const pause = tab?.session ? OPEN_PREVIEW_EVERY : HOME_PREVIEW_EVERY;
  if (!resting) previewTimer = window.setTimeout(pollPreviews, pause);
}

async function loadPreview(sessionId: number) {
  const key = sessionImage(sessionId);
  const image = document.querySelector<HTMLImageElement>(`img[data-image="${key}"]`);
  // Without an image on the page, one picture is enough to have at hand.
  if (!image && hasImage(key)) return;
  const pixels = (image?.clientWidth ?? 0) * devicePixelRatio;
  await loadImage(key, "session_preview", {
    id: sessionId,
    width: Math.ceil(pixels / PREVIEW_STEP) * PREVIEW_STEP,
    force: !hasImage(key),
  }).catch(() => {});
}
