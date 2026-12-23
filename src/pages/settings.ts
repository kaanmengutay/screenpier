import { esc, icon } from "../dom";
import { lang, t, type Lang } from "../i18n";
import { state } from "../state";
import type { PhoneBar, Settings, Theme } from "../types";
import { phoneArt, themeArt } from "./settings-art";

export const settingsPage = (settings: Settings) => `
  <section class="pad settings">
    <h1>${t("Ayarlar", "Settings")}</h1>
    ${languageRow()}
    ${themeRow()}
    ${frameRateRow()}
    ${phoneBarRow()}
    ${secureRow(settings)}
    ${trayRow()}
    ${updateRow()}
    ${autoUpdateRow()}
    ${tipsRow()}
  </section>`;

const describe = (title: string, text: string) =>
  `<div><strong>${title}</strong><small>${text}</small></div>`;

/** Row with the description on the left and options to pick from on the right. */
const pickRow = (title: string, text: string, options: string, kind: "opts" | "cards") => `
  <div class="set pick-one">
    ${describe(title, text)}
    <div class="${kind}">${options}</div>
  </div>`;

/** `data` is the data attribute that the action reads, for example `data-fps-value`. */
const option = (action: string, data: string, value: string | number, on: boolean, content: string) =>
  `<button data-act="${action}" ${data}="${value}" aria-pressed="${on}">${content}</button>`;

const cardContent = (art: string, name: string, caption: string) => `
  <span class="tick">${icon("check")}</span>
  <span class="art">${art}</span>
  <strong>${name}</strong><small>${caption}</small>`;

const toggle = (action: string, label: string, on: boolean, disabled = false) =>
  `<button class="switch" role="switch" aria-label="${label}" aria-checked="${on}" data-act="${action}" ${disabled ? "disabled" : ""}></button>`;

function languageRow() {
  const languages: { value: Lang; flag: string; name: string }[] = [
    { value: "tr", flag: "flag-tr", name: "Türkçe" },
    { value: "en", flag: "flag-gb", name: "English" },
  ];
  const options = languages.map(({ value, flag, name }) => {
    const image = `<svg class="lang-flag" aria-hidden="true"><use href="#${flag}"/></svg>`;
    return option("lang", "data-lang", value, lang === value, image + name);
  });
  return pickRow(
    t("Dil", "Language"),
    t("Uygulamanın dili.", "The app's language."),
    options.join(""),
    "opts",
  );
}

function themeRow() {
  const themes: { value: Theme; name: string; caption: string }[] = [
    { value: "dark", name: t("Koyu", "Dark"), caption: t("Siyah zemin.", "Black background.") },
    { value: "light", name: t("Açık", "Light"), caption: t("Beyaz zemin.", "White background.") },
    { value: "system", name: t("Sistem", "System"), caption: t("Windows ayarına uyar.", "Follows Windows.") },
  ];
  const cards = themes.map(({ value, name, caption }) => {
    const content = cardContent(themeArt(value), name, caption);
    return option("theme", "data-theme-value", value, state.theme === value, content);
  });
  return pickRow(
    t("Görünüm", "Appearance"),
    t("Uygulamanın renk teması.", "The app's colour theme."),
    cards.join(""),
    "cards",
  );
}

function frameRateRow() {
  const options = [30, 60].map((value) =>
    option("fps", "data-fps-value", value, state.fps === value, `${value} fps`),
  );
  return pickRow(
    t("Kare hızı", "Frame rate"),
    t("60 daha akıcıdır; bilgisayarı ve ağı biraz daha yorar. Yeni başlatılan paylaşımlarda geçerli olur.", "60 is smoother and uses a bit more power and network. Applies to shares started from now on."),
    options.join(""),
    "opts",
  );
}

function phoneBarRow() {
  const bars: { value: PhoneBar; name: string; caption: string }[] = [
    { value: "a", name: t("Hap", "Pill"), caption: t("Altta, ortada.", "At the bottom.") },
    { value: "b", name: t("Kenar", "Edge"), caption: t("Yanda, boş alanda.", "At the side, in the gap.") },
    { value: "c", name: t("Üst şerit", "Top strip"), caption: t("Üstte, boydan boya.", "Across the top.") },
  ];
  const cards = bars.map(({ value, name, caption }) => {
    const content = cardContent(phoneArt(value), name, caption);
    return option("bar", "data-bar-value", value, state.phoneBar === value, content);
  });
  return pickRow(
    t("Telefon çubuğu", "Phone toolbar"),
    t("Telefonda ekrana dokununca açılan düğmelerin yeri. Bağlı cihazlarda hemen değişir.", "Where the buttons appear when you tap the phone screen. Connected devices change at once."),
    cards.join(""),
    "cards",
  );
}

