/** How to get an extra monitor to share. Two full pages, as nearly all of it is text. */

import { t } from "../i18n";

const turkish = `
  <section class="pad guide">
    <button class="btn quiet" data-act="guide">← Geri</button>
    <h1>Başka bir cihazı ikinci monitör yap</h1>
    <p class="muted">Windows'un ekstra bir ekran olduğunu sanması gerekir. ScreenPier bunu kendisi yapmaz; aşağıdaki iki yoldan <strong>birini</strong> seç.</p>
    <div class="ways">
      <article>
        <h2>1. Sanal ekran sürücüsü</h2>
        <p class="muted">Ücretsiz, yazılımla. Virtual Display Driver ayrı bir açık kaynak projedir.</p>
        <ol>
          <li>İndirme sayfasından “Virtual Driver Control” programını indir ve aç.</li>
          <li><b>Dashboard</b> → <b>Display driver lifecycle</b> → <b>Download &amp; install</b> de; Windows'un yönetici iznini onayla.</li>
          <li><b>Driver online</b> yazınca sanal ekran sayısını <b>1</b> yap.</li>
        </ol>
        <p class="muted small">Sürücü bilgisayarına kurulur. Ekran kartı sürücünü büyük bir güncellemeden önce bunu kaldır, sonra yeniden kur.</p>
        <button class="btn main" data-act="driver">İndirme sayfasını aç</button>
      </article>
      <article>
        <h2>2. Sahte monitör fişi</h2>
        <p class="muted">“Dummy plug”: HDMI veya DisplayPort çıkışına takılan küçük bir parça. E-ticaret sitelerinden alabilirsin; program kurmak gerekmez.</p>
        <ol>
          <li>Bilgisayarında boş olan çıkışa uygun olanı al (HDMI ya da DisplayPort).</li>
          <li>1920×1080 desteklediğine bak.</li>
          <li>Tak; Windows onu gerçek bir monitör gibi görür.</li>
        </ol>
      </article>
    </div>
    <h2>Sonra, iki yolda da aynı</h2>
    <ol>
      <li><b>Win + P</b> tuşlarına bas, <b>Genişlet</b>'i seç.</li>
      <li>Windows <b>Ayarlar</b> → <b>Sistem</b> → <b>Ekran</b>'da yeni monitörü seç; çözünürlüğü <b>1920×1080</b>, <b>Gelişmiş ekran</b>'da yenileme hızını <b>60 Hz</b> yap. Daha yükseği diğer cihazda daha net görünmez, yalnızca bilgisayarını yorar.</li>
      <li>Aşağıdaki düğmeyle ekran listesine dön ve yeni monitörü paylaş.</li>
      <li>QR kodu tabletin ya da telefonunla okut; bilgisayarda adresi tarayıcıda aç. Sonra pencereleri o ekrana sürükle.</li>
    </ol>
    <p class="muted">İşin bitince sanal ekranı kapat ya da fişi çıkar; yoksa pencereler görmediğin ekranda açılabilir. Kaybolan bir pencereyi <b>Win + Shift + ok tuşu</b> ile geri getirebilirsin. Diğer cihaz yalnızca görüntü gösterir, oradan bu bilgisayar kontrol edilmez.</p>
    <button class="btn main" data-act="guidedone">Ekran listesine dön</button>
  </section>`;

const english = `
  <section class="pad guide">
    <button class="btn quiet" data-act="guide">← Back</button>
    <h1>Turn another device into a second monitor</h1>
    <p class="muted">Windows has to think there is an extra screen. ScreenPier does not do this itself; pick <strong>one</strong> of the two ways below.</p>
    <div class="ways">
      <article>
        <h2>1. Virtual display driver</h2>
        <p class="muted">Free, software only. Virtual Display Driver is a separate open-source project.</p>
        <ol>
          <li>Download “Virtual Driver Control” from the download page and open it.</li>
          <li>Choose <b>Dashboard</b> → <b>Display driver lifecycle</b> → <b>Download &amp; install</b> and approve Windows' administrator prompt.</li>
          <li>When it says <b>Driver online</b>, set the number of virtual displays to <b>1</b>.</li>
        </ol>
        <p class="muted small">The driver is installed on your computer. Remove it before a major graphics driver update, then install it again.</p>
        <button class="btn main" data-act="driver">Open the download page</button>
      </article>
      <article>
        <h2>2. Dummy monitor plug</h2>
        <p class="muted">A “dummy plug” is a small part you put in an HDMI or DisplayPort output. Online shops sell them; there is nothing to install.</p>
        <ol>
          <li>Get one that fits a free output on your computer (HDMI or DisplayPort).</li>
          <li>Check that it supports 1920×1080.</li>
          <li>Plug it in; Windows sees it as a real monitor.</li>
        </ol>
      </article>
    </div>
    <h2>Then, the same for both</h2>
    <ol>
      <li>Press <b>Win + P</b> and choose <b>Extend</b>.</li>
      <li>In Windows <b>Settings</b> → <b>System</b> → <b>Display</b>, select the new monitor. Set the resolution to <b>1920×1080</b> and, under <b>Advanced display</b>, the refresh rate to <b>60 Hz</b>. Higher values do not look sharper on the other device; they only give your computer more work.</li>
      <li>Use the button below to go back to the screen list and share the new monitor.</li>
      <li>Scan the QR code with your tablet or phone, or open the address in a browser on another computer. Then drag windows onto that screen.</li>
    </ol>
    <p class="muted">When you are done, turn off the virtual screen or unplug the plug; otherwise windows may open on a screen you cannot see. <b>Win + Shift + arrow key</b> brings a lost window back. The other device only shows the picture; it cannot control this computer.</p>
    <button class="btn main" data-act="guidedone">Back to the screen list</button>
  </section>`;

export const guidePage = () => t(turkish, english);
