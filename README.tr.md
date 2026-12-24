# ScreenPier

<img src="docs/images/flag-gb.svg" alt="" height="14"> [English](README.md) | <img src="docs/images/flag-tr.svg" alt="" height="14"> **Türkçe**

Tabletini, telefonunu veya boşta duran bilgisayarını ikinci ekrana çevir. ScreenPier, bilgisayarındaki bir monitörü veya uygulama penceresini aynı ağdaki, güncel bir web tarayıcısı olan her cihazda gösterir. O cihaza bir şey kurman gerekmez.

![Ekranını paylaşan bir bilgisayar ve aynı görüntüyü gösteren tablet, dizüstü bilgisayar ve telefon](docs/images/tr/hero.png)

> **Erken geliştirme aşamasında.** Ekran paylaşımı şu an yalnızca Windows'ta çalışıyor.

**[Windows için ScreenPier'ı indir](https://github.com/kaanmengutay/screenpier/releases/latest)**: Adı `setup.exe` ile biten dosyayı al. İstersen [kaynak koddan da derleyebilirsin](#kaynaktan-derleme).

Uygulama ilk açıldığında Windows Güvenlik Duvarı izin verip vermeyeceğini sorar. Özel ağlar için izin ver, yoksa diğer cihazlar bağlanamaz. Kurulum dosyalarında henüz Windows kod imzası yok, bu yüzden Windows SmartScreen bilinmeyen yayımcı uyarısı gösterebilir. Nedeni ve dosyanın nasıl kontrol edileceği [Windows kurulum dosyası için uyarı veriyor](#windows-kurulum-dosyası-için-uyarı-veriyor) bölümünde.

### Bilgisayarın sesini diğer cihazdan duyma

*0.2.0 sürümüyle geliyor.*

Başta hiç ses gönderilmez. Bilgisayarda görüntünün altındaki ses düğmesine bas ve sesin nereden çıkacağını seç:

| Seçenek | Ne olur |
|---|---|
| **Yalnızca bilgisayar** | Cihazlara ses gitmez |
| **Bilgisayar ve cihazlar** | Ses ikisinden de çıkar, diğer cihaz biraz geriden gelir |
| **Yalnızca cihazlar** | En az bir cihazın sesi açıkken bilgisayarın hoparlörü susar |

Sonra her cihaz ses çalmadan önce sorar ve kendi sesini çubuğundaki **Ses** ile açıp kapatır.

**Yalnızca bir cihaz için:** Cihaz listesinde yanındaki hoparlöre bas. Mavi sesin orada çaldığını, gri açabileceğini, kırmızı ve çizgili ise ses gitmediğini gösterir. Cihaz da isteyebilir: **Ses**'e basar, bilgisayar sana sorar.

Pencere paylaşırken yalnızca o programın sesi gider. Monitör paylaşırken bilgisayarın çaldığı her şey, **bildirimler ve görüşmeler dahil**, sesini açan bütün onaylı cihazlara gider.

Son cihaz sesini kapatınca veya ayrılınca, paylaşımı durdurunca ve ScreenPier'dan çıkınca bilgisayarın sesi geri gelir. Uygulama veya bilgisayar beklenmedik şekilde kapanırsa ses, ScreenPier bir sonraki açılışında geri gelir.

### Diğer cihazı mikrofon olarak kullanma

*0.2.0 sürümüyle geliyor.*

Discord veya Zoom gibi programlar telefonunun ya da tabletinin mikrofonunu kullanabilir. İki şey gerekir:

- Ayarlar'da **Güvenli mod**. Tarayıcılar onsuz mikrofonu açmaz.
- VB-Audio'nun sanal ses sürücüsü **[VB-CABLE](https://vb-audio.com/Cable/)**. Discord ve Zoom yalnızca Windows'un listesindeki mikrofonları görür ve o listeye yeni mikrofonu ancak bir sürücü ekleyebilir. ScreenPier'ın diğer özellikleri onsuz çalışır.

**Bilmen gerekenler:** VB-CABLE ScreenPier'ın parçası değildir ve **açık kaynak değildir**. VB-Audio onu bağış usulü sunar: kendin için ücretsiz kullanabilir, istersen ücret ödeyebilirsin. ScreenPier onu kendisi indirmez veya kurmaz.

**Sürücüyü bir kez kur:**

1. [VB-CABLE sayfasından](https://vb-audio.com/Cable/) Windows sürümünü indir ve ZIP'i bir klasöre çıkar.
2. `VBCABLE_Setup_x64.exe` dosyasına sağ tıkla, **Yönetici olarak çalıştır**'ı ve **Install Driver**'ı seç.
3. Bilgisayarı yeniden başlat.
4. Bilgisayarın sesi kesildiyse ses çıkışını Windows'ta yeniden kendi hoparlörün yap.

**Mikrofonu kullan:**

1. Diğer cihazın çubuğunda **Mikrofon**'a veya bilgisayarda cihazın yanındaki mikrofona bas.
2. Tarayıcıda ve bilgisayarda izin ver.
3. Discord, Zoom veya başka bir programda mikrofon olarak **CABLE Output**'u seç.

Aynı anda tek cihaz mikrofon olabilir. Açıkken cihazda sürekli **Mikrofon açık** yazar ve iki taraftan da kapatabilirsin. İzin bağlantıyla birlikte biter. Konuştuğun kişiler kendi seslerini duyarsa kulaklık kullan.

## Özellikler

- Bütün bir monitörü veya tek bir pencereyi paylaşma
- Aynı anda birden fazla paylaşım, her oturum için bir sekme
- Tablet, telefon, dizüstü ve masaüstü bilgisayarlarda çalışır, aynı anda birden fazla cihaz izleyebilir
- QR kodu okutarak veya adresi tarayıcıda açarak bağlanma
- İzleyen cihazda tam ekran, döndürme, doldurma ve dokunma kilidi çubuğu, üç farklı görünümde
- İki parmakla %400'e kadar yakınlaştırma ve nerede olduğunu gösteren küçük harita
- İzin verirsen paylaşılan monitörü dokunarak kontrol etme: tıklama, sağ tıklama, sürükleme, kaydırma ve yazma
- Bilgisayarın sesini diğer cihazdan duyma, yalnızca orada veya ikisinde birden, cihaz cihaz seçilebilir
- Ayrı bir sürücüyle diğer cihazı mikrofon olarak kullanma
- Her yeni cihaz izlemeden önce bilgisayardan onaylanır
- Bağlantı geçmişi, oturum bazında cihaz engelleme ve engeli kaldırma
- WebRTC ile düşük gecikmeli görüntü, 30 veya 60 fps'te donanımsal H.264
- İsteğe bağlı HTTPS, koyu veya açık tema
- İngilizce ve Türkçe arayüz
- Küçültülünce veya kapatılınca saatin yanındaki simgelerden paylaşmaya devam eder
- Yeni sürümleri haber verir, yalnızca sen istersen kurar

## Nasıl çalışır

| 1. Ekran veya uygulama seç | 2. Kodu okut |
|---|---|
| ![Paylaşılabilecek pencerelerin listesi](docs/images/tr/pick.png) | ![Bir oturumun QR kodu](docs/images/tr/scan.png) |
| **3. Cihazı onayla** | **Kendine göre ayarla** |
| ![Eşleşme kodunu gösteren soru](docs/images/tr/approve.png) | ![Ayarlar sayfası](docs/images/tr/settings.png) |

Ekran görüntülerinde örnek içerik kullanıldı.

### Adım adım

1. İki cihazı da **aynı ağa**, örneğin aynı Wi-Fi'a bağla. Bilgisayar aynı modeme kabloyla da bağlı olabilir. İnternet bağlantısı gerekmez.
2. ScreenPier'da yeni oturum başlat, bir monitör veya pencere seç.
3. Diğer cihazda QR kodu okut veya adresi tarayıcıda aç.
4. İki ekrandaki kodu karşılaştır ve bilgisayarda **İzin ver**'e bas.
5. Çubuğu açmak için görüntüye dokun: tam ekran, döndür, doldur ve dokunma kilidi. 5 saniye sonra yeniden gizlenir.
6. Yakınlaştırmak için iki parmağını aç (en çok %400), gezinmek için sürükle. Bilgisayarda fare tekerleğini kullan. Küçük harita 5 saniye sonra kaybolur, yakınlaştırma kalır.

   *Yakınlaştırma 0.2.0 sürümüyle geliyor.*

   ![Telefonda iki parmakla yakınlaştırma, köşede küçük harita](docs/images/tr/zoom.png)

### Bilgisayarı dokunarak kontrol etme

*0.2.0 sürümüyle geliyor.*

Sen izin verene kadar kapalıdır ve aynı anda tek cihaz kontrol edebilir. Bütün bir monitörü paylaşırken çalışır, tek pencerede çalışmaz.

1. Diğer cihazın çubuğunda **Kontrol**'e veya bilgisayarda cihazın yanındaki el simgesine bas.
2. Bilgisayarda **Kontrole izin ver**'e bas.

![Telefon kontrol istiyor, bilgisayarda soru çıkıyor](docs/images/tr/allow.png)

![Telefonda dokunulan yere bilgisayar tıklıyor, altta dört parmak hareketi](docs/images/tr/touch.png)

| Diğer cihazda | Bilgisayarda |
|---|---|
| Dokun | Tıklar |
| Basılı tut | Sağ tıklar |
| Tek parmakla sürükle | Sürükler |
| İki parmağı aynı yöne kaydır | Kaydırır |
| İki parmağı aç veya kapat | Bir şey olmaz, yalnızca görüntü yakınlaşır |

**Yazmak için:** Yazının gideceği yere dokun, sonra çubukta **Klavye**'ye bas. Cihazın kendi klavyesi açılır, görüntü de dokunduğun yere yakınlaşır. Klavyenin üstündeki sırada telefonda olmayan tuşlar durur. **Ctrl**, **Alt** veya Windows tuşuna, ardından başka bir tuşa dokununca ikisine birlikte basılır; Kopyala ve Yapıştır gibi sık kullanılan kısayollar adıyla çıkar. **Yapıştır**, bilgisayarda kopyalanmış olanı yapıştırır. Yazı, bilgisayarda o an kullanılan programa gider, penceresi başka monitörde olsa bile.

Diğer cihaz bir bilgisayarsa faresi ve klavyesi hemen çalışır. Alt+Tab ve Ctrl+W gibi bazı kısayollar o bilgisayarda veya tarayıcısında kalır.

**Güvenli mod kapalıyken şifre yazma:** Yazdıkların o zaman şifrelenmez, aynı ağdaki biri okuyabilir. Cihaz da bu uyarıyı gösterir.

Kontrol açıkken çubuğu kenardaki küçük tutamaç açar; bir köşeye veya kenarın ortasına taşımak için basılı tutup sürükle.

ScreenPier kimin kontrol ettiğini gösterir ve yanında durdurma düğmesi bulunur. Bağlantı kopunca kontrol de biter, yeniden izin vermen gerekir. Yönetici olarak çalışan programlar ve Windows'un izin ekranı diğer cihaza tepki vermez.

Durdurmak için bir cihazın yanındaki **Kes**'e, herkes için **Paylaşımı durdur**'a bas. Bağlantısı kesilen cihaz, sen yeniden izin vermeden hiçbir şey göremez.

**Bağlanmıyor mu?** Önce şunlara bak:

- İki cihaz da aynı ağda olmalı, mobil veri veya VPN kullanmamalı.
- Misafir Wi-Fi'ı olmamalı. Misafir ağları çoğu zaman cihazların birbirini görmesini engeller.
- Windows Güvenlik Duvarı, kullandığın ağ türünde ScreenPier'a izin vermeli. Windows birçok ev ağını ortak ağ sayar.

**İki ekranda aynı anda video izlerken donuyor mu?** Bu, hiçbir şey paylaşılmıyorken bile tarayıcıdan kaynaklanabilir. Brave'de gördük: ikinci ekranda canlı yayın açıkken ana ekrandaki videolar dondu. İkisinden birini başka bir tarayıcıda aç.

## Ayarlar

| Ayar | Ne yapar | Başta |
|---|---|---|
| Dil | İngilizce veya Türkçe. Diğer cihazdaki sayfa o cihazın dilini kullanır | İngilizce |
| Görünüm | Koyu, açık veya Windows ile aynı | Koyu |
| Kare hızı | 30 veya 60 fps. 60 daha akıcıdır, bilgisayarı ve ağı daha çok yorar. Yeni paylaşımlarda geçerli olur | 30 fps |
| Telefon çubuğu | İzleyen cihazdaki düğmelerin yeri: hap, kenar veya üst şerit | Hap |
| Güvenli mod | Sayfayı HTTPS ile şifreler, paylaşılan ağlar içindir. İzleyen cihazın ekranını açık tutabilmesini de sağlar. Bkz. [Güvenlik](#güvenlik) | Kapalı |
| Arka planda çalış | Küçültünce veya kapatınca pencere saatin yanına gizlenir, paylaşım sürer. Çıkmak için oradaki simgeye sağ tıkla | Açık |
| Güncellemeler | Yüklü sürümü gösterir, **Şimdi denetle** ile yenisini arar | |
| Yeni sürümleri kendiliğinden ara | Açılışta ve günde bir kez GitHub'a sorar. Bkz. [Güncellemeler](#güncellemeler) | Açık |
| İpuçları | İlk kullanımda çıkan balonları yeniden gösterir | |

## Kaynak kullanımı

Windows 11 yüklü tek bir bilgisayarda, geliştirme sürümüyle ölçüldü. RAM, WebView2 arayüzü dahil bütün ScreenPier işlemlerinin özel belleğidir. CPU, işlemcinin tamamına göre orandır.

| Durum | RAM | CPU |
|---|---|---|
| Paylaşım yok, ana sayfa açık | yaklaşık 115 MB | yaklaşık %0,3 |
| Paylaşım açık, bağlı cihaz yok | yaklaşık 140 MB | %1'in altında |
| Aynısı, pencere gizli | yaklaşık 105 MB | yaklaşık %0,1 |
| Bir pencere 1080p, 30 fps ile bir cihaza yayınlanıyor | yaklaşık 165 MB | yaklaşık %1,5 |
| Aynısı, 60 fps | yaklaşık 170 MB | yaklaşık %2,5 |
| 30 fps yayın, pencere gizli | yaklaşık 140 MB | yaklaşık %0,8 |

Kareler ekran kartında ölçeklenir, dönüştürülür ve sıkıştırılır, bu da yalnızca bir cihaz izlerken yapılır. Her durum 10 saniye ölçüldü. Bir telefona 60 fps ile 18 dakikalık yayında işlemci yaklaşık %2'de kaldı, bellek kullanımı artmaya devam etmedi.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/tr/data-use-dark.png">
  <img src="docs/images/tr/data-use-light.png" width="760" alt="Ekran durgunken, yazı yazarken, kaydırırken ve video oynarken bir cihaza gönderilen veri">
</picture>

Yayın cihaz başına 60 fps'te en çok 12 Mbit/s, 30 fps'te 8 Mbit/s hedefler; kısa süreli bunu aşabilir. Sade görüntü daha az, durgun görüntü neredeyse hiç veri harcamaz. Grafik, yukarıdaki bilgisayarda alınmış tek bir kayıttır. Bu veri yerel ağında kalır, internet bağlantını kullanmaz.

## Hangi cihazlar ikinci ekran olabilir

| Cihaz | Nasıl bağlanır |
|---|---|
| Tablet veya telefon | QR kodu kamerayla okut |
| Boşta duran dizüstü veya masaüstü bilgisayar | ScreenPier'da **Adresi kopyala**'ya bas, adresi o bilgisayara gönder ve tarayıcıda aç |

İzleyen cihazda Android, iOS, Windows, macOS veya Linux gibi herhangi bir sistem olabilir. Windows yalnızca ekranını paylaşan bilgisayarda gerekir. Tam ekran ve döndürme tarayıcıya bağlıdır; iPhone görüntüyü kendi video oynatıcısında açar.

## Başka bir cihazı fazladan monitör olarak kullanma

ScreenPier, Windows'ta zaten var olan monitörleri paylaşır. Fazladan bir monitör için şunlardan **birini** kullan:

- **Sanal ekran sürücüsü:** Ayrı bir açık kaynak proje (MIT) olan [Virtual Display Driver](https://github.com/VirtualDrivers/Virtual-Display-Driver)'ı kur. Kurulum yönetici izni ister.
- **Dummy plug:** Windows'a monitör takılıymış gibi gösteren küçük bir HDMI veya DisplayPort adaptörü. Yazılım gerekmez.

Sonra **Win + P** tuşlarına basıp **Genişlet**'i seç. Windows ekran ayarlarında yeni monitörü **1920×1080** ve **60 Hz** yap; ScreenPier en çok 1080p ve 60 fps gönderir, daha yükseği yalnızca bilgisayarını yorar. Yeni monitörü ScreenPier'da paylaş ve pencereleri oraya sürükle. Yeni monitörü dokunarak kullanmak için [Bilgisayarı dokunarak kontrol etme](#bilgisayarı-dokunarak-kontrol-etme) bölümüne bak.

## Güvenlik

Görüntü her zaman WebRTC ile şifrelenir. Bağlantının nasıl kurulduğu **güvenli moda** bağlıdır (Ayarlar'da, başta kapalı):

- **Kapalı:** Sayfa ve bağlantı kurulumu düz HTTP kullanır. Aynı ağdaki biri bunları okuyabilir veya değiştirebilir. Onaylı bir cihazın gönderdiklerini kopyalayarak **onay almadan** o cihaz gibi bağlanabilir. Bunu yalnızca evindeki Wi-Fi gibi güvendiğin ağlarda kullan.
- **Açık:** Yalnızca HTTPS kabul edilir. ScreenPier kendi sertifikasını oluşturur, bu yüzden diğer cihaz ilk bağlantıda uyarı gösterir. Bu mod dinlenmeye karşı korur. Araya giren bir saldırgana karşı ise ancak uyarıyı kabul etmeden önce sertifikanın parmak izini Ayarlar'da gösterilenle karşılaştırırsan korur.

Her iki durumda da yeni bir cihaz izlemeden önce bilgisayar sana sorar. Güvenli mod kapalıyken bu soru, ağını dinleyebilen birini durdurmaz.

Bir cihazın bilgisayarı kontrol etmesi için ikinci bir izin gerekir. Bu izin yalnızca o bağlantıya aittir, yani cihazın gönderdiklerini kopyalamak izni almaya yetmez. Ama güvenli mod kapalıyken aynı ağdaki biri yazdıklarını okuyabilir, trafiği değiştirebilen biri de kontrolü elinde tutan bağlantı üzerinden tıklama ve tuş gönderebilir. **Başkalarıyla paylaştığın bir ağda kontrole izin vermeden önce güvenli modu aç.** Kontrolü alan kişi, senin fare ve klavyeyle yapabildiğin neredeyse her şeyi yapabilir.

## Şeffaflık

ScreenPier'da hesap, reklam, analiz ve bize ait bir sunucu yoktur. Görüntün, yerel ağın üzerinden bilgisayarından doğrudan onayladığın cihazlara gider.

**Nereye bağlanır**

| Bağlantı | Ne zaman | Karşı taraf ne öğrenir |
|---|---|---|
| Ağında bu adresi açan cihazlar | Uygulama açıkken 8765 ve 8766 portlarını dinler (doluysa boş başka portları) | Onaydan önce: yalnızca eşleşme kodunu gösteren bir sayfa. Onaydan sonra: paylaştığın görüntü ve açarsan sesi |
| Yeni sürüm aramak için GitHub | Açılışta ve günde bir kez. Ayarlar'dan kapatılabilir, o zaman yalnızca **Şimdi denetle**'ye basınca | IP adresin ve güncelleyicinin sorduğu. Kimlik, ayar veya kullanım verisi gönderilmez |
| Yeni sürümü indirmek için GitHub | Yalnızca **Güncelle**'ye bastıktan sonra | Aynısı |
| Web tarayıcın | Yalnızca uygulamadaki bir bağlantıya tıklayınca | Açtığın sayfa ne görüyorsa |

Pencereyi bir Windows bileşeni olan Microsoft Edge WebView2 çizer. Bilgisayarda yoksa kurulum programı onu Microsoft'tan indirir. WebView2, Microsoft'un kendi gizlilik koşullarına tabidir ve ne gönderdiğini ScreenPier kontrol etmez.

**Ne yapabilir, ne yapamaz**

- Yalnızca seçtiğin monitörü veya pencereyi yakalar, görüntüyü yalnızca onaylı bir cihaz izlerken sıkıştırır. Pencerede paylaşılabilecek ekranların küçük önizlemeleri de görünür, bunlar bilgisayarda kalır.
- Kayıt yapmaz, görüntüyü ve sesi diske yazmaz.
- Sesi ancak sen ses gönderen bir seçeneği seçersen ve onaylı bir cihaz dinliyorsa alır.
- Bilgisayarın kendi mikrofonundan hiç kayıt almaz. Başka bir cihazın mikrofonundan yalnızca sen izin verdiğin sürece ses alır ve onu yalnızca sanal kabloya çalar. ScreenPier bu sesi ağının dışına göndermez; ne olacağına mikrofonu seçtiğin program karar verir.
- **Yalnızca cihazlar** seçiliyken hoparlörü Windows'ta sessize alır, sonra geri açar. Senin kapattığın hoparlör kapalı kalır.
- Başka bir cihaz fareyi ve klavyeyi ancak sen izin verirsen kullanabilir. Aynı anda tek cihaz kontrol edebilir ve izin yalnızca bağlı kaldığı sürece geçerlidir. ScreenPier bunu sürekli gösterir, tek tıkla durdurabilirsin.
- Yönetici hakları olmadan çalışır. Yalnızca güvenlik duvarı kuralını silmek yönetici izni ister.
- Windows ile birlikte başlamaz.
- Bağlantı geçmişi bellekte tutulur ve oturum bitince silinir.

Bilgisayarında neleri sakladığı ve bunların nasıl silineceği [Kaldırma](#kaldırma) bölümünde. Bilinen zayıf noktalar [Güvenlik](#güvenlik) bölümünde ve [Known limits](docs/architecture.md#known-limits) (İngilizce) sayfasında.

## Güncellemeler

Yeni bir sürüm çıkınca pencerenin üstünde **Yeni sürüm** düğmesi belirir ve nelerin değiştiğini gösterir. Sen **Güncelle**'ye basmadan hiçbir şey indirilmez veya kurulmaz. Basınca uygulama yeniden başlar, paylaşım durur, ayarların kalır.

Her güncelleme, yalnızca projenin sahibinde bulunan bir anahtarla imzalanır. Uygulama, imzası tutmayan veya başka bir sürüm için imzalanmış dosyayı reddeder.

### İndirilen dosyayı kontrol etme

ScreenPier'ı yalnızca bu deponun [Releases](https://github.com/kaanmengutay/screenpier/releases) sayfasından indir. Her sürümde bir `SHA256SUMS.txt` dosyası bulunur. PowerShell'de şu komut aynı değeri göstermelidir:

```powershell
Get-FileHash .\ScreenPier_0.1.0_x64-setup.exe
```

Bu, dosyanın sürüm sayfasındaki dosya olduğunu gösterir. Hazır bir dosyaya güvenmek istemezsen [kaynaktan derle](#kaynaktan-derleme).

### Windows kurulum dosyası için uyarı veriyor

Kurulum dosyasında Windows kod imzalama sertifikası yok, çünkü bu sertifikalar her yıl ücretli. Bu yüzden Windows yayıncıyı tanımıyor ve şunlardan biriyle karşılaşabilirsin:

- **Tarayıcı**, dosyanın yaygın olarak indirilmediğini söyler. Dosyayı saklamayı seçebilirsin.
- **"Windows kişisel bilgisayarınızı korudu"** (SmartScreen): Dosyayı yukarıda anlatıldığı gibi kontrol et, sonra **Ek bilgi → Yine de çalıştır**'ı seç.
- Windows 11'deki **Akıllı Uygulama Denetimi** kurulumu tamamen engelleyebilir ve devam etme seçeneği sunmaz. Lütfen bu korumayı yalnızca ScreenPier için kapatma.

Yukarıda anlatılan güncelleme imzası bundan farklıdır: Uygulama güncellemeleri onunla kontrol eder, Windows ona bakmaz.

## Kaldırma

Windows'ta **Ayarlar → Uygulamalar → Yüklü uygulamalar** bölümünü aç, ScreenPier'ı bul ve **Kaldır**'ı seç. ScreenPier açıksa kaldırma programı onu kapatmak için sorar, sildiği her dosyayı da listeler. ScreenPier'ın bilgisayara koyduğu her şey şunlardır:

| Ne | Nerede | Ne zaman silinir |
|---|---|---|
| Program | `%LOCALAPPDATA%\ScreenPier` | her zaman |
| Kısayollar | masaüstü, Başlat menüsü | her zaman |
| Güvenli mod ayarı, sertifikası ve özel anahtarı; hoparlör susturulmuşken hangisi olduğunun notu | `%APPDATA%\io.github.kaanmengutay.screenpier` | **Ayarlarımı, sertifikamı ve önbelleği de sil** işaretliyse (başta işaretlidir) |
| Dil, tema ve diğer seçimler, tarayıcı önbelleği | `%LOCALAPPDATA%\io.github.kaanmengutay.screenpier` | aynı |
| Kayıt defteri girdileri | `HKCU\Software\kaanmengutay\ScreenPier` | aynı |
| Yüklü uygulamalar listesindeki kayıt | kayıt defteri | her zaman |
| İndirilen güncellemeler | `%TEMP%\ScreenPier-…-updater-…` | her zaman |
| İzin verdiysen güvenlik duvarı kuralı | Windows Güvenlik Duvarı | **Evet** dersen; yönetici izni ister |

Şunlar ScreenPier'ın parçası olmadığı için kalır:

- Başka uygulamaların da kullandığı bir Windows bileşeni olan WebView2.
- Kurduysan sanal ekran sürücüsü veya VB-CABLE. Onları ayrıca kaldır.
- Çalıştırdığın programlar hakkında Windows'un kendi tuttuğu izler.
- İzleyen cihazda: çubuk seçimleri ve rastgele bir cihaz anahtarı, tarayıcının bilgisayarının adresi için tuttuğu verilerde. Çubuk tutamacının yeri yalnızca oturum boyunca, o tarayıcı sekmesinde tutulur: oturum bitince veya sekme kapanınca silinir, yeni oturum eskisini kullanmaz. Yakınlaştırma oranı saklanmaz. Sertifikayı kabul ettiysen veya sayfayı ana ekrana eklediysen bunları o cihazdan sil.

Pencere açmadan kaldırmak için `"%LOCALAPPDATA%\ScreenPier\uninstall.exe" /S /DELETEAPPDATA` komutunu çalıştır. O sırada soruları yanıtlayacak kimse olmadığı için güvenlik duvarı kuralı kalır.

## Kaynaktan derleme

[Node.js](https://nodejs.org), [Rust](https://rustup.rs) ve Windows'ta Windows SDK ile birlikte Visual Studio C++ Build Tools gerekir.

```sh
npm install
npm run tauri dev    # geliştirme sürümünü çalıştırır
npm run tauri build  # kurulum dosyasını derler (güncelleme imzası olmadan)
npm run check        # tipler, biçim, lint ve testler
```

## Katkıda bulunma

Hata mı buldun, fikrin mi var? Türkçe veya İngilizce bir [issue](https://github.com/kaanmengutay/screenpier/issues/new/choose) aç. Güvenlik açıklarını gizlice bildir, bkz. [SECURITY.md](SECURITY.md). Kodu değiştirmek istersen [CONTRIBUTING.md](CONTRIBUTING.md) ile başla. [docs/architecture.md](docs/architecture.md) parçaların nasıl birleştiğini, [docs/test-scenarios.md](docs/test-scenarios.md) neyin test edileceğini anlatır. İnsanlar ve yapay zekâ ajanları için kurallar [AGENTS.md](AGENTS.md) dosyasındadır. Bu belgeler İngilizcedir.

## Yol haritası

- macOS ve Linux desteği

## Lisans

[MIT](LICENSE)

Uygulamayla gelen [Geist](https://github.com/vercel/geist-font) yazı tipleri [SIL Open Font License](src/fonts/OFL.txt) ile lisanslanmıştır.

ScreenPier, [Deskreen](https://github.com/pavlobu/deskreen)'in arkasındaki fikirden ilham aldı ve sıfırdan yazıldı, onunla ortak kodu yoktur.