function secureRow({ secure, fingerprint }: Settings) {
  // Existing connections would stay in the old mode.
  const locked = state.sessions.length > 0;
  const reason = !fingerprint
    ? t("Güvenli bağlantı bu bilgisayarda başlatılamadı.", "A secure connection could not be started on this computer.")
    : locked
      ? t("Değiştirmek için önce açık oturumları kapat.", "Close the open sessions first to change this.")
      : "";
  return `
    <div class="set">
      ${describe(
        t("Güvenli mod", "Secure mode"),
        t("Bağlantıyı HTTPS ile şifreler. Kafe, yurt veya ofis gibi paylaşılan ağlarda aç.", "Encrypts the connection with HTTPS. Turn it on for shared networks such as cafés, dorms or offices."),
      )}
      ${toggle("secure", t("Güvenli mod", "Secure mode"), secure, !fingerprint || locked)}
    </div>
    ${reason ? `<p class="muted">${reason}</p>` : ""}
    ${secure && fingerprint ? certificate(fingerprint) : ""}`;
}

const certificate = (fingerprint: string) => `
  <div class="cert">
    <p>${t("Telefon ilk bağlanışta “bağlantı güvenli değil” uyarısı gösterir; “Gelişmiş” bölümünden devam et.", "The first time, the phone warns that the connection is not secure; continue from “Advanced”.")}</p>
    <p class="muted">${t("Emin olmak istersen telefonda gösterilen sertifikanın SHA-256 parmak iziyle karşılaştır:", "To be sure, compare this with the SHA-256 fingerprint of the certificate shown on the phone:")}</p>
    <code>${fingerprint}</code>
  </div>`;

const trayRow = () => `
  <div class="set">
    ${describe(
      t("Arka planda çalış", "Run in the background"),
      t("Küçültünce ya da kapatınca pencere saatin yanındaki simgelere gizlenir, paylaşım sürer. Çıkmak için oradaki simgeye sağ tıklayıp “Çıkış” de.", "Minimizing or closing hides the window next to the clock and sharing continues. To quit, right-click the icon there and choose “Quit”."),
    )}
    ${toggle("tray", t("Arka planda çalış", "Run in the background"), state.toTray)}
  </div>`;

function updateRow() {
  const { update } = state;
  const button = (action: string, look: string, label: string, disabled = false) =>
    `<button class="btn ${look}" data-act="${action}" ${disabled ? "disabled" : ""}>${label}</button>`;
  const check = (disabled = false) =>
    button("checkupdate", "quiet", t("Şimdi denetle", "Check now"), disabled);
  const row = (text: string, control: string) => `
    <div class="set" id="updates">
      ${describe(t("Güncellemeler", "Updates"), text)}
      ${control}
    </div>`;

  switch (update.phase) {
    case "idle":
      return row(t(`Yüklü sürüm: ${esc(state.version)}.`, `Installed version: ${esc(state.version)}.`), check());
    case "checking":
      return row(t("Yeni sürüm aranıyor…", "Looking for a new version…"), check(true));
    case "current":
      return row(t(`En yeni sürümü kullanıyorsun: ${esc(state.version)}.`, `You have the newest version: ${esc(state.version)}.`), check());
    case "failed":
      return row(t("Denetlenemedi. İnternet bağlantını kontrol edip yeniden dene.", "Could not check. Check your internet connection and try again."), check());
  }

  const version = esc(update.info.version);
  const text = t(`Yeni sürüm hazır: ${version}. Sende ${esc(state.version)} var. Ayarların korunur; uygulama yeniden başlar.`, `Version ${version} is out. You have ${esc(state.version)}. Your settings stay; the app restarts.`);
  const control =
    update.phase === "downloading"
      ? button("installupdate", "main", t(`İndiriliyor %${update.percent}`, `Downloading ${update.percent}%`), true)
      : button("installupdate", "main", t("Güncelle", "Update"));
  return `
    ${row(text, control)}
    <div class="cert notes">
      ${update.info.notes ? `<p>${esc(update.info.notes)}</p>` : ""}
      <button class="btn quiet" data-act="release" data-version="${version}">${icon("github")}${t("GitHub'da ayrıntılar", "Details on GitHub")}</button>
    </div>`;
}

const autoUpdateRow = () => `
  <div class="set">
    ${describe(
      t("Yeni sürümleri kendiliğinden ara", "Look for new versions automatically"),
      t("Açılışta ve günde bir kez GitHub'a sorar; GitHub bu sırada IP adresini görür. Sen istemeden hiçbir şey indirilmez. Kapalıyken yalnızca “Şimdi denetle”ye basınca sorar.", "Asks GitHub at the start and once a day; GitHub sees your IP address then. Nothing is downloaded until you say so. While this is off, it asks only when you press “Check now”."),
    )}
    ${toggle("autoupdate", t("Yeni sürümleri kendiliğinden ara", "Look for new versions automatically"), state.autoUpdate)}
  </div>`;

const tipsRow = () => `
  <div class="set">
    ${describe(
      t("İpuçları", "Tips"),
      t("İlk kullanımda çıkan balonları yeniden gör.", "See the first-use bubbles again."),
    )}
    <button class="btn quiet" data-act="tour">${t("İpuçlarını tekrar göster", "Show tips again")}</button>
  </div>`;
