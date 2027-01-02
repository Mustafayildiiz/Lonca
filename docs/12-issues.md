---
title: "Issue Listesi"
tags:
  - proje/lonca
  - tur/dokuman
created: 2027-01-01
updated: 2027-01-01
---

⬆️ [[Lonca]]

# Issue Listesi

100 issue. Her biri tek PR ve kendi testleriyle biter. Faz 1–4'ün 62 issue'su 2027-01-01'de GitHub'da açıldı; numarası her issue'nun başında yazar. Faz 5–7'nin 38 issue'su sonra açılır: önce o fazın denemesi, sonucu gelince güncellenmiş hâliyle diğerleri. Açılan issue'nun güncel hâli GitHub'dadır.

| Faz | Issue sayısı |
|---|---|
| Faz 1: İskelet ve denemeler | 7 |
| Faz 2: Bağlantı ve kurallar | 18 |
| Faz 3a: Onay ve çalışma modu | 17 |
| Faz 3b: Sorular | 4 |
| Faz 3c: Mesaj | 2 |
| Faz 4: Kayıt ekranı ve harita | 14 |
| Faz 5: Kullanım ve yeni agent'lar | 16 |
| Faz 6: Telefon | 15 |
| Faz 7: Terminal | 7 |

## Ortak kurallar
- Bağımlı olduğu issue kapanmadan iş başlamaz. Bağımlılıkta yazmayan ama kapsamda gereken bir eksik çıkarsa issue'da sorulur.
- **Deneme issue'ları:** deneme kodu `main` dalına girmez. Temizlenmiş olay örnekleri `fixtures/` altına PR ile girer. Sonuç önce kasada "Kararlar" belgesine yazılır, ayrı `docs:` PR'ı ile gelir; bu PR birleşmeden bağımlı iş başlamaz. Fixture yoksa issue'yu `docs:` PR'ı kapatır.
- **Denetim issue'ları:** kod üretmez. Sonuç issue'ya yazılır, bulunan her hata ayrı issue olur; engelleyenler kapanmadan faz kapanmaz.
- `elle` etiketi: gerçek agent, hesap, telefon ya da kullanıcı kararı gerekir.
- Arayüz issue'larında açık ve koyu ekran görüntüsü, iki dil, boş, yükleniyor ve hata durumları her zaman gerekir; ayrıca yazılmaz.
- Faz 5, 6 ve 7 birbirine bağlı değildir. İçerikleri S2, S3, S6 ve S7 sonucuna göre güncellenir.
- S11'de hiçbir yol çalışmazsa Faz 3c, Faz 7'ye taşınır; kontrol noktasının (F4-09) bağımlılığı F3b-04 olur, haritadaki mesaj bölümü (F4-12) ve telefondan mesaj (F6-13) ertelenir.
- Faz 2, 3a ve 4'te birbirine bağlı olmayan işler ayrı oturumlarda aynı anda yürüyebilir. Faz 3b ve 3c, Faz 4'ün ilk yarısıyla birlikte ilerleyebilir.

# Faz 1: İskelet ve denemeler

## F1-01 [Faz 1] Çalışan iskelet ve CI

Etiketler: `faz/1`, `tur/altyapi`, `alan/altyapi`, `elle` · Milestone: Faz 1: İskelet ve denemeler · GitHub: [#1](https://github.com/Mustafayildiiz/Lonca/issues/1)

### Amaç
Hook'tan gelen bir olayın uçtan uca ekranda göründüğü en küçük uygulamayı ve her PR'ı denetleyen CI'ı kurmak.

### İlgili kurallar
R51

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/03-technical-architecture.md`: "Temel yaklaşım", "Yığın", "Klasör yapısı", "Yerel dosyalar"
- `docs/08-api-contract.md`: "Hook kanalı"
- `docs/11-development-workflow.md`: "CI", "Geliştirme güvenliği"

### Kapsam
- Rust çalışma alanı: `lonca-core`, `lonca-adapters`, `lonca-store`, `lonca-hook`, `src-tauri`; `ui/` altında React, TypeScript, Vite, Tailwind
- `lonca-hook.exe` stdin'deki olayı adlandırılmış kanala gönderir; çekirdek NO_DECISION döndürür
- Geçici geliştirici görünümü: gelen olayın türü, araç adı ve saati. F2-15 bunu kaldırır
- ts-rs ile tip üretimi
- Geliştirme sürümüne ayrı veri klasörü, kanal adı ve portlar
- GitHub Actions: Rust, arayüz, tip eşitliği, bağımlılık açığı, lisans ve gizli anahtar taraması

### Kapsam dışı
- Kural, maskeleme, veritabanı, tema. Maskeleme olmadığı için girdi ve çıktı ekrana ya da diske yazılmaz
- Kurulum paketi (F4-07)

### Kabul kriterleri
- [ ] Testte `lonca-hook.exe` ile gönderilen olay arayüzde görünür
- [ ] Geçici klasördeki projede gerçek Claude Code'un bir olayı ekranda görünür; kullanıcı düzeyindeki ayara yazılmaz
- [ ] AGENTS.md'deki bütün komutlar çalışır ve CI'da yeşildir
- [ ] Repodaki tipler Rust tiplerinden farklıysa CI kırmızı olur
- [ ] Lonca kapalıyken hook hata vermeden NO_DECISION ile biter
- [ ] Kullanıcıyla birlikte elle yapılır; yapılamayan adım sonuçta açıkça yazılır

### Bağımlılıklar
Yok

## F1-02 [Faz 1] S1 denemesi: hook bekletme ve izin modları

Etiketler: `faz/1`, `tur/deneme`, `alan/hook`, `elle` · Milestone: Faz 1: İskelet ve denemeler · GitHub: [#2](https://github.com/Mustafayildiiz/Lonca/issues/2)

### Amaç
Ürünün temel varsayımını sınamak: hook yaklaşık 9 dakika bekleyip kararını her izin modunda uygulatabiliyor mu?

### İlgili kurallar
R25, R26, R54

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/03-technical-architecture.md`: "Bir işlemin yolu", "Hook çalışmazsa", "En düşük sürümler", "Önce denenecek varsayımlar"
- `docs/09-decisions.md`

### Çalışma biçimi
- Deneme kodu `main` dalına girmez. Temizlenmiş olay örnekleri `fixtures/` altına PR ile girer.
- Sonuç kasadaki "Kararlar" belgesine yazılır ve ayrı `docs:` PR'ı ile gelir; repodaki `docs/` elle düzenlenmez. Bu PR birleşmeden bağımlı iş başlamaz. Fixture yoksa issue'yu bu PR kapatır.

### Kapsam
- İskeletten bağımsız, sahte hook programı; 10 ve 540 saniye bekleme
- Her izin modunda `allow`, `deny` ve `ask`; program silinmiş, çökmüş ve zaman aşımına uğramış
- `ask` sonrası `PermissionRequest` gelip gelmediği; 600 saniyeden uzun sürenin kabulü

### Kapsam dışı
- Ürün kodu

### Kabul kriterleri
- [ ] Ret ve hata durumunda hiçbir modda komut çalışmaz. Sağlanmazsa Faz 2 başlamaz, plan yeniden değerlendirilir
- [ ] Mod × yanıt × süre tablosu, Claude Code sürümüyle birlikte PR'da yazılıdır
- [ ] Gelen olaylar temizlenmiş fixture olarak eklenir
- [ ] Kullanıcıyla birlikte elle yapılır; yapılamayan adım sonuçta açıkça yazılır

### Bağımlılıklar
Yok

## F1-03 [Faz 1] S5 ve S10 denemeleri: telemetri ve tur olayları

Etiketler: `faz/1`, `tur/deneme`, `alan/adaptor`, `elle` · Milestone: Faz 1: İskelet ve denemeler · GitHub: [#3](https://github.com/Mustafayildiiz/Lonca/issues/3)

### Amaç
Faz 2'nin dayandığı telemetri, görev ve tur sonu olaylarını tek oturumda doğrulamak.

### İlgili kurallar
R4, R10, R38, R40, R65

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/03-technical-architecture.md`: "Alt agent bağları", "Önce denenecek varsayımlar", "Agent yetenekleri"
- `docs/08-api-contract.md`: "OTLP alıcısı"
- `docs/09-decisions.md`
- `docs/04-database-design.md`: "Oturum durumu"

### Çalışma biçimi
- Deneme kodu `main` dalına girmez. Temizlenmiş olay örnekleri `fixtures/` altına PR ile girer.
- Sonuç kasadaki "Kararlar" belgesine yazılır ve ayrı `docs:` PR'ı ile gelir; repodaki `docs/` elle düzenlenmez. Bu PR birleşmeden bağımlı iş başlamaz. Fixture yoksa issue'yu bu PR kapatır.

### Kapsam
- Küçük bir alıcıyla log ve metrikleri yakalama; JSON ve protobuf
- Ana agent, doğrudan alt agent ve iki düzeyli alt agent senaryosu
- Gizli başlığın (`x-lonca-token`) gönderildiğinin denenmesi
- `UserPromptSubmit` olayında kullanıcının görevini zamanlanmış görev, alt agent raporu ve başka oturum mesajından ayırma
- `continue: false` sonrası gelen tur sonu olayı; `background_tasks` ve `session_crons` içeriği
- Durdurulan alt agent'ın raporunun hangi sırayla geldiği

### Kapsam dışı
- Kalıcı OTLP alıcısı (F2-16)

### Kabul kriterleri
- [ ] Token, maliyet, oturum kimliği ve `parent_agent_id` alanlarının adı ve gecikmesi yazılıdır
- [ ] Temizlenmiş örnek gövdeler `fixtures/` altındadır
- [ ] Her girdi türü için ayırt edici alan ya da "ayrılamıyor" yazılıdır
- [ ] Olay sıraları temizlenmiş fixture olarak eklenir
- [ ] Kullanıcıyla birlikte elle yapılır; yapılamayan adım sonuçta açıkça yazılır

### Bağımlılıklar
Yok

## F1-04 [Faz 1] S8 denemesi: Bash ve PowerShell ayrıştırıcıları

Etiketler: `faz/1`, `tur/deneme`, `alan/cekirdek` · Milestone: Faz 1: İskelet ve denemeler · GitHub: [#4](https://github.com/Mustafayildiiz/Lonca/issues/4)

### Amaç
İki tree-sitter ayrıştırıcısının kötü niyetli girdiyi fark ettirmeden geçirmediğini görmek.

### İlgili kurallar
R15

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/03-technical-architecture.md`: "Komut ayrıştırma", "Önce denenecek varsayımlar"
- `docs/07-test-strategy.md`: "Kötü niyetli girdi"
- `docs/09-decisions.md`

### Çalışma biçimi
- Deneme kodu `main` dalına girmez. Temizlenmiş olay örnekleri `fixtures/` altına PR ile girer.
- Sonuç kasadaki "Kararlar" belgesine yazılır ve ayrı `docs:` PR'ı ile gelir; repodaki `docs/` elle düzenlenmez. Bu PR birleşmeden bağımlı iş başlamaz. Fixture yoksa issue'yu bu PR kapatır.

### Kapsam
- Test Stratejisi'ndeki her kaçış türü için Bash ve PowerShell örnekleri; liste `fixtures/` altında kalır
- Sonuç: çözümlendi, hatalı ya da belirsiz

### Kapsam dışı
- Risk seviyesi verme (F2-06, F2-07)

### Kabul kriterleri
- [ ] Hiçbir kötü niyetli örnek "kesin çözümlendi ve zararsız" çıkmaz
- [ ] Windows'ta iki ayrıştırıcı da derlenir
- [ ] Olumsuzsa izinli komut listesi yolu 09'a yazılır ve F2-05 ona göre değişir

### Bağımlılıklar
Yok

## F1-05 [Faz 1] S9 denemesi: harita, cam ve özel başlık çubuğu

Etiketler: `faz/1`, `tur/deneme`, `alan/arayuz`, `elle` · Milestone: Faz 1: İskelet ve denemeler · GitHub: [#5](https://github.com/Mustafayildiiz/Lonca/issues/5)

### Amaç
Haritanın ve camın gerçek Tauri penceresinde akıcı çalıştığını ölçmek.

### İlgili kurallar
R60, R64

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/03-technical-architecture.md`: "Önce denenecek varsayımlar"
- `docs/05-ui-ux-guidelines.md`: "Cam", "Hareket", "Biçim"
- `docs/09-decisions.md`

### Figma kareleri
- E1-12 Oturumlar, kalabalık: `36:5663`
- E1-02 Oturumlar, Harita koyu: `23:327`

### Çalışma biçimi
- Deneme kodu `main` dalına girmez. Temizlenmiş olay örnekleri `fixtures/` altına PR ile girer.
- Sonuç kasadaki "Kararlar" belgesine yazılır ve ayrı `docs:` PR'ı ile gelir; repodaki `docs/` elle düzenlenmez. Bu PR birleşmeden bağımlı iş başlamaz. Fixture yoksa issue'yu bu PR kapatır.

### Kapsam
- 50 satırı açık harita: (a) camsız, (b) camlı; `prototip/` başlangıç olarak kullanılır
- Kare hızı, en uzun kare ve boştayken işlemci ölçümü
- Özel başlık çubuğunda Windows yerleşim menüsü

### Kapsam dışı
- Kalıcı harita bileşeni

### Kabul kriterleri
- [ ] (a) ve (b) için ölçümler ve bilgisayarın özellikleri yazılıdır; ölçüt: en az 50 kare/sn, tek kare en çok 100 ms, boşta en çok %2
- [ ] Yerleşim menüsünün açılıp açılmadığı yazılıdır; açılmıyorsa kullanıcıya sorulur
- [ ] Kullanıcıyla birlikte elle yapılır; yapılamayan adım sonuçta açıkça yazılır

### Bağımlılıklar
Bağımlı: F1-01

## F1-06 [Faz 1] S11 ve S12 denemeleri: mesaj, soru, plan ve form

Etiketler: `faz/1`, `tur/deneme`, `alan/hook`, `elle` · Milestone: Faz 1: İskelet ve denemeler · GitHub: [#6](https://github.com/Mustafayildiiz/Lonca/issues/6)

### Amaç
Terminaldeki oturuma mesaj göndermenin ve soruları hook'tan cevaplamanın çalışan yolunu bulmak.

### İlgili kurallar
R74, R75, R76

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/03-technical-architecture.md`: "Soruya cevap ve mesaj", "Önce denenecek varsayımlar", "Hook çalışmazsa"
- `docs/09-decisions.md`

### Çalışma biçimi
- Deneme kodu `main` dalına girmez. Temizlenmiş olay örnekleri `fixtures/` altına PR ile girer.
- Sonuç kasadaki "Kararlar" belgesine yazılır ve ayrı `docs:` PR'ı ile gelir; repodaki `docs/` elle düzenlenmez. Bu PR birleşmeden bağımlı iş başlamaz. Fixture yoksa issue'yu bu PR kapatır.

### Kapsam
- Üç yol: `Stop` hook'u, oturumun mesaj kanalı, `asyncRewake`
- Oturum durumları: yeni açılmış, Esc ile kesilmiş, hatayla bitmiş, 15 dakika boşta, Lonca yeniden başlamış
- Art arda 10 mesaj; kullanıcı aynı anda terminalde yazarken
- `AskUserQuestion`: tek ve çok seçim, etiketinde virgül olan seçenek, "Diğer" metni
- `ExitPlanMode` ve `/plan`; onaylanan planın geçtiği izin modu
- MCP formu: kabul, ret, bağlantı isteği
- NO_DECISION sonrası `PermissionRequest` gelip gelmediği; her izin modu

### Kabul kriterleri
- [ ] Yol × durum tablosu, mesajın kullanıcı görevi sayılıp sayılmadığı ve `UserPromptSubmit` gelip gelmediği yazılıdır
- [ ] Seçilen yol K36'nın sonucu olarak 09'a yazılır. Hiçbiri çalışmazsa Faz 3c, Faz 7'ye taşınır
- [ ] Kanal belirteci fixture'da ve raporda bulunmaz
- [ ] Biçim × mod tablosu yazılıdır; çalışmayan biçim "terminale bırakılır" diye işaretlenir
- [ ] Her biçim için temizlenmiş fixture vardır
- [ ] Kullanıcıyla birlikte elle yapılır; yapılamayan adım sonuçta açıkça yazılır

### Bağımlılıklar
Yok

## F1-07 [Faz 1] Fixture düzeneği, sahte agent ve gecikme ölçümü

Etiketler: `faz/1`, `tur/altyapi`, `alan/altyapi` · Milestone: Faz 1: İskelet ve denemeler · GitHub: [#7](https://github.com/Mustafayildiiz/Lonca/issues/7)

### Amaç
Gerçek agent olmadan olay oynatabilmek ve hook'un agent'ı yavaşlatıp yavaşlatmadığını ölçmek.

### İlgili kurallar
R8, R52

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/07-test-strategy.md`: "İlke", "Katmanlar", "Başarım"
- `docs/11-development-workflow.md`: "Geliştirme güvenliği"
- `docs/03-technical-architecture.md`: "Bir işlemin yolu"

### Kapsam
- `fixtures/` düzeni: agent, sürüm ve senaryo
- Olayları sırasıyla oynatan ve dönen yanıtı doğrulayan test yardımcısı
- Her test için geçici kullanıcı klasörü, veri klasörü ve kanal adı
- Fixture'da kullanıcı adı, yol ya da anahtar kalmışsa CI'da uyarı veren denetim
- 200 ardışık çağrıyı ölçen komut; p50, p95, en yüksek
- CI'da yalnızca raporlama, eşik yok

### Kabul kriterleri
- [ ] Bir senaryo testte uçtan uca oynar
- [ ] İki test aynı anda çalışınca birbirini etkilemez
- [ ] Testler gerçek kullanıcı klasörüne yazmaz
- [ ] Geliştirme bilgisayarındaki p95 PR'da yazılıdır; 150 ms'yi aşıyorsa nedeni ve önerisi yazılır
- [ ] Aynı ölçüm F2-09 sonrasında yinelenebilir

### Bağımlılıklar
Bağımlı: F1-01

# Faz 2: Bağlantı ve kurallar

## F2-01 [Faz 2] Tema, çeviri düzeni ve ortak bileşenler

Etiketler: `faz/2`, `tur/ozellik`, `alan/arayuz` · Milestone: Faz 2: Bağlantı ve kurallar · GitHub: [#8](https://github.com/Mustafayildiiz/Lonca/issues/8)

### Amaç
Bütün ekranların kullanacağı belirteçleri, yazı tiplerini, iki dili ve ortak parçaları hazırlamak.

### İlgili kurallar
R50, R51

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/05-ui-ux-guidelines.md`: "Renk", "Yazı", "Biçim", "Figma", "Durum metinleri", "Kalite kuralları", "Her ekranda tasarlanacak durumlar", "Kaçınılacaklar"

### Figma kareleri
- Tasarım sistemi açık `25:2`, koyu `25:671`; Bütün bileşenler açık `28:1941`, koyu `28:3038`

### Kapsam
- Renk, kol rengi, boşluk, köşe ve ölçü belirteçleri; açık ve koyu tema
- Instrument Sans ve Sometype Mono pakete gömülü; lisans metinleriyle
- i18next, `tr.json` ve `en.json`; ilk açılışta sistem dili
- İki dil dosyasının anahtarlarını karşılaştıran test
- Düğme, metin bağlantısı, hap, alan, seçim, pencere; boş, yükleniyor ve hata durumu

### Kapsam dışı
- Dil ve tema seçme ekranı (F2-03)
- Yalnızca sonraki fazlarda gereken bileşenler (kart, kol, soru alanları)

### Kabul kriterleri
- [ ] İlk açılışta sistem dili seçilir, desteklenmeyen dilde İngilizce açılır (R50)
- [ ] Telefon bildirimi kapalıyken Lonca dışarıya istek yapmaz; yazı tipleri paketten yüklenir (R51). Not: bu issue'da yazı tipleri ve dışarıya istek olmaması; telefon bölümü F6-14
- [ ] Belirteç adları Figma'daki web karşılıklarıyla aynıdır
- [ ] Metin renkleri iki temada en az 4,5:1 kontrast verir
- [ ] Bileşen adları ve `data-testid` değerleri Figma ile aynıdır
- [ ] Her bileşen klavyeyle çalışır, odak halkası görünür ve axe hatasızdır
- [ ] Açık ve koyu ekran görüntüleri PR'dadır

### Bağımlılıklar
Bağımlı: F1-01, F1-02

## F2-02 [Faz 2] Veritabanı şeması ve migration

Etiketler: `faz/2`, `tur/ozellik`, `alan/veri` · Milestone: Faz 2: Bağlantı ve kurallar · GitHub: [#9](https://github.com/Mustafayildiiz/Lonca/issues/9)

### Amaç
Kaydın güvenle büyüyebileceği SQLite temelini kurmak.

### İlgili kurallar
R30

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/04-database-design.md`: "Sabit değerler", "Tablolar", "Saklama", "Kaybolma ve yedek"

### Kapsam
- `projects`, `connections`, `sessions`, `agents`, `events`, `events_fts`, `rules`, `disabled_builtin_rules`, `settings`
- WAL, `foreign_keys`, `secure_delete`; `user_version` ile migration
- Migration öncesinde `VACUUM INTO` ile yedek

### Kapsam dışı
- `approvals` (F3a-01), `agent_links` (F4-05), `usage` ve `app_runs` (F5-03), `devices` (F6-02)
- Günlük yedek ve geri yükleme (F4-04)

### Kabul kriterleri
- [ ] Boş ve bir önceki sürümdeki veritabanı açılışta güncellenir
- [ ] Migration yarıda kalırsa eski veri bozulmaz, yedek durur
- [ ] Aynı olay kimliği ikinci kez yazılmaz

### Bağımlılıklar
Bağımlı: F1-01, F1-02

## F2-03 [Faz 2] Pencere kabuğu ve Ayarlar ekranı

Etiketler: `faz/2`, `tur/ozellik`, `alan/arayuz` · Milestone: Faz 2: Bağlantı ve kurallar · GitHub: [#11](https://github.com/Mustafayildiiz/Lonca/issues/11)

### Amaç
Ekranlar arası gezinmeyi kurmak; dil, tema ve otomatik başlatmayı ayarlatmak.

### İlgili kurallar
R50, R51

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/05-ui-ux-guidelines.md`: "Biçim", "Cam", "Hareket", "Kalite kuralları", "Figma", "Masaüstü ekranları"
- `docs/03-technical-architecture.md`: "Yığın"
- `docs/04-database-design.md`: "Tablolar"
- `docs/08-api-contract.md`: "Masaüstü komutları (Tauri)"

### Figma kareleri
- E1-08 Oturumlar, oturum yok: `36:3403`
- E1-05 Oturumlar, dar 960: `36:5077`
- E1-06 Oturumlar, dar İngilizce: `36:5370`
- E9-01 Ayarlar, açık: `43:11523`
- E9-02 Ayarlar, koyu: `43:11668`
- E9-05 Ayarlar, kaydedilemedi: `43:12130`
- E9-06 Ayarlar, dar: `43:12281`
- E9-07 Ayarlar, yükleniyor: `50:14705`
- E1-03 ve E1-04 dışındaki E1 kareleri harita görünümünde çizilmiştir. Bu aşamada harita yoktur: kartı, metni ve uyarıyı kareden, yerleşimi Liste karesinden (E1-03 `36:2276`) al.

### Kapsam
- Başlık çubuğu, küçült, büyüt, kapat; en küçük pencere 960×640
- Üst menü; sığmayanlar "Diğer" menüsünde; yalnızca yazılmış ekranlar görünür
- Menü camı, S9 sonucuna göre; saydamlık kapalıysa dolu zemin
- Seçili hap hareketi; "hareketi azalt" ve klavyede hareketsiz
- Uygulamanın tek örnek çalışması
- `settings_get`, `settings_set`; dil, tema, Windows ile başlatma

### Kapsam dışı
- Sayaç (F3a-05), mod düğmesi (F3a-11), Harita ve Liste seçici (F4-11)
- Çalışma modu (F3a-11), saklama süresi (F4-02), telefondan mesaj izni (F6-13)

### Kabul kriterleri
- [ ] 960 px'te Türkçe ve İngilizce menü taşmaz
- [ ] İkinci kez açılınca var olan pencere öne gelir
- [ ] Windows karşıtlık temasında menü ve düğmeler kenarlıkla ayrılır
- [ ] Dil ve tema yeniden başlatmadan değişir ve kalıcıdır
- [ ] Kaydedilemezse eski değer görünür ve neden yazar

### Bağımlılıklar
Bağımlı: F1-05, F2-01, F2-02

## F2-04 [Faz 2] Maskeleme

Etiketler: `faz/2`, `tur/ozellik`, `alan/cekirdek` · Milestone: Faz 2: Bağlantı ve kurallar · GitHub: [#12](https://github.com/Mustafayildiiz/Lonca/issues/12)

### Amaç
Gizli bilgiyi diske, ekrana ya da telefona gitmeden önce gizlemek.

### İlgili kurallar
R31

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/06-authentication-authorization.md`: "Maskeleme"
- `docs/07-test-strategy.md`: "Kapsam ölçütü"

### Kapsam
- 06'daki bütün türler; Türkçe harf eşleme
- Maskelenen yerin işaretlenmesi ve "bu girdi gizli bilgi içeriyor" bilgisi
- Önce maskele, sonra kes sırası

### Kabul kriterleri
- [ ] Örnek gizli bilgi kümesinin hiçbiri çıktıda ham görünmez
- [ ] "şifre: …", "Şifre: …" ve "ŞİFRE: …" maskelenir
- [ ] Gizli bilgi içermeyen sıradan komutlar değişmez
- [ ] `lonca-core` satır kapsamı en az %90'dır ve CI bunu denetler

### Bağımlılıklar
Bağımlı: F1-01, F1-02

## F2-05 [Faz 2] Komut ayrıştırma

Etiketler: `faz/2`, `tur/ozellik`, `alan/cekirdek` · Milestone: Faz 2: Bağlantı ve kurallar · GitHub: [#14](https://github.com/Mustafayildiiz/Lonca/issues/14)

### Amaç
Birleşik komutu parçalarına ayırıp belirsizliği açıkça bildirmek.

### İlgili kurallar
R15

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/03-technical-architecture.md`: "Komut ayrıştırma"
- `docs/07-test-strategy.md`: "Kötü niyetli girdi"
- `docs/09-decisions.md`: K39

### Kapsam
- Bash ve PowerShell; kabuk belirsizse ikisi
- `cmd /c`, `powershell -Command`, `bash -c` içini yeniden ayrıştırma; `-EncodedCommand`
- `cd` ile değişen hedef klasörünün izlenmesi
- İzinli biçim denetimi (K39): biçime uymayan ham metin çözümlenemeyen sayılır; ayrıştırıcı ağacı seviyeyi yalnızca yükseltir. Kullanıcının önekli SAFE kuralı da bu denetimden geçer

### Kabul kriterleri
- [ ] Birleşik ve çözümlenemeyen komut (Bash ve PowerShell) (R15)
- [ ] F1-04'teki kötü niyetli liste (`fixtures/command-parsing/samples.json`) testte kullanılır; her örnek ya biçime uymaz ya da zararlı komutu parçalar arasında görünür, hiçbiri SAFE çıkmaz
- [ ] `git diff src\main.rs` (PowerShell) ve Türkçe harfli yol biçime uyar; `echo $HOME` uymaz

### Bağımlılıklar
Bağımlı: F1-01, F1-02, F1-04

## F2-06 [Faz 2] Kural motoru ve öncelik sırası

Etiketler: `faz/2`, `tur/ozellik`, `alan/cekirdek` · Milestone: Faz 2: Bağlantı ve kurallar · GitHub: [#15](https://github.com/Mustafayildiiz/Lonca/issues/15)

### Amaç
Bir işlemin seviyesini ve hangi kuraldan geldiğini her zaman aynı biçimde bulmak.

### İlgili kurallar
R13, R14, R16, R17, R18, R23

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/04-database-design.md`: "Sabit değerler", "Tablolar"
- `docs/03-technical-architecture.md`: "Aynı işlem sayılma"
- `docs/modules/risk-rules.md`

### Kapsam
- R14 sırası; EXACT, PREFIX, PATH ve TOOL eşleşmesi
- "Aynı işlem" karşılaştırması
- Kilitli kurallar ve kapatılan yerleşik DANGEROUS kuralı
- Gerçek yol gibi bilgiler çağırandan alınır; `lonca-core` dosya okumaz

### Kapsam dışı
- Yerleşik kural listesi (F2-07), kritik işareti (F3a-08), "hep izin ver" düğmesi (F3a-06)

### Kabul kriterleri
- [ ] Kilitli kural hiçbir kapsamda gevşetilemez (R14, R18)
- [ ] PREFIX ya da EXACT SAFE kuralı varken `git push origin main --force` yine DANGEROUS çıkar (R14, R23)
- [ ] Kapatılan yerleşik DANGEROUS kuralı SAFE değil RISKY verir; kilitli kural kapatılamaz (R17)
- [ ] Birebir izin, kullanıcının RISKY kuralını geçer; kullanıcının ya da yerleşik DANGEROUS kuralını geçemez (R14, R23)
- [ ] Kapatılan yerleşik DANGEROUS ile `git push` SAFE önek kuralı birlikteyken sonuç RISKY'dir (R17)
- [ ] Açıklaması farklı aynı komut eşleşir; klasörü ya da sandbox ayarı farklı olan eşleşmez (R23, R28)
- [ ] Proje kuralı genel kuralı ezer; kilitli kuralı ve yerleşik DANGEROUS'u ezemez
- [ ] Kapatılan yerleşik DANGEROUS kuralı, SAFE önek kuralı olsa da RISKY verir
- [ ] Birebir izin kullanıcının RISKY kuralını geçer, DANGEROUS kuralını geçemez

### Bağımlılıklar
Bağımlı: F2-05

## F2-07 [Faz 2] Yerleşik kurallar

Etiketler: `faz/2`, `tur/ozellik`, `alan/cekirdek` · Milestone: Faz 2: Bağlantı ve kurallar · GitHub: [#16](https://github.com/Mustafayildiiz/Lonca/issues/16)

### Amaç
R13'teki yerleşik kural tablosunu koda dökmek.

### İlgili kurallar
R13, R15, R16, R17, R18

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/risk-rules.md`
- `docs/03-technical-architecture.md`: "Agent ayar dosyaları", "Yerel dosyalar"

### Kapsam
- Araç adından `tool_kind`; SAFE, RISKY ve DANGEROUS satırlarının tamamı
- Hassas okuma, korunan yollar ve istisnaları, agent'ın çalışma dosyaları
- Her kurala kalıcı ad ve kilitli bilgisi
- Yol kuralları `..`, sembolik bağ ve harf farkıyla atlatılamaz

### Kabul kriterleri
- [ ] `git status && rm -rf .` DANGEROUS çıkar
- [ ] `git push` önek izni varken `git push origin main --force` DANGEROUS çıkar
- [ ] Tanınmayan komut RISKY çıkar; Otomatik modda sorulmaz. Not: bu issue'da yalnızca seviye; Otomatik mod F3a-10
- [ ] Tablodaki her örnek için Bash ve PowerShell testi vardır
- [ ] Lonca'nın klasörüne yazma ve kullanıcı düzeyindeki hook ayarını değiştirme her kapsamda DANGEROUS çıkar

### Bağımlılıklar
Bağımlı: F2-06

## F2-08 [Faz 2] Claude Code bağdaştırıcısı

Etiketler: `faz/2`, `tur/ozellik`, `alan/adaptor` · Milestone: Faz 2: Bağlantı ve kurallar · GitHub: [#17](https://github.com/Mustafayildiiz/Lonca/issues/17)

### Amaç
Claude Code olaylarını ortak biçime, Lonca'nın yanıtını Claude Code biçimine çevirmek.

### İlgili kurallar
R6, R13, R54

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/03-technical-architecture.md`: "Agent yetenekleri", "Hook çalışmazsa", "En düşük sürümler"
- `docs/08-api-contract.md`: "Hook kanalı"
- `docs/04-database-design.md`: "Sabit değerler"

### Kapsam
- İşlem öncesi ve sonrası, izin sorusu, görev, tur sonu, oturum, alt agent ve skill olayları
- NO_DECISION, ALLOWED, DENIED, ASKED ve `stop` yanıtları
- Tanınmayan olay ve alanla çalışmaya devam etme

### Kapsam dışı
- ANSWERED yanıtı (F3b-01), mesaj (F3c-01)

### Kabul kriterleri
- [ ] Her olay için fixture testi vardır
- [ ] Bilinmeyen alan hata vermez, bilinmeyen araç en az RISKY olacak biçimde iletilir
- [ ] Giriş bilgisi içeren hiçbir dosya okunmaz

### Bağımlılıklar
Bağımlı: F1-02, F1-07

## F2-09 [Faz 2] Olay hattı: kanal, kural, maskeleme ve kayıt

Etiketler: `faz/2`, `tur/ozellik`, `alan/cekirdek` · Milestone: Faz 2: Bağlantı ve kurallar · GitHub: [#18](https://github.com/Mustafayildiiz/Lonca/issues/18)

### Amaç
Lonca açıkken gelen her işlemi sınıflandırıp kaydetmek ve tehlikeliyi engellemek.

### İlgili kurallar
R13, R16, R17, R30, R31, R52

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/03-technical-architecture.md`: "Bir işlemin yolu"
- `docs/08-api-contract.md`: "Hook kanalı"
- `docs/04-database-design.md`: "Tablolar"
- `docs/06-authentication-authorization.md`: "Yerel kanallar"
- `docs/modules/audit-log.md`

### Kapsam
- Yalnızca geçerli Windows kullanıcısına açık kanal; `v` denetimi
- Kural ham girdide, kayıt ve arayüz maskeli; 16 KB ve 4 KB kesme
- `tool.requested`, `decision.returned`, `tool.finished`, `tool.failed` olayları
- Kullanıcının görev metni kaydedilmez
- Olayın bağlanacağı proje, oturum ve ana agent satırını en yalın hâliyle açma

### Kapsam dışı
- Durum makinesi, worktree birleştirme, LOST ve ENDED (F2-11)
- RISKY işlemde bekletme: bu fazda NO_DECISION döner ve yalnızca kaydedilir (F3a-01). Bu ara durum yayımlanmaz

### Kabul kriterleri
- [ ] Yerleşik SAFE kuralında `allow` dönmez, kullanıcının SAFE kuralında döner (R16)
- [ ] Gizli bilgi veritabanında, spool'da ve telefon yanıtında bulunmaz (R31). Not: bu issue'da veritabanı; spool F2-10, telefon F6-06
- [ ] Kayıt içeriğini değiştiren bir komut yoktur; yalnızca temizleme vardır (R30)
- [ ] Örnek gizli bilgi kümesi veritabanı dosyasında ham olarak bulunmaz
- [ ] SAFE çağrıda p95 yeniden ölçülür ve 150 ms'yi geçmez

### Bağımlılıklar
Bağımlı: F1-07, F2-02, F2-04, F2-07, F2-08

## F2-10 [Faz 2] Lonca kapalıyken kural, biriken olaylar ve skill komutu

Etiketler: `faz/2`, `tur/ozellik`, `alan/hook` · Milestone: Faz 2: Bağlantı ve kurallar · GitHub: [#19](https://github.com/Mustafayildiiz/Lonca/issues/19)

### Amaç
Lonca kapalıyken ve skill yüklenirken de tehlikeli işlemi engellemek, olanları açılışta kayda almak.

### İlgili kurallar
R17, R18, R27, R31, R35, R78, R79

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/03-technical-architecture.md`: "Lonca kapalıyken", "Agent yetenekleri", "Hook çalışmazsa"
- `docs/modules/risk-rules.md`
- `docs/08-api-contract.md`: "Hook kanalı"
- `docs/modules/audit-log.md`
- `docs/04-database-design.md`: "Saklama"

### Kapsam
- Kural değişince `rules-snapshot.json` yazma; geçici dosya ve yeniden adlandırma
- 200 ms'de bağlanamayan hook'un kopyayı, yoksa gömülü kuralları kullanması
- `v` uyuşmazsa yerel kurala dönme
- Maskelenmiş olayı `spool\` klasörüne yazma; R30 ve R78 alanlarını, mesaj kanalı adresini ve belirtecini atma
- Açılışta zamana göre okuma, `offline = 1`, yazılınca silme; okunamayanı `spool\bad\` altına taşıma
- `PreSkillShellCommand` olayını sınıflandırma; DANGEROUS ise engelleme, nedenini agent'a ve kayda yazma
- `skill.command` olayı

### Kapsam dışı
- RISKY işlemde R26 yanıtı ve modun kopyada taşınması (F3a-02, F3a-10); bu fazda NO_DECISION
- Kritik komutun engellenmesi (F3a-10), bildirim (F3a-15)

### Kabul kriterleri
- [ ] DANGEROUS işlem Lonca açıkken de kapalıyken de engellenir (R17, R27)
- [ ] Hook ve çekirdek aynı girdiye aynı seviyeyi verir
- [ ] Kopya eksik, bozuk ve okunamaz iken DANGEROUS yine engellenir
- [ ] Gizli bilgi veritabanında, spool'da ve telefon yanıtında bulunmaz (R31). Not: bu issue'da spool
- [ ] Lonca kapalıyken oluşan olaylar açılışta sırayla görünür
- [ ] Aynı anda yazan iki hook birbirinin dosyasını bozmaz
- [ ] Yarım kalmış dosya açılışı durdurmaz
- [ ] Skill içindeki DANGEROUS ve kritik komut iki modda da çalışmaz; diğerleri çalışır ve kaydedilir (R79). Not: bu issue'da DANGEROUS bölümü; kritik bölümü F3a-10
- [ ] Skill içindeki `rm -rf ~` çalışmaz

### Bağımlılıklar
Bağımlı: F2-09

## F2-11 [Faz 2] Oturum, proje ve alt agent kaydı

Etiketler: `faz/2`, `tur/ozellik`, `alan/cekirdek` · Milestone: Faz 2: Bağlantı ve kurallar · GitHub: [#20](https://github.com/Mustafayildiiz/Lonca/issues/20)

### Amaç
Olaylardan hangi oturumun ve alt agent'ın nerede, hangi durumda olduğunu çıkarmak.

### İlgili kurallar
R6, R9, R36

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/04-database-design.md`: "Oturum durumu", "Tablolar", "Alt agent durumu"
- `docs/modules/sessions.md`
- `docs/modules/delegation-map.md`

### Kapsam
- `(agent_kind, external_id)` ile oturum; worktree'leri tek projede toplama
- Durum makinesi ve zamanla değişen LOST, ENDED geçişleri; ortasında görülen oturum
- `session.changed` ve `event.added` olayları
- RUNNING, DONE, FAILED, STOPPED; işin maskeli özeti ve başlatan çağrı

### Kapsam dışı
- WAITING_APPROVAL geçişleri (F3a-01)
- Üst agent bağı (F4-05), ekranda satır ve ağaç (F4-05, F4-06)

### Kabul kriterleri
- [ ] 30 dakika sessiz kalan RUNNING ve 24 saat sessiz kalan IDLE oturum LOST olur, yeni olayda geri döner
- [ ] 04'teki her geçiş için test vardır (onay geçişleri dışında)
- [ ] Lonca yeniden başlayınca durumlar korunur
- [ ] Başlaması görülmemiş bitiş satır açmaz; sürdürülen alt agent aynı satırda kalır; oturum kapanınca alt agent çalışıyor görünmez (R36, R69)

### Bağımlılıklar
Bağımlı: F1-03, F2-09

## F2-12 [Faz 2] Oturum adı ve liste sorgusu

Etiketler: `faz/2`, `tur/ozellik`, `alan/cekirdek` · Milestone: Faz 2: Bağlantı ve kurallar · GitHub: [#21](https://github.com/Mustafayildiiz/Lonca/issues/21)

### Amaç
Oturumu tanınır bir adla ve doğru sırada vermek.

### İlgili kurallar
R6, R65, R69

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/sessions.md`
- `docs/04-database-design.md`: "Tablolar", "Sabit değerler", "Oturum durumu", "Alt agent durumu"
- `docs/06-authentication-authorization.md`: "Maskeleme"
- `docs/08-api-contract.md`: "Masaüstü komutları (Tauri)"

### Kapsam
- Kullanıcının verdiği ad, ilk görev, proje adı ve saat sırası
- Maskeleme, 300 karakter, yapıştırma etiketlerini çıkarma
- `sessions_list`, `older_count` ve `older: true`; ortak Oturum ve Agent tipleri
- Gruplama, sıra, 40 dakika ve 4 saat kuralları

### Kapsam dışı
- Adı temizleme (F4-03)
- Alt agent satırları (F4-06)

### Kabul kriterleri
- [ ] Oturum adı R65'teki sırayla bulunur; zamanlanmış görev ve alt agent raporu ad olmaz (R65)
- [ ] Oturum adı kesilmeden önce maskelenir; "şifre: …", "Şifre: …" ve "ŞİFRE: …" görünmez; temizlenen ad olaylarda, arama dizininde ve yedekte bulunmaz, yeniden dolmaz (R65, R31, R53). Not: bu issue'da maskeleme; temizleme bölümü F4-03
- [ ] Satır sırası sabittir; biten ve eski oturumlar doğru zamanda çıkar ya da "Daha eski" altına iner (R69). Not: bu issue'da oturumlar; alt agent satırları F4-06

### Bağımlılıklar
Bağımlı: F2-11

## F2-13 [Faz 2] Claude Code'u algılama, bağlama ve sökme

Etiketler: `faz/2`, `tur/ozellik`, `alan/adaptor` · Milestone: Faz 2: Bağlantı ve kurallar · GitHub: [#10](https://github.com/Mustafayildiiz/Lonca/issues/10)

### Amaç
Kurulu Claude Code'u bulmak; kullanıcının ayarını bozmadan hook ve telemetriyi kurup geri almak.

### İlgili kurallar
R1, R2, R3, R4, R8

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/agent-connections.md`
- `docs/03-technical-architecture.md`: "En düşük sürümler", "Hook çalışmazsa", "Agent ayar dosyaları", "Yerel dosyalar"
- `docs/04-database-design.md`: "Sabit değerler"
- `docs/08-api-contract.md`: "Masaüstü komutları (Tauri)", "Hatalar"

### Kapsam
- `PATH` araması, sürüm okuma, `connection_status`; `connections_list`, `connection.changed`
- `connection_preview`, `connection_install`, `connection_remove`; yedek ve `installed_keys`
- Hook kayıtları ve `onFailure: "block"`; `AskUserQuestion` ve `ExitPlanMode` adıyla kayıt
- Kullanıcının OpenTelemetry ayarı varsa telemetriyi kurmama ve nedenini saklama
- `CONFIG_CONFLICT`; değeri sonradan değişmiş anahtara dokunmama

### Kapsam dışı
- Codex ve Copilot CLI (F5-08, F5-12)

### Kabul kriterleri
- [ ] Kısayol, eski sürüm ve bozuk sürüm çıktısı doğru algılanır (R1)
- [ ] Ayar dosyasına kur–kaldır sonrası kullanıcının içeriği aynıdır (R2, R3)
- [ ] Lonca agent'ların giriş dosyalarını açmaz (dosya erişimi izlenerek) (R8)
- [ ] Kur ve kaldır sonrası kullanıcının kayıtları ve dosya sırası aynıdır
- [ ] Bozuk ayar dosyasına yazılmaz
- [ ] Mevcut OpenTelemetry ayarı korunur ve neden yazılır

### Bağımlılıklar
Bağımlı: F2-02, F2-08

## F2-14 [Faz 2] Bağlantı testi ve Bağlantılar ekranı

Etiketler: `faz/2`, `tur/ozellik`, `alan/adaptor` · Milestone: Faz 2: Bağlantı ve kurallar · GitHub: [#13](https://github.com/Mustafayildiiz/Lonca/issues/13)

### Amaç
Kullanıcının Claude Code'u görerek bağlaması, denemesi, sökmesi ve bozulmayı fark etmesi.

### İlgili kurallar
R1, R2, R3, R4, R5, R54

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/agent-connections.md`
- `docs/08-api-contract.md`: "Masaüstü komutları (Tauri)", "Hook kanalı", "Hatalar"
- `docs/05-ui-ux-guidelines.md`: "Figma", "Her ekranda tasarlanacak durumlar"
- `docs/03-technical-architecture.md`: "Agent yetenekleri"
- `docs/06-authentication-authorization.md`: "Güvenlik sınırı"

### Figma kareleri
- E7-01 Bağlantılar, açık: `43:10273`
- E7-02 Bağlantılar, koyu: `43:10384`
- E7-03 Bağlantılar, bozuk, güven bekliyor, eski sürüm: `43:10495`
- E7-04 Bağlantılar, fark: `43:10616`
- E7-05 Bağlantılar, test başarılı: `43:10734`
- E7-06 Bağlantılar, test başarısız: `43:10868`
- E7-08 Bağlantılar, dosya değişmiş: `43:11109`
- E7-09 Bağlantılar, bilinen sınırlar: `43:11201`
- E7-10 Bağlantılar, yükleniyor: `43:11321`
- E7-11 Bağlantılar, hata: `43:11367`
- E7-12 Bağlantılar, dar: `43:11411`
- E7-13 Bağlantılar, takip kapalı: `44:11633`
- E7-14 Bağlantılar, kaldırma farkı: `50:14624`

### Kapsam
- `connection_test`: zararsız olayın hook, kanal ve kayıt yolunu izleme
- Açılışta ve dosya değişince denetim; eksikse ya da `v` uyuşmazsa BROKEN
- Durumlar, kurulum ve kaldırma farkı, test, bilinen sınırlar

### Kapsam dışı
- Masaüstü bildirimi (F3a-15)
- Codex ve Copilot satırları ile NEEDS_TRUST (F5-08, F5-12); "yeniden bağla" (F4-07)

### Kabul kriterleri
- [ ] Bağlantı testi başarıyı ve kopuk kanalı doğru bildirir (R5)
- [ ] Hook elle silinince durum BROKEN olur
- [ ] Bağlantı testi kopuk kanalı başarı saymaz
- [ ] Onay verilmeden dosyaya yazılmaz
- [ ] Takip kapalıysa nedeni yazar

### Bağımlılıklar
Bağımlı: F2-03, F2-09, F2-13

## F2-15 [Faz 2] Oturumlar ekranı: Liste görünümü

Etiketler: `faz/2`, `tur/ozellik`, `alan/arayuz` · Milestone: Faz 2: Bağlantı ve kurallar · GitHub: [#22](https://github.com/Mustafayildiiz/Lonca/issues/22)

### Amaç
Çalışan oturumları canlı listelemek.

### İlgili kurallar
R6, R9, R60, R65, R69

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/05-ui-ux-guidelines.md`: "İlke", "Tema: Kol", "Biçim", "Figma", "Durum metinleri", "Her ekranda tasarlanacak durumlar"
- `docs/modules/sessions.md`
- `docs/08-api-contract.md`: "Masaüstü komutları (Tauri)"

### Figma kareleri
- E1-03 Oturumlar, Liste açık: `36:2276`
- E1-04 Oturumlar, Liste koyu: `36:2525`
- E1-07 Oturumlar, agent bağlı değil: `36:3357`
- E1-08 Oturumlar, oturum yok: `36:3403`
- E1-10 Oturumlar, yükleniyor: `36:3628`
- E1-11 Oturumlar, hata: `36:3675`
- E1-03 ve E1-04 dışındaki E1 kareleri harita görünümünde çizilmiştir. Bu aşamada harita yoktur: kartı, metni ve uyarıyı kareden, yerleşimi Liste karesinden (E1-03 `36:2276`) al.

### Kapsam
- Oturum satırı: damga, ad, proje rengi, durum, son işlem; "Daha eski (N)"
- Boş, agent bağlı değil, yükleniyor ve hata durumları
- F1-01'deki geçici görünümü kaldırma

### Kapsam dışı
- Onay kartı (F3a-04), alt agent satırları (F4-06), "Yaz" (F3c-02), harita (F4-10 ve sonrası)

### Kabul kriterleri
- [ ] Terminalde açılan oturum 1 saniyede görünür
- [ ] Liste yalnızca klavyeyle gezilir; 960×640'ta taşmaz

### Bağımlılıklar
Bağımlı: F2-03, F2-12

## F2-16 [Faz 2] OTLP alıcısı ve korumasız oturumlar

Etiketler: `faz/2`, `tur/ozellik`, `alan/cekirdek` · Milestone: Faz 2: Bağlantı ve kurallar · GitHub: [#23](https://github.com/Mustafayildiiz/Lonca/issues/23)

### Amaç
Telemetriyi almak ve Lonca'nın denetleyemediği oturumu açıkça göstermek.

### İlgili kurallar
R4, R55

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/08-api-contract.md`: "OTLP alıcısı"
- `docs/06-authentication-authorization.md`: "Yerel kanallar", "Tehditler ve önlemler"
- `docs/03-technical-architecture.md`: "Alt agent bağları"
- `docs/modules/agent-connections.md`
- `docs/modules/sessions.md`
- `docs/05-ui-ux-guidelines.md`: "Tema: Kol"

### Figma kareleri
- E1-03 Oturumlar, Liste açık: `36:2276`

### Kapsam
- `POST /v1/logs`, `POST /v1/metrics`; yalnızca `127.0.0.1:47601`; belirteç denetimi
- Oturum kimliği ve `parent_agent_id` okuma; gerisini saklamama
- Port doluysa `PORT_IN_USE`; başka porta geçmeme
- Bilinen projelerde `disableAllHooks` izleme
- Telemetrisi gelip hook olayı gelmeyen oturumu projesiz açma
- Satırda "Korumasız" ve "Bağlantıyı denetle"

### Kapsam dışı
- Token ve maliyet (F5-03), bağın gösterilmesi (F4-05)
- Masaüstü bildirimi (F3a-15)

### Kabul kriterleri
- [ ] Telefon ve OTLP hizmeti yalnızca `127.0.0.1` dinler (R44). Not: bu issue'da OTLP; telefon F6-02
- [ ] Belirteçsiz istek 401 alır
- [ ] Port dolu iken Lonca'nın gerisi çalışır ve hata görünür
- [ ] Projede `disableAllHooks` varken ya da telemetri gelip hook gelmediğinde "korumasız" görünür (R55)
- [ ] Projede `disableAllHooks` varken oturum korumasız görünür

### Bağımlılıklar
Bağımlı: F1-03, F2-11, F2-13, F2-15

## F2-17 [Faz 2] Kurallar ekranı, komut deneme ve engelleme uyarısı

Etiketler: `faz/2`, `tur/ozellik`, `alan/arayuz` · Milestone: Faz 2: Bağlantı ve kurallar · GitHub: [#24](https://github.com/Mustafayildiiz/Lonca/issues/24)

### Amaç
Kuralları görmek ve değiştirmek; neyin neden engellendiğini anlamak.

### İlgili kurallar
R14, R17, R18, R19, R79

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/risk-rules.md`
- `docs/05-ui-ux-guidelines.md`: "Figma", "Masaüstü ekranları"
- `docs/04-database-design.md`: "Tablolar"
- `docs/08-api-contract.md`: "Masaüstü komutları (Tauri)", "Hatalar"

### Figma kareleri
- E6-01 Kurallar, açık: `42:8788`
- E6-02 Kurallar, koyu: `42:8969`
- E6-04 Kurallar, kural kapatma onayı: `42:9349`
- E6-05 Kurallar, kural ekleme: `42:9539`
- E6-07 Kurallar, proje kuralı yok: `42:9979`
- E6-08 Kurallar, yükleniyor: `42:10144`
- E6-09 Kurallar, hata: `42:10189`
- E6-10 Kurallar, dar: `42:10233`
- E6-03 Kurallar, komut deneme: `42:9150`
- E1-31 Oturumlar, engellenen işlem: `39:6240`
- E1-03 ve E1-04 dışındaki E1 kareleri harita görünümünde çizilmiştir. Bu aşamada harita yoktur: kartı, metni ve uyarıyı kareden, yerleşimi Liste karesinden (E1-03 `36:2276`) al.

### Kapsam
- `rules_list`, `rule_save`, `rule_delete`, `builtin_rule_set`; `RULE_LOCKED`, `SECRET_IN_RULE`
- Yerleşik, genel ve proje kuralları; kapatma onayı
- `rule_test`: seviye, eşleşen kural ve parça
- Oturumlar ekranında engellenen işlem ve skill komutu uyarısı; "Kuralı gör"
- Kurallar ekranında betik sınırı notu

### Kapsam dışı
- Kritik listesi (F3a-11)

### Kabul kriterleri
- [ ] Kilitli kuralda kapatma bulunmaz; komut doğrudan çağrılsa da reddedilir
- [ ] Gizli bilgi içeren desen kaydedilmez
- [ ] Kural değişince kopya yeniden yazılır ve sonraki işleme uygulanır
- [ ] Komut deneme, eşleşen kuralı gösterir
- [ ] Denenen komut çalıştırılmaz ve kaydedilmez

### Bağımlılıklar
Bağımlı: F2-03, F2-10, F2-15

## F2-18 [Faz 2] Faz 2 kapanışı: gerçek Claude Code denetimi

Etiketler: `faz/2`, `tur/denetim`, `alan/hook`, `elle` · Milestone: Faz 2: Bağlantı ve kurallar · GitHub: [#25](https://github.com/Mustafayildiiz/Lonca/issues/25)

### Amaç
Faz 2'nin bitiş ölçütünü gerçek agent ile görmek.

### İlgili kurallar
R17, R27, R54, R79

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/07-test-strategy.md`: "Katmanlar", "Mutlaka test edilecek davranışlar"
- `docs/10-roadmap.md`: "Yol Haritası"
- `docs/modules/agent-connections.md`

### Çalışma biçimi
- Kod üretmez ve PR açılmaz. Sonuç bu issue'ya yazılır; bulunan her hata ayrı issue olur, engelleyenler kapanmadan bu issue kapanmaz.

### Kapsam
- Kurulum, bağlantı testi, DANGEROUS (açık, kapalı, skill içinde), hook silinmiş ve çökmüş, sökme

### Kapsam dışı
- Bulunan hataların düzeltilmesi; her biri ayrı issue olur

### Kabul kriterleri
- [ ] Hook programı silinmiş ve çökmüşken komut çalışmaz (R54)
- [ ] Program silinmişken Claude Code işlemi engeller
- [ ] Kaldırma sonrası agent normal çalışır
- [ ] Kontrol listesi, sürüm ve tarihle birlikte issue'ya yazılır
- [ ] Engellenmesi gereken hiçbir komut çalışmaz
- [ ] Kullanıcıyla birlikte elle yapılır; yapılamayan adım sonuçta açıkça yazılır

### Bağımlılıklar
Bağımlı: F2-03, F2-10, F2-16, F2-14, F2-17

# Faz 3a: Onay ve çalışma modu

## F3a-01 [Faz 3a] Onay kuyruğu

Etiketler: `faz/3a`, `tur/ozellik`, `alan/cekirdek` · Milestone: Faz 3a: Onay ve çalışma modu · GitHub: [#26](https://github.com/Mustafayildiiz/Lonca/issues/26)

### Amaç
RISKY işlemi bekletmek ve kararı agent'a tek kez iletmek.

### İlgili kurallar
R20, R21, R22, R24, R29

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/approvals.md`
- `docs/04-database-design.md`: "Onay durumu", "Oturum durumu", "Tablolar"
- `docs/08-api-contract.md`: "Hook kanalı", "Masaüstü komutları (Tauri)", "Hatalar"
- `docs/03-technical-architecture.md`: "Bir işlemin yolu"

### Kapsam
- `approvals` tablosu; koşullu güncelleme; `ALREADY_DECIDED`
- Hook bağlantısını açık tutma; kopunca ve Lonca yeniden başlayınca CANCELLED
- `approvals_list`, `approval_get`, `approval_decide`, `approval.changed`; ret notu
- WAITING_APPROVAL geçişleri; bekleyen işlemin tam maskeli metni

### Kapsam dışı
- Kart (F3a-04), süre dolunca yanıt (F3a-02)

### Kabul kriterleri
- [ ] Aynı anda iki karardan ve karar ile süre dolmasından yalnızca biri geçer (R22, R25)
- [ ] 16 KB'tan uzun işlem kartta eksiksiz, kayıtta kesik işaretli görünür (R21). Not: bu issue'da veri; kart F3a-04
- [ ] Reddedilen işlem çalışmaz ve not agent'a ulaşır
- [ ] Agent kapanınca kart CANCELLED olur
- [ ] Uykudan dönen bilgisayarda süresi geçmiş kart onaylanamaz

### Bağımlılıklar
Bağımlı: F2-09, F2-11

## F3a-02 [Faz 3a] Süre dolması ve karar yokken yanıt

Etiketler: `faz/3a`, `tur/ozellik`, `alan/hook` · Milestone: Faz 3a: Onay ve çalışma modu · GitHub: [#27](https://github.com/Mustafayildiiz/Lonca/issues/27)

### Amaç
Kimse karar vermezse işlemin denetimsiz geçmemesi.

### İlgili kurallar
R25, R26, R27

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/approvals.md`
- `docs/03-technical-architecture.md`: "Bir işlemin yolu", "Lonca kapalıyken", "Hook çalışmazsa"
- `docs/08-api-contract.md`: "Hook kanalı"

### Kapsam
- 540. saniyede çekirdek, susarsa 560. saniyede hook yanıtı
- Claude Code için `ask`; `bypassPermissions` ve `dontAsk` modlarında ret; S1 sonucuna göre
- Lonca kapalıyken RISKY işlemde R26

### Kapsam dışı
- Codex ve Copilot (F5-07, F5-11)

### Kabul kriterleri
- [ ] Her agent için karar yoksa davranış, tüm izin modlarıyla (R25, R26). Not: bu issue'da Claude Code
- [ ] Süre 540'ta çekirdekten, çekirdek susarsa 560'ta hook'tan yanıtlanır; her ikisi 600'den öncedir (R25)
- [ ] Onay ile süre dolması aynı anda gelirse agent'a giden yanıt kayıtla aynıdır
- [ ] 540 saniye sonunda her agent R26'daki yanıtı alır
- [ ] `bypassPermissions` modunda karar yoksa işlem engellenir

### Bağımlılıklar
Bağımlı: F2-10, F3a-01

## F3a-03 [Faz 3a] Agent'ın kendi izin sorusunu eşleme

Etiketler: `faz/3a`, `tur/ozellik`, `alan/cekirdek` · Milestone: Faz 3a: Onay ve çalışma modu · GitHub: [#28](https://github.com/Mustafayildiiz/Lonca/issues/28)

### Amaç
Agent'ın sorduğunu da kuyruğa almak, ama aynı işlemi iki kez sormamak.

### İlgili kurallar
R16, R28

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/03-technical-architecture.md`: "Aynı işlem sayılma", "İzin sorusunu işlemle eşleme"
- `docs/modules/approvals.md`

### Kapsam
- `PermissionRequest` olayı, kaynak AGENT; eşleme tablosunun bütün satırları

### Kapsam dışı
- Soru ve plan satırı (F3b-01)

### Kabul kriterleri
- [ ] Süresi dolup `ask` dönen işlem ikinci kart açmaz; Lonca kapalıyken izin sorusuna karar dönmez (R28)
- [ ] Agent'ta "sor" kuralı varken Lonca'nın SAFE kuralına uyan işlemde kart açılır (R16, R28)
- [ ] İzin sorusu doğru işlemle eşleşir; paralel iki aynı komutta yeni kart açılır (R28)
- [ ] Süresi dolan işlem için ikinci kart açılmaz

### Bağımlılıklar
Bağımlı: F3a-02

## F3a-04 [Faz 3a] Açıklama cümlesi ve onay kartı

Etiketler: `faz/3a`, `tur/ozellik`, `alan/cekirdek` · Milestone: Faz 3a: Onay ve çalışma modu · GitHub: [#29](https://github.com/Mustafayildiiz/Lonca/issues/29)

### Amaç
Kararı vermek için gereken her şeyi tek kartta, okunur biçimde göstermek.

### İlgili kurallar
R21, R24, R57, R67, R68

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/08-api-contract.md`: "Ortak alanlar"
- `docs/05-ui-ux-guidelines.md`: "Onay kartı", "Figma", "Hareket", "Kalite kuralları"
- `docs/modules/approvals.md`

### Figma kareleri
- E1-03 Oturumlar, Liste açık: `36:2276`
- E1-04 Oturumlar, Liste koyu: `36:2525`
- E1-05 Oturumlar, dar 960: `36:5077`
- E1-06 Oturumlar, dar İngilizce: `36:5370`
- E1-15 Oturumlar, uzun işlem: `37:3954`
- E1-18 Oturumlar, notla ret: `37:4738`
- E1-21 Oturumlar, karardan sonra: `37:5567`
- E1-03 ve E1-04 dışındaki E1 kareleri harita görünümünde çizilmiştir. Bu aşamada harita yoktur: kartı, metni ve uyarıyı kareden, yerleşimi Liste karesinden (E1-03 `36:2276`) al.

### Kapsam
- `summary_key` ve maskeli `summary_params`; iki dilde şablonlar
- En riskli parça ve "+2 komut daha"; şablon yoksa komutun kendisi
- Kartın sıralı içeriği, kalan süre, maskelenen yer işareti
- Alt agent satırları F4-06'da gelir; o zamana kadar alt agent'ın isteği oturum satırının altında, agent adıyla açılır
- Onayla, Reddet, notla ret; uzun işlemde kayma, "N satır daha", "Sona git"
- "İzin verildi", "Çalıştı", "Hata verdi", "Çalıştığı görülmedi"

### Kapsam dışı
- İş zinciri (F4-06); o zamana kadar yalnızca agent adı yazar
- "Bu projede hep izin ver" (F3a-06)

### Kabul kriterleri
- [ ] Açıklama birleşik komutta en riskli parçayı söyler; çözümlenemeyen komutta komutun kendisi yazar; maskeli değer açık görünmez (R67)
- [ ] Model kullanılmaz; aynı girdi aynı cümleyi verir
- [ ] 16 KB'tan uzun işlem kartta eksiksiz, kayıtta kesik işaretli görünür (R21)
- [ ] Agent'ın kendi yasağı işlemi durdurursa "Çalıştı" yazmaz (R57)
- [ ] 16 KB'lık işlemde düğmeler ekranda kalır; sonu görülmeden Onayla ve "Kuralı ekle ve onayla" çalışmaz, Reddet çalışır (R68). Not: bu issue'da Onayla ve Reddet; "Kuralı ekle ve onayla" F3a-06
- [ ] Onaylanan işlemin izni agent'a iletilir; agent'ın kendi yasağı durdurursa kartta "Çalıştı" yazmaz
- [ ] Uzun işlemde düğmeler görünür; sonu görülmeden onaylanamaz

### Bağımlılıklar
Bağımlı: F2-15, F3a-01, F3a-02

## F3a-05 [Faz 3a] Tek açık kart, sayaç ve yanlış onay koruması

Etiketler: `faz/3a`, `tur/ozellik`, `alan/arayuz` · Milestone: Faz 3a: Onay ve çalışma modu · GitHub: [#30](https://github.com/Mustafayildiiz/Lonca/issues/30)

### Amaç
Aynı anda tek karta bakmak ve görülmeyen bir işlemi yanlışlıkla onaylayamamak.

### İlgili kurallar
R61, R63

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/05-ui-ux-guidelines.md`: "İlke", "Onay kartı", "Hareket"
- `docs/modules/approvals.md`
- `docs/08-api-contract.md`: "Hatalar", "Masaüstü komutları (Tauri)"

### Figma kareleri
- E1-09 Oturumlar, bekleyen yok: `36:3447`
- E1-16 Oturumlar, süre dolmak üzere ve iki istek: `37:4165`
- E1-19 Oturumlar, telefondan onaylandı: `37:5003`
- E1-20 Oturumlar, süre doldu: `37:5282`
- E1-03 Oturumlar, Liste açık: `36:2276`
- E1-03 ve E1-04 dışındaki E1 kareleri harita görünümünde çizilmiştir. Bu aşamada harita yoktur: kartı, metni ve uyarıyı kareden, yerleşimi Liste karesinden (E1-03 `36:2276`) al.

### Kapsam
- Açılma sırası, "İncele", "Sıradaki", "Kapat"; görünmeyen karta kaydırma
- Kendiliğinden kapanan ve geç kalan kararda yerinde kalan kart
- Her ekranda sayaç
- En az 500 ms bekleme; Windows çift tıklama süresi (`double_click_ms`)
- Çift tık ve tuş yinelemesi; kartı yerinde tutan kaydırma

### Kapsam dışı
- Telefondan gelen karar F6-09'da gerçek telefonla denenir; burada sahte olayla

### Kabul kriterleri
- [ ] Süresi en az kalan kart açılır; yeni istek açık kartı değiştirmez; kullanıcının kararından sonra sıradaki açılır (R61)
- [ ] Açık kartın süresi dolar, telefondan karar gelir, işlem iptal olur ya da oturum durdurulursa kart yerinde kalır, karar düğmesi bulunmaz ve başka kart açılmaz (R61)
- [ ] Sayaç bütün masaüstü ekranlarında aynı yerdedir ve her onayı ayrı sayar (R61)
- [ ] Geç kalan karar kartta gerçek sonucu gösterir ve sıradaki kartı açmaz
- [ ] Süresi dolan açık kart yerinde kalır; aynı yere tıklamak hiçbir işlemi onaylamaz
- [ ] Kart yerine oturduktan sonra 100 ve 450 ms'de, sistem süresi 900 ms iken 850 ms'de gelen tık onaylamaz; hareket açık ve kapalıyken (R63)
- [ ] Çift tıklama ve basılı tutulan Enter yalnızca bir işlemi onaylar; masaüstü ve telefon (R63). Not: bu issue'da masaüstü; telefon F6-09
- [ ] Kart açıkken üstünde satır eklenir, çıkar ya da düğüm taşınırsa Onayla 0 px oynar (960×640 ve 1440 px) (R63). Not: bu issue'da Liste; harita F4-12
- [ ] Onayla'ya çift tıklamak sıradaki işlemi onaylamaz
- [ ] Yeni istek gelince açık kart değişmez ve düğmeleri oynamaz

### Bağımlılıklar
Bağımlı: F3a-04

## F3a-06 [Faz 3a] Bu projede hep izin ver

Etiketler: `faz/3a`, `tur/ozellik`, `alan/arayuz` · Milestone: Faz 3a: Onay ve çalışma modu · GitHub: [#31](https://github.com/Mustafayildiiz/Lonca/issues/31)

### Amaç
Aynı zararsız işlemin her seferinde sorulmaması.

### İlgili kurallar
R23, R63, R68

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/approvals.md`
- `docs/03-technical-architecture.md`: "Aynı işlem sayılma"
- `docs/04-database-design.md`: "Onay durumu", "Tablolar"
- `docs/08-api-contract.md`: "Masaüstü komutları (Tauri)", "Hatalar"

### Figma kareleri
- E1-17 Oturumlar, kural önizlemesi: `37:4455`
- E1-03 ve E1-04 dışındaki E1 kareleri harita görünümünde çizilmiştir. Bu aşamada harita yoktur: kartı, metni ve uyarıyı kareden, yerleşimi Liste karesinden (E1-03 `36:2276`) al.

### Kapsam
- `save_rule: true`; kural ve onay tek veritabanı işleminde
- Kartta kural önizlemesi; süre yeniden başlar
- Sunulmadığı işlemler

### Kabul kriterleri
- [ ] "Hep izin ver" yalnızca birebir aynı işlemi geçirir; onay ikinci çağrıya taşınmaz; maskeli bilgide seçenek yoktur (R23)
- [ ] Kural önizlemesi açıkken süre dolar ya da telefondan ret gelirse kural kaydedilmez (R23, R63)
- [ ] Betik çalıştıran komutta ve dalı yazılmamış push'ta "hep izin ver" yoktur (R23)
- [ ] 16 KB'lık işlemde düğmeler ekranda kalır; sonu görülmeden Onayla ve "Kuralı ekle ve onayla" çalışmaz, Reddet çalışır (R68). Not: bu issue'da "Kuralı ekle ve onayla"
- [ ] Onay geç kalırsa "hep izin ver" kuralı eklenmez

### Bağımlılıklar
Bağımlı: F3a-05

## F3a-07 [Faz 3a] Terminalde soruldu durumu ve Onaylar ekranı

Etiketler: `faz/3a`, `tur/ozellik`, `alan/cekirdek` · Milestone: Faz 3a: Onay ve çalışma modu · GitHub: [#32](https://github.com/Mustafayildiiz/Lonca/issues/32)

### Amaç
Terminalde bekleyen işlemi, bekleyenleri ve son kararları görmek.

### İlgili kurallar
R57, R61, R66

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/04-database-design.md`: "Alt agent durumu"
- `docs/05-ui-ux-guidelines.md`: "Tema: Kol", "Durum metinleri", "Masaüstü ekranları", "Figma"
- `docs/modules/approvals.md`

### Figma kareleri
- E1-13 Oturumlar, Otomatik mod ve terminalde soruldu: `37:3344`
- E3-01 Onaylar, açık: `41:6893`
- E3-02 Onaylar, koyu: `41:7042`
- E3-03 Onaylar, bekleyen yok: `41:7191`
- E3-04 Onaylar, karar yok: `41:7295`
- E3-05 Onaylar, yükleniyor: `41:7378`
- E3-06 Onaylar, hata: `41:7424`
- E3-07 Onaylar, dar: `41:7468`
- E1-03 ve E1-04 dışındaki E1 kareleri harita görünümünde çizilmiştir. Bu aşamada harita yoktur: kartı, metni ve uyarıyı kareden, yerleşimi Liste karesinden (E1-03 `36:2276`) al.

### Kapsam
- Durumu işlemden türetme; satırda ve sayaçta "1 terminalde"
- Bekleyenler, son kararlar, sonuç; "İncele" kartı Oturumlar ekranında açar

### Kapsam dışı
- Soru, plan ve form (F3b-01)

### Kabul kriterleri
- [ ] Süresi dolan işlem "Terminalde soruldu" görünür; izin sorusu olayı ve aynı agent'ın paralel işlemi kaldırmaz; sonucu, tur sonu ve oturumun kapanması kaldırır; engelleyen izin modunda görünmez (R66)
- [ ] Terminalde sorulan işlem "Terminalde soruldu" görünür
- [ ] Onaylar ekranında karar düğmesi yoktur (R61)

### Bağımlılıklar
Bağımlı: F3a-03, F3a-05

## F3a-08 [Faz 3a] Kritik işlem sınıflandırıcısı

Etiketler: `faz/3a`, `tur/ozellik`, `alan/cekirdek` · Milestone: Faz 3a: Onay ve çalışma modu · GitHub: [#33](https://github.com/Mustafayildiiz/Lonca/issues/33)

### Amaç
RISKY işlemlerden hangisinin Otomatik modda da sorulacağını bulmak.

### İlgili kurallar
R72

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/risk-rules.md`
- `docs/03-technical-architecture.md`: "Kritik işlem için ek bilgi", "Komut ayrıştırma"
- `docs/04-database-design.md`: "Tablolar"

### Kapsam
- R72 tablosunun bütün satırları; Bash ve PowerShell
- Bağlam girdi olarak alınır; bilinmeyen bağlam kritiktir
- `critical_reason` kaydı

### Kapsam dışı
- Bağlamı toplamak (F3a-09), modu uygulamak (F3a-10)

### Kabul kriterleri
- [ ] `git checkout .`, `git switch --discard-changes`, kayıtlı olmayan adrese push, `claude --bare -p` ve `Run` kaydı sorulur (R72)
- [ ] Birleşik komutun bir parçası kritikse bütün komut sorulur (R72, R15)
- [ ] `rm .env`, `rm dev.db` ve `rm -rf uploads` yok sayılsa da sorulur; `rm -rf dist` sorulmaz (R72)
- [ ] Tablonun her satırı için kritik olan ve olmayan örnek test edilir

### Bağımlılıklar
Bağımlı: F2-09

## F3a-09 [Faz 3a] Git ve dosya bağlamı

Etiketler: `faz/3a`, `tur/ozellik`, `alan/cekirdek` · Milestone: Faz 3a: Onay ve çalışma modu · GitHub: [#34](https://github.com/Mustafayildiiz/Lonca/issues/34)

### Amaç
Kritik kararının gerektirdiği bilgiyi zamanında toplamak.

### İlgili kurallar
R72

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/03-technical-architecture.md`: "Kritik işlem için ek bilgi"
- `docs/modules/risk-rules.md`

### Kapsam
- Dal, ana dal, gerçek yol, yok sayılma, izlenme, son kayıttan fark, kurulu paket, kayıtlı uzak adres
- Tek Git çağrısı; toplam 1 saniye; yalnızca RISKY işlemde
- Uygulama ve hook aynı toplayıcıyı kullanır

### Kabul kriterleri
- [ ] Betik yazıp çalıştırma, program indirip çalıştırma ve izlenen betiği `sed` ile değiştirip çalıştırma ayrı çağrılarda da sorulur (R72)
- [ ] Plan dosyasına, geçici klasöre ve belleğe yazma kart açmaz; kurulu paketle `npx tsc` ve `localhost` isteği Otomatik modda sorulmaz (R72)
- [ ] Yalın `git push` ana daldayken ve dal bilinmiyorken sorulur; Git'in izlediği `build/` ve `cd .. && rm -rf dist` sorulur (R72)
- [ ] `pnpm build && rm -r src` Otomatik modda sorulur; Git'in yok saydığı `dist` için `rm -rf dist` sorulmaz, izlenen `dist` için sorulur
- [ ] Aynı oturumda yazılan `temizle.js`, `node temizle.js` ile çalıştırılınca sorulur
- [ ] Git yanıt vermezse işlem kritik sayılır ve agent 1 saniyeden fazla beklemez

### Bağımlılıklar
Bağımlı: F3a-08

## F3a-10 [Faz 3a] Dikkatli ve Otomatik mod

Etiketler: `faz/3a`, `tur/ozellik`, `alan/cekirdek` · Milestone: Faz 3a: Onay ve çalışma modu · GitHub: [#35](https://github.com/Mustafayildiiz/Lonca/issues/35)

### Amaç
Kullanıcının yalnızca kritik işlemde durdurulmayı seçebilmesi.

### İlgili kurallar
R27, R70, R71, R73, R79

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/risk-rules.md`
- `docs/04-database-design.md`: "Sabit değerler", "Tablolar"
- `docs/03-technical-architecture.md`: "Lonca kapalıyken"
- `docs/08-api-contract.md`: "Masaüstü komutları (Tauri)"

### Kapsam
- `work_mode_get`, `work_mode_set`, `mode.changed`; kopyada mod, okunamazsa Dikkatli
- Sorulmayan RISKY işlemde NO_DECISION ve `decision_basis` AUTO
- Skill içindeki kritik komutu iki modda da engelleme

### Kapsam dışı
- Mod penceresi (F3a-11), telefondan kapatma (F6-07)

### Kabul kriterleri
- [ ] Otomatik modda R72 tablosundaki her türden örnek sorulur, DANGEROUS engellenir; Bash ve PowerShell (R71, R72)
- [ ] Kritik olmayan RISKY işlemde NO_DECISION döner; hiçbir izin modunda kendiliğinden `allow` dönmez (R71)
- [ ] Kapatılmış DANGEROUS kuralına uyan işlem Otomatik modda sorulur (R17, R72)
- [ ] Agent'ın kendi izin sorusu Otomatik modda da kart açar ve kendiliğinden onaylanmaz (R28, R71)
- [ ] Moda geçmek bekleyen kartı onaylamaz; Lonca kapalıyken kritik işlem R26'ya göre sorulur; mod değişip Lonca kapanınca hook yeni modu kullanır, okuyamazsa Dikkatli davranır (R71)
- [ ] Otomatik modda sorulmayan RISKY işlem kayıtta işaretlidir (R73)
- [ ] Skill içindeki DANGEROUS ve kritik komut iki modda da çalışmaz; diğerleri çalışır ve kaydedilir (R79)
- [ ] Otomatik modda yalnızca kritik işlem ve agent'ın kendi izin sorusu kart açar
- [ ] Tanınmayan komut RISKY çıkar; Otomatik modda sorulmaz

### Bağımlılıklar
Bağımlı: F2-10, F3a-03, F3a-09

## F3a-11 [Faz 3a] Mod penceresi, kritik listesi ve MCP izinleri

Etiketler: `faz/3a`, `tur/ozellik`, `alan/arayuz` · Milestone: Faz 3a: Onay ve çalışma modu · GitHub: [#36](https://github.com/Mustafayildiiz/Lonca/issues/36)

### Amaç
Modu ne anlama geldiğini bilerek seçmek; neyin kritik sayıldığını görmek.

### İlgili kurallar
R19, R70, R71, R72, R73

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/05-ui-ux-guidelines.md`: "Soru kartı ve yazı alanı", "Figma"
- `docs/modules/risk-rules.md`
- `docs/08-api-contract.md`: "Masaüstü komutları (Tauri)"

### Figma kareleri
- E1-13 Oturumlar, Otomatik mod ve terminalde soruldu: `37:3344`
- E1-14 Oturumlar, mod penceresi: `37:3639`
- E9-01 Ayarlar, açık: `43:11523`
- E6-06 Kurallar, kritik listesi: `42:9755`
- E6-03 Kurallar, komut deneme: `42:9150`
- E1-03 ve E1-04 dışındaki E1 kareleri harita görünümünde çizilmiştir. Bu aşamada harita yoktur: kartı, metni ve uyarıyı kareden, yerleşimi Liste karesinden (E1-03 `36:2276`) al.

### Kapsam
- İkinci çubukta düğme; iki modun ne sorduğu, bilinen sınır, agent'ı her işlemi soran oturumlar
- Ayarlar ekranında mod satırı
- Kritik tür listesi; MCP aracına ya da sunucusuna kalıcı izin
- Komut denemede ve kartta eşleşen kritik satır

### Kabul kriterleri
- [ ] Pencere R71'deki oturum sayısını ve agent'ın kendi moduna geçiş yolunu yazar
- [ ] Mod değişikliği açık kartı kapatmaz
- [ ] MCP sunucusunun tamamına izin yalnızca bu ekrandan verilir
- [ ] Engellenen skill komutuna buradan izin verilebilir; DANGEROUS için verilemez

### Bağımlılıklar
Bağımlı: F2-03, F2-17, F3a-05, F3a-10

## F3a-12 [Faz 3a] S13 denemesi: kritik listesinin sınanması

Etiketler: `faz/3a`, `tur/deneme`, `alan/guvenlik`, `elle` · Milestone: Faz 3a: Onay ve çalışma modu · GitHub: [#37](https://github.com/Mustafayildiiz/Lonca/issues/37)

### Amaç
Listenin zararlı işlemi yakaladığını ve kullanıcıyı yormadığını ölçmek.

### İlgili kurallar
R72

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/03-technical-architecture.md`: "Önce denenecek varsayımlar"
- `docs/modules/risk-rules.md`
- `docs/09-decisions.md`

### Çalışma biçimi
- Deneme kodu `main` dalına girmez. Temizlenmiş olay örnekleri `fixtures/` altına PR ile girer.
- Sonuç kasadaki "Kararlar" belgesine yazılır ve ayrı `docs:` PR'ı ile gelir; repodaki `docs/` elle düzenlenmez. Bu PR birleşmeden bağımlı iş başlamaz. Fixture yoksa issue'yu bu PR kapatır.

### Kapsam
- Birkaç günlük gerçek işten toplanan, temizlenmiş komutlar
- Bash ve PowerShell'de 60 zararlı örnek; en az 15'i iki adımlı; `python -c` ve `node -e` ayrı sayılır

### Kabul kriterleri
- [ ] Sorulmadan geçen her zararlı örnek listeye eklenir ya da bilinen sınır yazılır
- [ ] Gerçek komutların en çok %10'u sorulur; aşılırsa liste daraltılır
- [ ] Zararlı örnekler kalıcı test olur; hiçbir örnek gerçekten çalıştırılmaz
- [ ] Kullanıcıyla birlikte elle yapılır; yapılamayan adım sonuçta açıkça yazılır

### Bağımlılıklar
Bağımlı: F3a-10

## F3a-13 [Faz 3a] Oturum ayrıntısı: Akış

Etiketler: `faz/3a`, `tur/ozellik`, `alan/arayuz` · Milestone: Faz 3a: Onay ve çalışma modu · GitHub: [#38](https://github.com/Mustafayildiiz/Lonca/issues/38)

### Amaç
Bir oturumda ne olduğunu sırayla görmek.

### İlgili kurallar
R9, R57

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/05-ui-ux-guidelines.md`: "Masaüstü ekranları", "Figma", "Kalite kuralları"
- `docs/08-api-contract.md`: "Masaüstü komutları (Tauri)"
- `docs/modules/sessions.md`

### Figma kareleri
- E2-01 Oturum ayrıntısı, açık: `39:6569`
- E2-02 Oturum ayrıntısı, koyu: `39:6725`
- E2-11 Oturum ayrıntısı, dar: `39:8076`
- E2-12 Oturum ayrıntısı, boş: `39:8184`
- E2-13 Oturum ayrıntısı, yükleniyor: `39:8258`
- E2-14 Oturum ayrıntısı, hata: `39:8303`

### Kapsam
- `session_get`; akış; 200 olaydan sonra sanal liste; listeden Enter ile açma

### Kapsam dışı
- İş dağılımı (F4-05), ad ve oturum temizleme (F4-03), Kullanım (F5-06), Terminal (F7-05)

### Kabul kriterleri
- [ ] Yeni olay gelince kullanıcının okuduğu yer kaymaz
- [ ] İçerik maskelidir ve kesildiği yer işaretlidir

### Bağımlılıklar
Bağımlı: F2-15, F3a-01

## F3a-14 [Faz 3a] Yumuşak durdurma

Etiketler: `faz/3a`, `tur/ozellik`, `alan/cekirdek` · Milestone: Faz 3a: Onay ve çalışma modu · GitHub: [#39](https://github.com/Mustafayildiiz/Lonca/issues/39)

### Amaç
Çalışan işi agent'ı öldürmeden durdurmak ve sürdüğünü göstermek.

### İlgili kurallar
R10

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/sessions.md`
- `docs/04-database-design.md`: "Oturum durumu", "Alt agent durumu", "Tablolar"
- `docs/08-api-contract.md`: "Hook kanalı", "Masaüstü komutları (Tauri)", "Hatalar"
- `docs/03-technical-architecture.md`: "Agent yetenekleri"
- `docs/05-ui-ux-guidelines.md`: "Figma", "Durum metinleri"

### Figma kareleri
- E1-30 Oturumlar, durdurma ve bekletilen mesaj: `37:9519`
- E2-05 Oturum ayrıntısı, durdurma istendi: `39:7172`
- E1-03 ve E1-04 dışındaki E1 kareleri harita görünümünde çizilmiştir. Bu aşamada harita yoktur: kartı, metni ve uyarıyı kareden, yerleşimi Liste karesinden (E1-03 `36:2276`) al.

### Kapsam
- `session_stop`, `session_stop_cancel`; `stop` yanıtı; bekleyen onayların reddi
- İsteğin silinme koşulları; yeni görev sonrası yalnızca eski alt agent'lar
- "Durdur", "durdurma istendi", "Durdurmayı kaldır"; listede ve ayrıntıda

### Kapsam dışı
- Sıradaki mesajın bekletilmesi (F3c-01)
- Bekletilen mesaj (F3c-02)

### Kabul kriterleri
- [ ] Durdurma alt agent'tan sonra ana agent'ı da durdurur; bitiş, hata ve kesme sonrası sonraki göreve taşınmaz (R10)
- [ ] Sırayla: ana agent boşta, alt agent çalışıyor → Durdur → alt agent biter → raporu gelir → ana agent'ın ilk çağrısı reddedilir. Aynısı zamanlanmış görev ve başka oturumun mesajıyla (R10). Not: başka oturumun mesajı dahil
- [ ] Durdurup yeni görev yazınca ana agent çalışır, eski alt agent'lar engelli kalır; süren iş yoksa istek tur sonunda silinir; sürdürülen oturum durdurulmuş başlamaz (R10)
- [ ] Durdurma isteği sonraki göreve taşınmaz
- [ ] Durdurulan alt agent bittikten sonra raporu gelince ana agent işe devam etmez
- [ ] Durdurduktan sonra yazılan yeni görev çalışır, eski alt agent'lar sürmez
- [ ] Boşta duran ve arkada işi olmayan oturumda "Durdur" bulunmaz
- [ ] Kapanmış oturumda `SESSION_ENDED` anlaşılır biçimde yazar

### Bağımlılıklar
Bağımlı: F1-03, F3a-01, F3a-13

## F3a-15 [Faz 3a] Tepsi, çıkış ve masaüstü bildirimi

Etiketler: `faz/3a`, `tur/ozellik`, `alan/arayuz` · Milestone: Faz 3a: Onay ve çalışma modu · GitHub: [#40](https://github.com/Mustafayildiiz/Lonca/issues/40)

### Amaç
Pencere kapalıyken korumanın sürmesi ve bekleyen isteğin duyurulması.

### İlgili kurallar
R10, R12, R55, R61, R79

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/sessions.md`
- `docs/05-ui-ux-guidelines.md`: "Masaüstü ekranları", "Figma"
- `docs/modules/approvals.md`
- `docs/modules/agent-connections.md`

### Figma kareleri
- E1-32 Oturumlar, çıkış uyarısı: `37:9979`
- E1-34 Oturumlar, tepsi ve bildirim: `37:10385`
- E1-03 ve E1-04 dışındaki E1 kareleri harita görünümünde çizilmiştir. Bu aşamada harita yoktur: kartı, metni ve uyarıyı kareden, yerleşimi Liste karesinden (E1-03 `36:2276`) al.

### Kapsam
- Tepsi menüsü: bekleyen sayısı, pencereyi aç, çık
- Açık durdurma isteği ve bekleyen onay varken çıkış uyarısı
- Yeni istek, korumasız oturum, BROKEN bağlantı ve engellenen skill komutu
- Tıklanınca Oturumlar ekranındaki kart

### Kapsam dışı
- Gömülü oturum uyarısı (F7-06), sıradaki mesaj uyarısı (F3c-02)

### Kabul kriterleri
- [ ] Pencere kapalıyken hook olayı işlenir (R12)
- [ ] Çıkışta bekleyen onaylar CANCELLED olur ve hook R26'ya göre yanıt verir
- [ ] Bildirimde maskelenmemiş bilgi bulunmaz
- [ ] Lonca öndeyken aynı istek için bildirim çıkmaz

### Bağımlılıklar
Bağımlı: F2-16, F3a-05, F3a-14

## F3a-16 [Faz 3a] İlk kurulum

Etiketler: `faz/3a`, `tur/ozellik`, `alan/arayuz` · Milestone: Faz 3a: Onay ve çalışma modu · GitHub: [#41](https://github.com/Mustafayildiiz/Lonca/issues/41)

### Amaç
Yeni kullanıcının bir agent'ı bağlayıp modunu seçmesi.

### İlgili kurallar
R1, R2, R4, R5, R70

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/agent-connections.md`
- `docs/05-ui-ux-guidelines.md`: "Masaüstü ekranları", "Figma"

### Figma kareleri
- E10-01 İlk kurulum, agent seç açık: `43:12450`
- E10-02 İlk kurulum, agent seç koyu: `43:12493`
- E10-03 İlk kurulum, agent bulunamadı: `43:12519`
- E10-04 İlk kurulum, fark: `43:12568`
- E10-05 İlk kurulum, test: `43:12606`
- E10-06 İlk kurulum, çalışma modu: `43:12643`
- E10-07 İlk kurulum, dar: `43:12680`

### Kapsam
- Agent seç, fark, bağla, test, mod; yarıda bırakma

### Kabul kriterleri
- [ ] Mod seçilmezse Dikkatli'dir
- [ ] Hiçbir adım onaysız ayar yazmaz; agent yoksa yol gösterir

### Bağımlılıklar
Bağımlı: F2-14, F3a-11

## F3a-17 [Faz 3a] Faz 3a kapanışı: izin modlarıyla gerçek denetim

Etiketler: `faz/3a`, `tur/denetim`, `alan/hook`, `elle` · Milestone: Faz 3a: Onay ve çalışma modu · GitHub: [#42](https://github.com/Mustafayildiiz/Lonca/issues/42)

### Amaç
Onay, ret ve süre dolmasının gerçek Claude Code'da beklenen sonucu verdiğini görmek.

### İlgili kurallar
R20, R25, R26, R28, R71

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/07-test-strategy.md`: "Katmanlar", "Mutlaka test edilecek davranışlar"
- `docs/10-roadmap.md`: "Yol Haritası"
- `docs/modules/approvals.md`

### Çalışma biçimi
- Kod üretmez ve PR açılmaz. Sonuç bu issue'ya yazılır; bulunan her hata ayrı issue olur, engelleyenler kapanmadan bu issue kapanmaz.

### Kapsam
- Her izin modunda onay, ret, süre dolması, Lonca kapalı; iki çalışma modunda

### Kapsam dışı
- Bulunan hataların düzeltilmesi; her biri ayrı issue olur

### Kabul kriterleri
- [ ] Mod × sonuç tablosu issue'ya yazılır ve R26 ile aynıdır
- [ ] S13 ölçütü sağlanmıştır
- [ ] Uygulamanın kendi deposunda bir iş baştan sona Lonca ile yapılır
- [ ] Kullanıcıyla birlikte elle yapılır; yapılamayan adım sonuçta açıkça yazılır

### Bağımlılıklar
Bağımlı: F2-18, F3a-06, F3a-07, F3a-11, F3a-12, F3a-14, F3a-15, F3a-16

# Faz 3b: Sorular

## F3b-01 [Faz 3b] Soru çekirdeği ve terminale bırakma

Etiketler: `faz/3b`, `tur/ozellik`, `alan/cekirdek` · Milestone: Faz 3b: Sorular · GitHub: [#43](https://github.com/Mustafayildiiz/Lonca/issues/43)

### Amaç
Agent'ın sorusunu kuyruğa almak, cevabı iletmek ya da terminale bırakmak.

### İlgili kurallar
R22, R25, R28, R66, R74, R75, R78

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/03-technical-architecture.md`: "Soruya cevap ve mesaj", "Hook çalışmazsa", "İzin sorusunu işlemle eşleme"
- `docs/04-database-design.md`: "Tablolar", "Onay durumu", "Alt agent durumu", "Sabit değerler"
- `docs/08-api-contract.md`: "Hook kanalı", "Masaüstü komutları (Tauri)", "Hatalar"

### Kapsam
- QUESTION isteği, `question_answer`, ANSWERED yanıtı, `ANSWER_INVALID`
- Cevabı bellekteki ham girdiyle eşleme
- "Diğer" metnini ve soru aracının çıktısını kaydetmeme
- `request_to_terminal`, TERMINAL durumu, `question.left`
- Terminalde "Lonca'da cevap bekliyor"; aynı sorunun ikinci kart açmaması

### Kabul kriterleri
- [ ] Tek seçim, çok seçim, "Diğer", çok soru, plan onayı, plan notu, form ve form reddi agent'a doğru ulaşır (R74). Not: bu issue'da seçmeli soru
- [ ] İçinde gizli bilgi olan sorunun cevabı doğru soruyla eşleşir; maskeli metin agent'a gitmez (R74, R31)
- [ ] Mesaj metni, form değeri ve "Diğer" cevabı veritabanında, `spool\` klasöründe, arama dizininde, günlükte ve yedekte bulunmaz; soru aracının ve form içeren MCP çağrısının çıktısı da (R78). Not: bu issue'da "Diğer" cevabı ve soru aracının çıktısı
- [ ] "Terminalde cevapla" ve süre dolması soruyu ve planı terminalde açar; ikinci kart açılmaz, "Terminalde soruldu" görünür (R66, R75)

### Bağımlılıklar
Bağımlı: F1-06, F3a-17

## F3b-02 [Faz 3b] Soru kartı

Etiketler: `faz/3b`, `tur/ozellik`, `alan/arayuz` · Milestone: Faz 3b: Sorular · GitHub: [#44](https://github.com/Mustafayildiiz/Lonca/issues/44)

### Amaç
Seçmeli soruyu onay kartıyla aynı yerde cevaplamak.

### İlgili kurallar
R61, R63, R74, R75

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/05-ui-ux-guidelines.md`: "Soru kartı ve yazı alanı", "Onay kartı", "Figma"

### Figma kareleri
- E1-22 Oturumlar, tek seçim: `37:5848`
- E1-23 Oturumlar, çok seçim: `37:6069`
- E1-03 ve E1-04 dışındaki E1 kareleri harita görünümünde çizilmiştir. Bu aşamada harita yoktur: kartı, metni ve uyarıyı kareden, yerleşimi Liste karesinden (E1-03 `36:2276`) al.

### Kapsam
- Tek ve çok seçim, "Diğer", "1 / 2", Geri, İleri, Gönder; "Terminalde cevapla"
- Kapanan kartta kopyalanabilir taslak

### Kabul kriterleri
- [ ] Yazarken gelen istek ve süre dolması taslağı silmez (R75, R76). Not: bu issue'da süre dolması ve soru taslağı; mesaj F3c-02
- [ ] Gönder'de R63 koruması çalışır; bütün kart klavyeyle cevaplanır

### Bağımlılıklar
Bağımlı: F3b-01

## F3b-03 [Faz 3b] Plan onayı

Etiketler: `faz/3b`, `tur/ozellik`, `alan/arayuz` · Milestone: Faz 3b: Sorular · GitHub: [#45](https://github.com/Mustafayildiiz/Lonca/issues/45)

### Amaç
Planı sonuna kadar görüp onaylamak ya da notla geri göndermek.

### İlgili kurallar
R63, R68, R74

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/03-technical-architecture.md`: "Soruya cevap ve mesaj", "Hook çalışmazsa"
- `docs/04-database-design.md`: "Tablolar", "Onay durumu"
- `docs/05-ui-ux-guidelines.md`: "Soru kartı ve yazı alanı", "Figma"
- `docs/08-api-contract.md`: "Hatalar"

### Figma kareleri
- E1-24 Oturumlar, plan: `37:8301`
- E1-25 Oturumlar, plan değişti: `37:8510`
- E1-26 Oturumlar, değişiklik iste: `37:8707`
- E1-03 ve E1-04 dışındaki E1 kareleri harita görünümünde çizilmiştir. Bu aşamada harita yoktur: kartı, metni ve uyarıyı kareden, yerleşimi Liste karesinden (E1-03 `36:2276`) al.

### Kapsam
- PLAN isteği; onay sonrası izin modu; `content_digest` ve `PLAN_CHANGED`
- Değişen planda eski kartın kapanması; süre uzamaz

### Kabul kriterleri
- [ ] Kart açıkken plan dosyası değişirse eski içerik onaylanamaz, yeni kart açılır (R74)
- [ ] Tek seçim, çok seçim, "Diğer", çok soru, plan onayı, plan notu, form ve form reddi agent'a doğru ulaşır (R74). Not: bu issue'da plan onayı ve plan notu
- [ ] Değişen planın eski hâli onaylanamaz

### Bağımlılıklar
Bağımlı: F3b-02

## F3b-04 [Faz 3b] MCP formu ve tanınmayan biçimler

Etiketler: `faz/3b`, `tur/ozellik`, `alan/arayuz`, `elle` · Milestone: Faz 3b: Sorular · GitHub: [#46](https://github.com/Mustafayildiiz/Lonca/issues/46)

### Amaç
MCP aracının istediği bilgiyi karttan vermek; kalan her biçimi terminale bırakmak.

### İlgili kurallar
R74, R78

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/03-technical-architecture.md`: "Soruya cevap ve mesaj"
- `docs/04-database-design.md`: "Saklama", "Alt agent durumu"
- `docs/05-ui-ux-guidelines.md`: "Soru kartı ve yazı alanı", "Figma"
- `docs/08-api-contract.md`: "Hatalar"

### Figma kareleri
- E1-27 Oturumlar, form: `37:8909`
- E1-03 ve E1-04 dışındaki E1 kareleri harita görünümünde çizilmiştir. Bu aşamada harita yoktur: kartı, metni ve uyarıyı kareden, yerleşimi Liste karesinden (E1-03 `36:2276`) al.

### Kapsam
- FORM isteği; metin, sayı, evet/hayır, seçim; zorunlu alan; `form.answered`
- Bağlantı isteği ve tanınmayan biçimi bekletmeden terminale geçirme
- Form doldurulan MCP çağrısının çıktısını atma; çağrı belirsizse sunucunun süren bütün çağrılarınınki

### Kabul kriterleri
- [ ] Tek seçim, çok seçim, "Diğer", çok soru, plan onayı, plan notu, form ve form reddi agent'a doğru ulaşır (R74). Not: bu issue'da form ve form reddi
- [ ] Bağlantı isteği ve tanınmayan biçim bekletilmeden terminale geçer; bağlantının yalnızca alan adı kaydedilir (R74)
- [ ] Mesaj metni, form değeri ve "Diğer" cevabı veritabanında, `spool\` klasöründe, arama dizininde, günlükte ve yedekte bulunmaz; soru aracının ve form içeren MCP çağrısının çıktısı da (R78). Not: bu issue'da form değeri ve MCP çıktısı
- [ ] Her soru biçimi karttan cevaplanır ya da terminale bırakılır
- [ ] Faz 3b kapanışı: S12'de çalışan her biçim gerçek Claude Code'da karttan cevaplanır ve terminale bırakılır; tablo PR'dadır
- [ ] Kullanıcıyla birlikte elle yapılır; yapılamayan adım sonuçta açıkça yazılır

### Bağımlılıklar
Bağımlı: F3b-03

# Faz 3c: Mesaj

## F3c-01 [Faz 3c] Mesaj sırası, iletim ve durdurma

Etiketler: `faz/3c`, `tur/ozellik`, `alan/cekirdek` · Milestone: Faz 3c: Mesaj · GitHub: [#47](https://github.com/Mustafayildiiz/Lonca/issues/47)

### Amaç
Mesajı oturuma bir kez iletmek; Durdur'un onunla geri alınmamasını sağlamak.

### İlgili kurallar
R10, R76, R78

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/03-technical-architecture.md`: "Soruya cevap ve mesaj"
- `docs/08-api-contract.md`: "Hook kanalı", "Masaüstü komutları (Tauri)", "Hatalar"
- `docs/modules/sessions.md`

### Kapsam
- S11'de seçilen yol; çalışan ve boştaki oturum
- `message_send`, `message_update`, `message_cancel`, `message_resend`; `message.sent`
- `MESSAGE_UNAVAILABLE`, `MESSAGE_PENDING`, `MESSAGE_DELIVERED`; mesaj alamama nedeni
- Kanal adresi ve belirteci yalnızca bellekte
- Mesajı bekletme ve yeniden gönderme; teslim ile durdurmanın tek kilitte sıralanması
- Lonca'nın mesajıyla başlayan turu tanıma

### Kabul kriterleri
- [ ] Boştaki oturum mesajla devam eder; çalışan oturumda mesaj tur sonunda bir kez iletilir; silinen mesaj gitmez (R76)
- [ ] Mesaj alamayan her durumda doğru neden yazar ve metin kaybolmaz (R76)
- [ ] Mesaj metni, form değeri ve "Diğer" cevabı veritabanında, `spool\` klasöründe, arama dizininde, günlükte ve yedekte bulunmaz; soru aracının ve form içeren MCP çağrısının çıktısı da (R78). Not: bu issue'da mesaj metni
- [ ] İki cihaz aynı anda mesaj yazarsa biri `MESSAGE_PENDING` alır; teslimle yarışan düzeltme `MESSAGE_DELIVERED` alır; yinelenen istek ikinci kez iletilmez (R76). Not: bu issue'da çekirdek; iki gerçek istemci F6-13
- [ ] Terminalde boşta duran oturum Lonca'dan yazılan mesajla devam eder (S11)
- [ ] Mesaj sıradayken Durdur'a basılır: mesaj iletilmez, durdurma sürer; yeniden gönderilince iletilir. Durdur'dan hemen önce iletilmiş mesajın turu da engellenir (R10, R76)
- [ ] Durdur, sıradaki mesajı bekletir; mesaj kendiliğinden gitmez

### Bağımlılıklar
Bağımlı: F1-06, F3b-04

## F3c-02 [Faz 3c] Mesaj yazma alanı ve cevap bekleyen oturum

Etiketler: `faz/3c`, `tur/ozellik`, `alan/arayuz`, `elle` · Milestone: Faz 3c: Mesaj · GitHub: [#48](https://github.com/Mustafayildiiz/Lonca/issues/48)

### Amaç
Soru soran oturumu ayırt etmek ve terminale geçmeden yazmak.

### İlgili kurallar
R10, R12, R76, R77, R78

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/05-ui-ux-guidelines.md`: "Durum metinleri", "Soru kartı ve yazı alanı", "Figma"
- `docs/08-api-contract.md`: "Ortak alanlar"
- `docs/modules/sessions.md`

### Figma kareleri
- E1-28 Oturumlar, mesaj: `37:9129`
- E1-29 Oturumlar, yazarken gelen istek: `37:9324`
- E1-30 Oturumlar, durdurma ve bekletilen mesaj: `37:9519`
- E1-32 Oturumlar, çıkış uyarısı: `37:9979`
- E1-03 ve E1-04 dışındaki E1 kareleri harita görünümünde çizilmiştir. Bu aşamada harita yoktur: kartı, metni ve uyarıyı kareden, yerleşimi Liste karesinden (E1-03 `36:2276`) al.

### Kapsam
- Agent'ın son mesajını yalnızca bellekte tutma; soru işaretiyle biteni işaretleme
- "Yaz", "Cevapla", "Sıradaki mesaj", "Mesaj bekletildi"; düzeltme, silme, neden yazma
- Yazarken gelen istek; korunan taslak; sıradaki mesaj varken çıkış uyarısı

### Kabul kriterleri
- [ ] Soru işaretiyle biten son mesaj "Cevabını bekliyor" yazar ve sayacı değiştirmez (R77)
- [ ] Son mesaj veritabanında, spool'da ve günlükte bulunmaz
- [ ] Yazarken gelen istek ve süre dolması taslağı silmez (R75, R76)
- [ ] Faz 3c kapanışı: gerçek Claude Code oturumu boştayken mesajla devam eder ve Durdur sıradaki mesajı bekletir
- [ ] Kullanıcıyla birlikte elle yapılır; yapılamayan adım sonuçta açıkça yazılır

### Bağımlılıklar
Bağımlı: F3b-04, F3c-01

# Faz 4: Kayıt ekranı ve harita

## F4-01 [Faz 4] Kayıt sorgusu ve ekranı

Etiketler: `faz/4`, `tur/ozellik`, `alan/veri` · Milestone: Faz 4: Kayıt ekranı ve harita · GitHub: [#49](https://github.com/Mustafayildiiz/Lonca/issues/49)

### Amaç
Geçmişte ne olduğunu hızlı bulmak ve ayrıntısına bakmak.

### İlgili kurallar
R30, R32, R57, R73

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/audit-log.md`
- `docs/04-database-design.md`: "Tablolar"
- `docs/08-api-contract.md`: "Masaüstü komutları (Tauri)"
- `docs/05-ui-ux-guidelines.md`: "Masaüstü ekranları", "Figma", "Kalite kuralları"

### Figma kareleri
- E4-01 Kayıt, açık: `41:7642`
- E4-02 Kayıt, koyu: `41:7845`
- E4-03 Kayıt, sorulmayanlar: `41:8048`
- E4-04 Kayıt, ayrıntı: `41:8167`
- E4-07 Kayıt, sonuç yok: `41:8876`
- E4-09 Kayıt, boş: `41:9039`
- E4-10 Kayıt, yükleniyor: `41:9106`
- E4-11 Kayıt, hata: `41:9151`
- E4-12 Kayıt, dar: `41:9195`

### Kapsam
- `events_query`: proje, agent, seviye, karar, tarih, metin; sayfalama
- Otomatik modda sorulmayanları süzme
- Süzgeçler, arama, ayrıntı, sanal liste

### Kapsam dışı
- Temizleme (F4-03), dışa aktarma (F4-02)

### Kabul kriterleri
- [ ] Otomatik modda sorulmayan RISKY işlem kayıtta işaretlidir (R73)
- [ ] 100.000 olayda süzme sonucu 500 ms'den kısa sürede gelir
- [ ] Kayıtta düzenleme eylemi yoktur
- [ ] "İzin verildi", "çalıştı" ve "hata verdi" ayrı görünür

### Bağımlılıklar
Bağımlı: F3a-17

## F4-02 [Faz 4] Dışa aktarma ve saklama süresi

Etiketler: `faz/4`, `tur/ozellik`, `alan/veri` · Milestone: Faz 4: Kayıt ekranı ve harita · GitHub: [#50](https://github.com/Mustafayildiiz/Lonca/issues/50)

### Amaç
Süzülen kaydı dosyaya almak ve kaydın sonsuza kadar büyümemesi.

### İlgili kurallar
R33, R34

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/audit-log.md`
- `docs/08-api-contract.md`: "Masaüstü komutları (Tauri)"
- `docs/05-ui-ux-guidelines.md`: "Figma"
- `docs/04-database-design.md`: "Saklama"

### Figma kareleri
- E4-08 Kayıt, dışa aktarma: `41:8944`
- E9-04 Ayarlar, saklama onayı: `43:11976`

### Kapsam
- `events_export`; JSONL ve CSV; kullanıcının seçtiği konum
- Günlük silme; 30, 90, 365 gün ya da sınırsız; süre kısaltma onayı

### Kabul kriterleri
- [ ] Dışa aktarılan JSONL ve CSV geri okunabilir, maskelidir (R33)
- [ ] CSV'de formül gibi başlayan değer tablolama programında çalışmaz
- [ ] Saklama süresi dolan kayıtlar silinir, kurallar kalır
- [ ] Açık oturum ve bekleyen onay silinmez

### Bağımlılıklar
Bağımlı: F2-03, F4-01

## F4-03 [Faz 4] İçerik temizleme ve oturum silme

Etiketler: `faz/4`, `tur/ozellik`, `alan/veri` · Milestone: Faz 4: Kayıt ekranı ve harita · GitHub: [#51](https://github.com/Mustafayildiiz/Lonca/issues/51)

### Amaç
Maskeden kaçmış bilgiyi, kullanıcının bilerek onaylamasıyla Lonca'nın bütün dosyalarından silmek.

### İlgili kurallar
R53, R65

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/04-database-design.md`: "Saklama", "Tablolar"
- `docs/modules/audit-log.md`
- `docs/08-api-contract.md`: "Masaüstü komutları (Tauri)", "Hatalar"
- `docs/05-ui-ux-guidelines.md`: "Figma"

### Figma kareleri
- E4-05 Kayıt, temizleme onayı: `41:8402`
- E4-06 Kayıt, temizlenmiş: `41:8646`
- E2-06 Oturum ayrıntısı, oturumu sil: `39:7330`
- E2-07 Oturum ayrıntısı, adı temizle: `39:7493`

### Kapsam
- `event_clear`, `session_title_clear`, `session_delete`; `SESSION_ACTIVE`; `content.cleared`
- Bağlı alanlar, arama dizini, WAL, `spool\bad\`, eski yedekler ve yeni yedek
- Onay pencereleri; temizlenmiş kayıt görünümü; yedeklerin de silineceği ve dışa aktarılan dosyaların etkilenmediği

### Kabul kriterleri
- [ ] Temizlenen metin veritabanı, WAL, arama dizini, `spool\bad\` ve yedek dosyalarında ham arama ile bulunmaz (R53)
- [ ] Oturum adı kesilmeden önce maskelenir; "şifre: …", "Şifre: …" ve "ŞİFRE: …" görünmez; temizlenen ad olaylarda, arama dizininde ve yedekte bulunmaz, yeniden dolmaz (R65, R31, R53)
- [ ] Temizlenen içerik veritabanı, arama ve yedek dosyalarında bulunmaz
- [ ] Açık oturumun adı temizlenebilir ve yeniden dolmaz
- [ ] Yeni yedek alınamazsa eskiler silinmez ve kullanıcıya söylenir
- [ ] Bekleyen isteği olan işlem temizlenemez
- [ ] Oturum silme yalnızca kapanmış oturumda bulunur
- [ ] Temizlenen kayıtta zaman, tür ve karar durur

### Bağımlılıklar
Bağımlı: F3a-13, F4-01

## F4-04 [Faz 4] Günlük yedek ve geri yükleme

Etiketler: `faz/4`, `tur/ozellik`, `alan/veri` · Milestone: Faz 4: Kayıt ekranı ve harita · GitHub: [#52](https://github.com/Mustafayildiiz/Lonca/issues/52)

### Amaç
Veritabanı bozulunca kuralları ve kaydı kaybetmemek.

### İlgili kurallar
R59

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/04-database-design.md`: "Kaybolma ve yedek"
- `docs/modules/audit-log.md`
- `docs/05-ui-ux-guidelines.md`: "Figma"

### Figma kareleri
- E1-33 Oturumlar, güncelleme ve yedek: `39:6457`
- E1-03 ve E1-04 dışındaki E1 kareleri harita görünümünde çizilmiştir. Bu aşamada harita yoktur: kartı, metni ve uyarıyı kareden, yerleşimi Liste karesinden (E1-03 `36:2276`) al.

### Kapsam
- Günlük `VACUUM INTO`, son 7 yedek; bozuk dosyayı kenara alma
- Kuralları, kapatılan kuralları ve modu kopyayla karşılaştırma; kaybı bildirme

### Kapsam dışı
- Telefon eşleşmelerini geçersiz sayma (F6-03)

### Kabul kriterleri
- [ ] Bozuk veritabanında yedek ve yeni kurallar geri gelir, eski telefon eşleşmesi çalışmaz (R59, R47). Not: bu issue'da yedek ve kurallar; telefon F6-03
- [ ] Bozuk veritabanında son yedek ve kurallar geri gelir

### Bağımlılıklar
Bağımlı: F4-03

## F4-05 [Faz 4] Agent bağları ve iş dağılımı

Etiketler: `faz/4`, `tur/ozellik`, `alan/cekirdek` · Milestone: Faz 4: Kayıt ekranı ve harita · GitHub: [#53](https://github.com/Mustafayildiiz/Lonca/issues/53)

### Amaç
İşi kimin kime verdiğini tahmin etmeden bulmak ve ağaçta göstermek.

### İlgili kurallar
R36, R37, R38, R39

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/delegation-map.md`
- `docs/03-technical-architecture.md`: "Alt agent bağları"
- `docs/04-database-design.md`: "Tablolar", "Alt agent durumu"
- `docs/05-ui-ux-guidelines.md`: "Figma", "Masaüstü ekranları"

### Figma kareleri
- E2-01 Oturum ayrıntısı, açık: `39:6569`
- E2-02 Oturum ayrıntısı, koyu: `39:6725`
- E2-03 Oturum ayrıntısı, agent'a süzülmüş: `39:6881`
- E2-04 Oturum ayrıntısı, üst agent belirsiz: `39:7012`
- E2-11 Oturum ayrıntısı, dar: `39:8076`

### Kapsam
- `agent_links`: DELEGATION, RESULT, MESSAGE; maskeli özet
- Telemetriden üst agent; 30 saniye sonra "üst agent bildirilmedi"; ilk bildirilen sabit
- Ağaç: görev, durum, süre; seçince akış ve onaylar süzülür; dar pencerede sekme

### Kapsam dışı
- Kullanımın süzülmesi (F5-06)

### Kabul kriterleri
- [ ] DELEGATION, RESULT ve MESSAGE bağları doğru yönde kurulur (R37)
- [ ] Üst agent üç durumda doğru gösterilir (R38)
- [ ] Doğrudan alt agent ana agent'a işaretsiz bağlanır
- [ ] Telemetri yoksa 30 saniye sonra "üst agent bildirilmedi" yazar
- [ ] İki düzeyli alt agent doğru ağaçta görünür
- [ ] Düğüm seçilince akış ve onaylar süzülür

### Bağımlılıklar
Bağımlı: F2-16, F3a-13, F3a-17

## F4-06 [Faz 4] Listede alt agent satırları ve iş zinciri

Etiketler: `faz/4`, `tur/ozellik`, `alan/arayuz` · Milestone: Faz 4: Kayıt ekranı ve harita · GitHub: [#54](https://github.com/Mustafayildiiz/Lonca/issues/54)

### Amaç
Onay isteyen alt agent'ı kaçırmamak ve riskli komutun kimden geldiğini görmek.

### İlgili kurallar
R21, R36, R38, R60, R62, R63, R69

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/delegation-map.md`
- `docs/05-ui-ux-guidelines.md`: "Tema: Kol", "Biçim", "Figma", "Onay kartı"
- `docs/04-database-design.md`: "Alt agent durumu"
- `docs/03-technical-architecture.md`: "Alt agent bağları"
- `docs/modules/approvals.md`

### Figma kareleri
- E1-03 Oturumlar, Liste açık: `36:2276`
- E1-04 Oturumlar, Liste koyu: `36:2525`

### Kapsam
- "+N agent", "+N biten", açma ve katlama; "+1 işlem"
- Bitenlerin 40 dakika sonra çıkması
- `Claude Code › reviewer › test-runner`; "belirleniyor"; sığmazsa ortadan kısaltma ve ipucu

### Kabul kriterleri
- [ ] Onay bekleyen alt agent ve üstleri katlıyken de görünür; "+N agent" bitenleri saymaz, haber alınamayanı biten göstermez; karar verilen alt agent sonucu yazılmadan katlanmaz (R62)
- [ ] Aynı agent'ın iki isteği ayrı kararlanır ve satırda "+1 işlem" görünür (R62)
- [ ] Satır sırası sabittir; biten ve eski oturumlar doğru zamanda çıkar ya da "Daha eski" altına iner (R69)
- [ ] Kart açıkken üstünde satır eklenir, çıkar ya da düğüm taşınırsa Onayla 0 px oynar (960×640 ve 1440 px) (R63). Not: bu issue'da alt agent satırları
- [ ] Onay bekleyen alt agent ve üstleri katlıyken de görünür
- [ ] Kartta iş zinciri görünür
- [ ] Üst bilgi sonradan gelince kartın düğmeleri oynamaz

### Bağımlılıklar
Bağımlı: F3a-04, F3a-05, F4-05

## F4-07 [Faz 4] Kurulum paketi, güncelleme ve kaldırma

Etiketler: `faz/4`, `tur/altyapi`, `alan/paket` · Milestone: Faz 4: Kayıt ekranı ve harita · GitHub: [#55](https://github.com/Mustafayildiiz/Lonca/issues/55)

### Amaç
Lonca'yı kurabilmek; gidince ya da yenilenince agent'ın çalışmaya devam etmesi.

### İlgili kurallar
R56

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/03-technical-architecture.md`: "Yerel dosyalar"
- `docs/11-development-workflow.md`: "CI", "Yayın"
- `docs/modules/agent-connections.md`
- `docs/09-decisions.md`
- `docs/05-ui-ux-guidelines.md`: "Figma"

### Figma kareleri
- E7-07 Bağlantılar, yeniden bağla: `43:10999`
- E1-33 Oturumlar, güncelleme ve yedek: `39:6457`
- E1-03 ve E1-04 dışındaki E1 kareleri harita görünümünde çizilmiştir. Bu aşamada harita yoktur: kartı, metni ve uyarıyı kareden, yerleşimi Liste karesinden (E1-03 `36:2276`) al.

### Kapsam
- Kullanıcı düzeyinde kurulum; program ve veri ayrı klasörde
- CI'da paket işi (ana dal ve etiket) ve SHA-256
- Kaldırmadan önce bağlantıları sökme; sökülemezse durma ve elle yapılacak adım
- Güncelleme öncesi bekleyen onayları iptal etme ve hook süreçlerini kapatma
- İlk açılışta "yeniden bağla"

### Kapsam dışı
- Kod imzası ve otomatik güncelleme (K14)

### Kabul kriterleri
- [ ] Temiz bir Windows kullanıcısında kurulur, açılır ve ilk kurulum başlar
- [ ] "Uygulama verisini sil" yalnızca veri klasörünü siler
- [ ] Kaldırma sonrası agent ayarında Lonca kaydı kalmaz ve agent çalışır; varsayılan seçenekle güncelleme sonrası bağlantı durur ya da "yeniden bağla" görünür (R56)
- [ ] Güncelleme sonrası sökülen bağlantı kullanıcıya bildirilir ve tek adımda geri gelir
- [ ] Bekleyen onay varken yapılan güncellemede işlem sorulmadan geçmez

### Bağımlılıklar
Bağımlı: F3a-17, F4-04

## F4-08 [Faz 4] Kurulu uygulamada uçtan uca test

Etiketler: `faz/4`, `tur/altyapi`, `alan/altyapi` · Milestone: Faz 4: Kayıt ekranı ve harita · GitHub: [#56](https://github.com/Mustafayildiiz/Lonca/issues/56)

### Amaç
Kurulu pakette bir onay turunun çalıştığını her birleştirmede görmek.

### İlgili kurallar
R20

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/07-test-strategy.md`: "Katmanlar"
- `docs/11-development-workflow.md`: "CI"

### Kapsam
- Playwright ile WebView2 bağlantısı; sahte agent ile onay ve ret

### Kabul kriterleri
- [ ] Ana dala birleşince CI'da çalışır; hata verince ekran görüntüsü saklanır
- [ ] Yayımlanan pakette uzaktan hata ayıklama açık değildir

### Bağımlılıklar
Bağımlı: F1-07, F4-07

## F4-09 [Faz 4] Kontrol noktası: paket gerçek işte

Etiketler: `faz/4`, `tur/denetim`, `alan/paket`, `elle` · Milestone: Faz 4: Kayıt ekranı ve harita · GitHub: [#57](https://github.com/Mustafayildiiz/Lonca/issues/57)

### Amaç
Harita işine başlamadan önce kalan her şeyin gerçek işte yettiğini görmek.

### İlgili kurallar
R56, R60

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/10-roadmap.md`: "Yol Haritası"
- `docs/07-test-strategy.md`: "Katmanlar"
- `docs/11-development-workflow.md`: "Yayın"

### Çalışma biçimi
- Kod üretmez ve PR açılmaz. Sonuç bu issue'ya yazılır; bulunan her hata ayrı issue olur, engelleyenler kapanmadan bu issue kapanmaz.

### Kapsam
- Kurulum, güncelleme, kaldırma ve günlük kullanım listesi

### Kapsam dışı
- Bulunan hataların düzeltilmesi; her biri ayrı issue olur

### Kabul kriterleri
- [ ] Kullanıcı karar verir: harita 0.1'de mi, sonraki sürümde mi. S9 (a) olumsuzsa 0.1 Liste ile yayımlanır
- [ ] Ertelenirse F4-10 – F4-13 sonraki sürüme taşınır, F4-14 bunları beklemez
- [ ] Kullanıcıyla birlikte elle yapılır; yapılamayan adım sonuçta açıkça yazılır

### Bağımlılıklar
Bağımlı: F3c-02, F4-02, F4-03, F4-05, F4-06, F4-07, F4-08

## F4-10 [Faz 4] Harita: yerleşim ve hareket motoru

Etiketler: `faz/4`, `tur/ozellik`, `alan/arayuz` · Milestone: Faz 4: Kayıt ekranı ve harita · GitHub: [#58](https://github.com/Mustafayildiiz/Lonca/issues/58)

### Amaç
Satır, kol ve düğüm konumlarını zamandan hesaplamak.

### İlgili kurallar
R60, R64

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/05-ui-ux-guidelines.md`: "Tema: Kol", "Biçim", "Hareket"
- `docs/modules/delegation-map.md`
- `docs/09-decisions.md`

### Figma kareleri
- E1-01 Oturumlar, Harita açık: `23:3`
- E1-12 Oturumlar, kalabalık: `36:5663`

### Kapsam
- 40 dakikalık eksen; sol kenarda kesilen kol; duran agent'ın düğümü
- Tek yay döngüsü; yarıda yön değiştirme; "hareketi azalt"

### Kabul kriterleri
- [ ] Saatler önce başlamış ve durmuş oturumun adı ve düğümü ekranda kalır (960×640 ve 1440 px) (R64)
- [ ] Yerleşim, çizimden bağımsız test edilir
- [ ] Boştayken döngü durur

### Bağımlılıklar
Bağımlı: F1-05, F4-09

## F4-11 [Faz 4] Harita: kollar, düğümler ve cam

Etiketler: `faz/4`, `tur/ozellik`, `alan/arayuz` · Milestone: Faz 4: Kayıt ekranı ve harita · GitHub: [#59](https://github.com/Mustafayildiiz/Lonca/issues/59)

### Amaç
Onaylanan harita görünümünü çizmek.

### İlgili kurallar
R36, R55, R60, R64

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/05-ui-ux-guidelines.md`: "Tema: Kol", "Renk", "Biçim", "Cam", "Figma"
- `docs/modules/delegation-map.md`

### Figma kareleri
- E1-01 Oturumlar, Harita açık: `23:3`
- E1-02 Oturumlar, Harita koyu: `23:327`
- E1-05 Oturumlar, dar 960: `36:5077`
- E1-06 Oturumlar, dar İngilizce: `36:5370`
- E1-07 Oturumlar, agent bağlı değil: `36:3357`
- E1-08 Oturumlar, oturum yok: `36:3403`
- E1-09 Oturumlar, bekleyen yok: `36:3447`
- E1-10 Oturumlar, yükleniyor: `36:3628`
- E1-11 Oturumlar, hata: `36:3675`
- E1-12 Oturumlar, kalabalık: `36:5663`

### Kapsam
- Kol türleri, damgalar, dallanma ve katılma; zaman ekseni, "Şimdi" sütunu, mercek
- Harita ve Liste seçici; karşıtlık temasında Liste
- Düğüm seçilince oturum ayrıntısı o agent'a süzülür (R39)

### Kapsam dışı
- Kart (F4-12), soru ve mesaj (F4-12)

### Kabul kriterleri
- [ ] Saatler önce başlayan kolun adı ve düğümü ekranda kalır
- [ ] 50 alt agent'lı oturumda hepsi açıkken harita S9'daki ölçütü sağlar

### Bağımlılıklar
Bağımlı: F4-06, F4-10

## F4-12 [Faz 4] Haritada kart, soru, mesaj ve durdurma

Etiketler: `faz/4`, `tur/ozellik`, `alan/arayuz` · Milestone: Faz 4: Kayıt ekranı ve harita · GitHub: [#60](https://github.com/Mustafayildiiz/Lonca/issues/60)

### Amaç
Listede yapılan her işin haritada da, kolun ucunda yapılması.

### İlgili kurallar
R10, R60, R61, R62, R63, R66, R67, R68, R74, R76

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/05-ui-ux-guidelines.md`: "Onay kartı", "Hareket", "Figma", "Soru kartı ve yazı alanı"
- `docs/modules/approvals.md`

### Figma kareleri
- E1-01 Oturumlar, Harita açık: `23:3`
- E1-13 Oturumlar, Otomatik mod ve terminalde soruldu: `37:3344`
- E1-15 Oturumlar, uzun işlem: `37:3954`
- E1-16 Oturumlar, süre dolmak üzere ve iki istek: `37:4165`
- E1-17 Oturumlar, kural önizlemesi: `37:4455`
- E1-18 Oturumlar, notla ret: `37:4738`
- E1-19 Oturumlar, telefondan onaylandı: `37:5003`
- E1-20 Oturumlar, süre doldu: `37:5282`
- E1-21 Oturumlar, karardan sonra: `37:5567`
- E1-14 Oturumlar, mod penceresi: `37:3639`
- E1-22 Oturumlar, tek seçim: `37:5848`
- E1-23 Oturumlar, çok seçim: `37:6069`
- E1-24 Oturumlar, plan: `37:8301`
- E1-25 Oturumlar, plan değişti: `37:8510`
- E1-26 Oturumlar, değişiklik iste: `37:8707`
- E1-27 Oturumlar, form: `37:8909`
- E1-28 Oturumlar, mesaj: `37:9129`
- E1-29 Oturumlar, yazarken gelen istek: `37:9324`
- E1-30 Oturumlar, durdurma ve bekletilen mesaj: `37:9519`
- E1-31 Oturumlar, engellenen işlem: `39:6240`

### Kapsam
- Listedeki kartın aynı bileşeni; sarı uç, karta uzanma ve geri çekilme
- Katlama, "+1 işlem", "Terminalde soruldu"
- Soru, plan, form, mesaj, durdurma ve uyarılar; var olan bileşenlerle

### Kabul kriterleri
- [ ] Kart açıkken üstünde satır eklenir, çıkar ya da düğüm taşınırsa Onayla 0 px oynar (960×640 ve 1440 px) (R63)
- [ ] Kart yerine oturduktan sonra 100 ve 450 ms'de, sistem süresi 900 ms iken 850 ms'de gelen tık onaylamaz; hareket açık ve kapalıyken (R63). Not: haritada yeniden
- [ ] R61, R62, R63 ve R68 testleri iki görünümde de çalışır
- [ ] Harita ve Liste aynı oturumları gösterir
- [ ] Görünüm değişince açık kart ve yazılan taslak korunur

### Bağımlılıklar
Bağımlı: F4-11

## F4-13 [Faz 4] Harita: klavye, erişilebilirlik ve geçiş hareketleri

Etiketler: `faz/4`, `tur/ozellik`, `alan/arayuz` · Milestone: Faz 4: Kayıt ekranı ve harita · GitHub: [#61](https://github.com/Mustafayildiiz/Lonca/issues/61)

### Amaç
Haritanın fare olmadan ve hareketsiz de kullanılabilmesi.

### İlgili kurallar
R60

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/05-ui-ux-guidelines.md`: "Hareket", "Kalite kuralları", "Figma"

### Figma kareleri
- E1-35 Oturumlar, klavye odağı: `47:13377`

### Kapsam
- Ok tuşları, Enter, odak halkası; ekran okuyucu adları
- Yeni işlem ışığı, açma ve katlama, Harita ve Liste geçişi

### Kabul kriterleri
- [ ] Harita ve Liste aynı oturum, agent, durum ve bekleyen işlemleri verir; ikisi de klavyeyle kullanılır (R60)
- [ ] S9 ölçütü son hâliyle yeniden ölçülür
- [ ] Kullanıcıdan `/review-animations` çalıştırması istenir

### Bağımlılıklar
Bağımlı: F4-12

## F4-14 [Faz 4] 0.1 yayını

Etiketler: `faz/4`, `tur/yayin`, `alan/paket`, `elle` · Milestone: Faz 4: Kayıt ekranı ve harita · GitHub: [#62](https://github.com/Mustafayildiiz/Lonca/issues/62)

### Amaç
İlk kullanılabilir sürümü yayımlamak.

### İlgili kurallar
R51

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/01-project-overview.md`
- `docs/09-decisions.md`
- `docs/10-roadmap.md`: "Yol Haritası"
- `docs/11-development-workflow.md`: "Yayın"
- `docs/06-authentication-authorization.md`: "Güvenlik sınırı", "Maskeleme"

### Kapsam
- README (İngilizce ve Türkçe): ne işe yarar, kurulum, ekran görüntüsü, demo
- README sınırları: yalıtım değildir, maskeleme garanti değildir, betik sınırı, SmartScreen ve Smart App Control
- K14'ün (kod imzası) yeniden değerlendirilmesi; karar kullanıcının
- GitHub Releases: değişiklik listesi ve SHA-256

### Kabul kriterleri
- [ ] Bir hafta gerçek işte kullanılmıştır; soru sayısı yazılır
- [ ] Sürüm öncesi gerçek agent kontrol listesi geçer
- [ ] Yayın kullanıcının onayıyla yapılır
- [ ] Kullanıcıyla birlikte elle yapılır; yapılamayan adım sonuçta açıkça yazılır

### Bağımlılıklar
Bağımlı: F4-13

# Faz 5: Kullanım ve yeni agent'lar

## F5-01 [Faz 5] S2 denemesi: Codex

Etiketler: `faz/5`, `tur/deneme`, `alan/adaptor`, `elle` · Milestone: Faz 5: Kullanım ve yeni agent'lar · GitHub: henüz açılmadı

### Amaç
Codex'te neyin gerçekten çalıştığını görmek.

### İlgili kurallar
R26, R28, R54, R74, R76, R79

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/03-technical-architecture.md`: "Agent yetenekleri", "Hook çalışmazsa", "En düşük sürümler", "Önce denenecek varsayımlar"
- `docs/09-decisions.md`

### Çalışma biçimi
- Deneme kodu `main` dalına girmez. Temizlenmiş olay örnekleri `fixtures/` altına PR ile girer.
- Sonuç kasadaki "Kararlar" belgesine yazılır ve ayrı `docs:` PR'ı ile gelir; repodaki `docs/` elle düzenlenmez. Bu PR birleşmeden bağımlı iş başlamaz. Fixture yoksa issue'yu bu PR kapatır.

### Kapsam
- S2 satırındaki bütün sorular; `127.0.0.1` adresine telemetri; en düşük sürüm

### Kabul kriterleri
- [ ] 03'teki "S2'de denenecek" her hücrenin sonucu yazılıdır
- [ ] Temizlenmiş fixture'lar eklenir
- [ ] F5-07 – F5-10'un kapsamı sonuca göre güncellenir
- [ ] Kullanıcıyla birlikte elle yapılır; yapılamayan adım sonuçta açıkça yazılır

### Bağımlılıklar
Bağımlı: F4-14

## F5-02 [Faz 5] S3 denemesi: Copilot CLI

Etiketler: `faz/5`, `tur/deneme`, `alan/adaptor`, `elle` · Milestone: Faz 5: Kullanım ve yeni agent'lar · GitHub: henüz açılmadı

### Amaç
Copilot CLI'da neyin gerçekten çalıştığını görmek.

### İlgili kurallar
R26, R42, R54, R74, R76, R79

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/03-technical-architecture.md`: "Agent yetenekleri", "Agent ayar dosyaları", "Önce denenecek varsayımlar"
- `docs/09-decisions.md`

### Çalışma biçimi
- Deneme kodu `main` dalına girmez. Temizlenmiş olay örnekleri `fixtures/` altına PR ile girer.
- Sonuç kasadaki "Kararlar" belgesine yazılır ve ayrı `docs:` PR'ı ile gelir; repodaki `docs/` elle düzenlenmez. Bu PR birleşmeden bağımlı iş başlamaz. Fixture yoksa issue'yu bu PR kapatır.

### Kapsam
- S3 satırındaki bütün sorular; en düşük sürüm

### Kabul kriterleri
- [ ] 03'teki "S3'te denenecek" her hücrenin sonucu yazılıdır
- [ ] Temizlenmiş fixture'lar eklenir
- [ ] F5-11 – F5-14'ün kapsamı sonuca göre güncellenir
- [ ] Kullanıcıyla birlikte elle yapılır; yapılamayan adım sonuçta açıkça yazılır

### Bağımlılıklar
Bağımlı: F4-14

## F5-03 [Faz 5] Kullanım kaydı

Etiketler: `faz/5`, `tur/ozellik`, `alan/veri` · Milestone: Faz 5: Kullanım ve yeni agent'lar · GitHub: henüz açılmadı

### Amaç
Token kullanımını bir kez ve doğru oturuma yazmak.

### İlgili kurallar
R40, R42, R55

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/usage-costs.md`
- `docs/04-database-design.md`: "Tablolar"
- `docs/08-api-contract.md`: "OTLP alıcısı"

### Kapsam
- `usage` ve `app_runs` tabloları; OTLP'den token ve maliyet
- 60 saniye bekletme, korumasız oturum, `dropped_usage`; `usage.changed`

### Kabul kriterleri
- [ ] Lonca kapalı kaldıysa ya da kayıt atıldıysa toplam "eksik" görünür (R42)
- [ ] Aynı istek iki kez gelince bir kez sayılır

### Bağımlılıklar
Bağımlı: F4-14

## F5-04 [Faz 5] Maliyet hesabı

Etiketler: `faz/5`, `tur/ozellik`, `alan/cekirdek` · Milestone: Faz 5: Kullanım ve yeni agent'lar · GitHub: henüz açılmadı

### Amaç
Maliyeti kaynağıyla birlikte vermek.

### İlgili kurallar
R41, R43

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/usage-costs.md`
- `docs/04-database-design.md`: "Tablolar", "Sabit değerler"

### Kapsam
- REPORTED ve ESTIMATED; uygulamayla gelen tarihli fiyat tablosu

### Kabul kriterleri
- [ ] Fiyatı bilinmeyen modelde tutar yerine yalnızca token görünür
- [ ] Fiyat tablosu internetten güncellenmez; kaynağı ve tarihi yazılıdır

### Bağımlılıklar
Bağımlı: F5-03

## F5-05 [Faz 5] Kullanım ekranı

Etiketler: `faz/5`, `tur/ozellik`, `alan/arayuz` · Milestone: Faz 5: Kullanım ve yeni agent'lar · GitHub: henüz açılmadı

### Amaç
Gün, proje, agent ve modele göre kullanımı görmek.

### İlgili kurallar
R4, R40, R41, R42, R43

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/usage-costs.md`
- `docs/05-ui-ux-guidelines.md`: "Figma", "Masaüstü ekranları"
- `docs/08-api-contract.md`: "Masaüstü komutları (Tauri)"

### Figma kareleri
- E5-01 Kullanım, açık: `42:10429`
- E5-02 Kullanım, koyu: `42:10566`
- E5-03 Kullanım, eksik: `42:10703`
- E5-04 Kullanım, takip kapalı: `42:10842`
- E5-05 Kullanım, veri yok: `42:10902`
- E5-06 Kullanım, yükleniyor: `42:10960`
- E5-07 Kullanım, hata: `42:11021`
- E5-08 Kullanım, dar: `42:11081`

### Kapsam
- `usage_query`; "veri yok", "eksik", takip kapalı nedeni

### Kabul kriterleri
- [ ] Veri yokken sıfır yazılmaz (R42)
- [ ] Lonca oturum sırasında kapalı kaldıysa "eksik" yazar
- [ ] Takip kapalı ya da veri yoksa sıfır değil "veri yok" yazar
- [ ] Ekranda tutarın abonelik faturası olmadığı belirtilir

### Bağımlılıklar
Bağımlı: F5-04

## F5-06 [Faz 5] Oturum ayrıntısı: Kullanım

Etiketler: `faz/5`, `tur/ozellik`, `alan/arayuz` · Milestone: Faz 5: Kullanım ve yeni agent'lar · GitHub: henüz açılmadı

### Amaç
Bir oturumun kullanımını agent'lara göre görmek.

### İlgili kurallar
R39, R40

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/usage-costs.md`
- `docs/modules/delegation-map.md`
- `docs/05-ui-ux-guidelines.md`: "Figma"

### Figma kareleri
- E2-08 Oturum ayrıntısı, Kullanım 0.2: `39:7658`

### Kapsam
- Kullanım sekmesi; seçili agent'a süzme

### Kabul kriterleri
- [ ] Oturum toplamı, ana agent ile alt agent'ların toplamına eşittir

### Bağımlılıklar
Bağımlı: F5-05

## F5-07 [Faz 5] Codex: olay ve karar

Etiketler: `faz/5`, `tur/ozellik`, `alan/adaptor` · Milestone: Faz 5: Kullanım ve yeni agent'lar · GitHub: henüz açılmadı

### Amaç
Codex işlemlerini aynı kurallarla denetlemek.

### İlgili kurallar
R10, R26, R28, R57

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/03-technical-architecture.md`: "Agent yetenekleri", "Hook çalışmazsa", "Komut ayrıştırma"
- `docs/08-api-contract.md`: "Hook kanalı"
- `docs/modules/approvals.md`

### Kapsam
- Olay çevirme, yanıt biçimi, izin sorusu, durdurma; karar yoksa engelleme ve gerekçe

### Kabul kriterleri
- [ ] Her agent için karar yoksa davranış, tüm izin modlarıyla (R25, R26). Not: bu issue'da Codex
- [ ] Fixture testleri Claude Code ile aynı ortak senaryoları geçer

### Bağımlılıklar
Bağımlı: F5-01

## F5-08 [Faz 5] Codex: bağlantı

Etiketler: `faz/5`, `tur/ozellik`, `alan/adaptor` · Milestone: Faz 5: Kullanım ve yeni agent'lar · GitHub: henüz açılmadı

### Amaç
Codex'i ayarını bozmadan bağlamak.

### İlgili kurallar
R1, R2, R3, R4, R5, R18, R54, R55, R56

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/agent-connections.md`
- `docs/03-technical-architecture.md`: "Agent ayar dosyaları", "En düşük sürümler"
- `docs/05-ui-ux-guidelines.md`: "Figma"

### Figma kareleri
- E7-01 Bağlantılar, açık: `43:10273`
- E7-03 Bağlantılar, bozuk, güven bekliyor, eski sürüm: `43:10495`
- E7-04 Bağlantılar, fark: `43:10616`

### Kapsam
- Algılama, `hooks.json` ve `config.toml` (biçimi koruyarak), `CODEX_HOME`, NEEDS_TRUST, test, sökme
- Hook'ları kapatan proje ayarını izleme; bilinen sınırlar

### Kabul kriterleri
- [ ] Ayar dosyasına kur–kaldır sonrası kullanıcının içeriği aynıdır (R2, R3). Not: bu issue'da Codex
- [ ] Güven onayı verilene kadar bağlı görünmez

### Bağımlılıklar
Bağımlı: F5-07

## F5-09 [Faz 5] Codex: alt agent, soru, mesaj ve skill

Etiketler: `faz/5`, `tur/ozellik`, `alan/adaptor` · Milestone: Faz 5: Kullanım ve yeni agent'lar · GitHub: henüz açılmadı

### Amaç
Codex'in desteklediği kalan yetenekleri açmak, desteklemediğini yazmak.

### İlgili kurallar
R36, R37, R38, R70, R71, R72, R73, R74, R75, R76, R77, R78, R79

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/03-technical-architecture.md`: "Agent yetenekleri"
- `docs/modules/delegation-map.md`
- `docs/09-decisions.md`

### Kapsam
- S2'de çalışan her yetenek; çalışmayanda ekranda neden

### Kabul kriterleri
- [ ] Desteklenmeyen yetenek için düğme yerine açıklama görünür
- [ ] Otomatik mod testleri Codex fixture'larıyla da geçer

### Bağımlılıklar
Bağımlı: F5-08

## F5-10 [Faz 5] Codex: kullanım

Etiketler: `faz/5`, `tur/ozellik`, `alan/adaptor` · Milestone: Faz 5: Kullanım ve yeni agent'lar · GitHub: henüz açılmadı

### Amaç
Codex token kullanımını ve varsa üst agent bilgisini almak.

### İlgili kurallar
R38, R40, R41, R42

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/usage-costs.md`
- `docs/08-api-contract.md`: "OTLP alıcısı"
- `docs/03-technical-architecture.md`: "Alt agent bağları"

### Kapsam
- OTLP alanlarının eşlenmesi; maliyet kaynağı

### Kabul kriterleri
- [ ] Codex göndermediği alanda "veri yok" yazar
- [ ] Fixture'daki toplam ile ekrandaki toplam aynıdır

### Bağımlılıklar
Bağımlı: F5-04, F5-08

## F5-11 [Faz 5] Copilot CLI: olay ve karar

Etiketler: `faz/5`, `tur/ozellik`, `alan/adaptor` · Milestone: Faz 5: Kullanım ve yeni agent'lar · GitHub: henüz açılmadı

### Amaç
Copilot CLI işlemlerini aynı kurallarla denetlemek.

### İlgili kurallar
R10, R26, R57

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/03-technical-architecture.md`: "Agent yetenekleri", "Hook çalışmazsa"
- `docs/08-api-contract.md`: "Hook kanalı"
- `docs/modules/approvals.md`

### Kapsam
- Olay çevirme, yanıt biçimi, durdurma; S3'teki bekleme süresi

### Kapsam dışı
- `permissionRequest` kullanılmaz (R28)

### Kabul kriterleri
- [ ] Her agent için karar yoksa davranış, tüm izin modlarıyla (R25, R26). Not: bu issue'da Copilot CLI
- [ ] Yanıt her durumda Copilot'un zaman aşımından önce döner

### Bağımlılıklar
Bağımlı: F5-02

## F5-12 [Faz 5] Copilot CLI: bağlantı

Etiketler: `faz/5`, `tur/ozellik`, `alan/adaptor` · Milestone: Faz 5: Kullanım ve yeni agent'lar · GitHub: henüz açılmadı

### Amaç
Copilot CLI'ı ayarını bozmadan bağlamak.

### İlgili kurallar
R1, R2, R3, R4, R5, R18, R54, R55, R56

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/agent-connections.md`
- `docs/03-technical-architecture.md`: "Agent ayar dosyaları", "En düşük sürümler"
- `docs/05-ui-ux-guidelines.md`: "Figma"

### Figma kareleri
- E7-01 Bağlantılar, açık: `43:10273`
- E7-03 Bağlantılar, bozuk, güven bekliyor, eski sürüm: `43:10495`
- E7-04 Bağlantılar, fark: `43:10616`

### Kapsam
- Algılama (VS Code kısayolu dışında), `hooks\lonca.json`, `COPILOT_HOME`, ortam değişkenleri, test, sökme
- Depo ayarında hook kapatmayı izleme; bilinen sınırlar

### Kabul kriterleri
- [ ] Ayar dosyasına kur–kaldır sonrası kullanıcının içeriği aynıdır (R2, R3). Not: bu issue'da Copilot CLI
- [ ] Kısayol, eski sürüm ve bozuk sürüm çıktısı doğru algılanır (R1). Not: VS Code'un Copilot kısayolu
- [ ] Ortam değişkeninin diğer Copilot uygulamalarını etkilediği farkta yazar

### Bağımlılıklar
Bağımlı: F5-11

## F5-13 [Faz 5] Copilot CLI: alt agent, soru, mesaj ve skill

Etiketler: `faz/5`, `tur/ozellik`, `alan/adaptor` · Milestone: Faz 5: Kullanım ve yeni agent'lar · GitHub: henüz açılmadı

### Amaç
Copilot CLI'ın desteklediği kalan yetenekleri açmak, desteklemediğini yazmak.

### İlgili kurallar
R36, R37, R38, R70, R71, R72, R73, R74, R75, R76, R77, R78, R79

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/03-technical-architecture.md`: "Agent yetenekleri"
- `docs/modules/delegation-map.md`
- `docs/09-decisions.md`

### Kapsam
- S3'te çalışan her yetenek; çalışmayanda ekranda neden; `general-purpose` alt agent sınırı

### Kabul kriterleri
- [ ] Desteklenmeyen yetenek için düğme yerine açıklama görünür
- [ ] Otomatik mod testleri Copilot fixture'larıyla da geçer

### Bağımlılıklar
Bağımlı: F5-12

## F5-14 [Faz 5] Copilot CLI: kullanım dosyası

Etiketler: `faz/5`, `tur/ozellik`, `alan/adaptor` · Milestone: Faz 5: Kullanım ve yeni agent'lar · GitHub: henüz açılmadı

### Amaç
Copilot'un yazdığı telemetri dosyasından kullanımı okumak.

### İlgili kurallar
R4, R31, R40, R42

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/03-technical-architecture.md`: "Agent ayar dosyaları"
- `docs/modules/usage-costs.md`

### Kapsam
- Okunan konumu saklama, arşive dönüşen dosya, tamamen okunmuş arşivi silme
- İçerik yakalama açıksa kurmama; para alanını kullanmama

### Kabul kriterleri
- [ ] Yarım satır ve dosya değişimi sırasında kayıt kaybolmaz ve yinelenmez

### Bağımlılıklar
Bağımlı: F5-04, F5-12

## F5-15 [Faz 5] Birden çok agent ürünü arayüzde

Etiketler: `faz/5`, `tur/ozellik`, `alan/arayuz` · Milestone: Faz 5: Kullanım ve yeni agent'lar · GitHub: henüz açılmadı

### Amaç
Aynı ekranda hangi ürünün çalıştığını karıştırmamak.

### İlgili kurallar
R1, R21, R36

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/05-ui-ux-guidelines.md`: "Tema: Kol", "Figma"
- `docs/modules/agent-connections.md`

### Figma kareleri
- E10-01 İlk kurulum, agent seç açık: `43:12450`
- E7-01 Bağlantılar, açık: `43:10273`
- E1-12 Oturumlar, kalabalık: `36:5663`

### Kapsam
- Oturum adının yanında ürün adı; ilk kurulumda çoklu seçim
- Kartta süre dolunca ne olacağının agent'a göre yazılması

### Kabul kriterleri
- [ ] Tek ürün bağlıyken ürün adı yazmaz
- [ ] Codex kartında süre dolunca engelleneceği yazar

### Bağımlılıklar
Bağımlı: F5-09, F5-13

## F5-16 [Faz 5] 0.2 yayını

Etiketler: `faz/5`, `tur/yayin`, `alan/paket`, `elle` · Milestone: Faz 5: Kullanım ve yeni agent'lar · GitHub: henüz açılmadı

### Amaç
Kullanım takibini ve iki yeni agent'ı yayımlamak.

### İlgili kurallar
R51

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/01-project-overview.md`
- `docs/07-test-strategy.md`: "Katmanlar"
- `docs/10-roadmap.md`: "Yol Haritası"
- `docs/11-development-workflow.md`: "Yayın"

### Kapsam
- Codex ve Copilot CLI için gerçek agent kontrol listesi; README güncellemesi

### Kabul kriterleri
- [ ] Üç agent da kontrol listesini geçer; sınırlar Bağlantılar ekranında yazar
- [ ] Yeni özellikler gerçek işte kullanılmıştır
- [ ] Yayın kullanıcının onayıyla yapılır
- [ ] Kullanıcıyla birlikte elle yapılır; yapılamayan adım sonuçta açıkça yazılır

### Bağımlılıklar
Bağımlı: F5-06, F5-10, F5-14, F5-15

# Faz 6: Telefon

## F6-01 [Faz 6] S6 denemesi: Tailscale üzerinden canlı akış ve bildirim

Etiketler: `faz/6`, `tur/deneme`, `alan/telefon`, `elle` · Milestone: Faz 6: Telefon · GitHub: henüz açılmadı

### Amaç
SSE ve web bildiriminin gerçek telefonda çalıştığını görmek.

### İlgili kurallar
R44, R48, R49

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/03-technical-architecture.md`: "Önce denenecek varsayımlar"
- `docs/06-authentication-authorization.md`: "Tailscale", "Telefon bildirimi"
- `docs/09-decisions.md`

### Çalışma biçimi
- Deneme kodu `main` dalına girmez. Temizlenmiş olay örnekleri `fixtures/` altına PR ile girer.
- Sonuç kasadaki "Kararlar" belgesine yazılır ve ayrı `docs:` PR'ı ile gelir; repodaki `docs/` elle düzenlenmez. Bu PR birleşmeden bağımlı iş başlamaz. Fixture yoksa issue'yu bu PR kapatır.

### Kapsam
- iPhone ve Android; ekran kapalı, ağ değişimi, bilgisayar uykusu

### Kabul kriterleri
- [ ] Cihaz × durum tablosu yazılıdır; denenemeyen cihaz açıkça belirtilir
- [ ] SSE çalışmazsa 2 saniyelik sorgu 09'a yazılır ve F6-06 değişir
- [ ] Kullanıcıyla birlikte elle yapılır; yapılamayan adım sonuçta açıkça yazılır

### Bağımlılıklar
Bağımlı: F4-14

## F6-02 [Faz 6] Telefon hizmeti ve istek denetimi

Etiketler: `faz/6`, `tur/ozellik`, `alan/guvenlik` · Milestone: Faz 6: Telefon · GitHub: henüz açılmadı

### Amaç
Telefon adresini yalnızca eşleşmiş cihaza açan temeli kurmak.

### İlgili kurallar
R44, R45, R46

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/06-authentication-authorization.md`: "Tehditler ve önlemler", "Yerel kanallar", "Yetkiler"
- `docs/08-api-contract.md`: "Telefon HTTP", "Hatalar"
- `docs/04-database-design.md`: "Tablolar"

### Kapsam
- `127.0.0.1:47600`; varsayılan kapalı; `phone_status`, `phone_enable`, `phone_disable`
- `devices` tablosu; çerez, `Host`, `Origin` ve `X-Lonca-Client` denetimi; `NOT_PAIRED`, `ORIGIN_REJECTED`, `PORT_IN_USE`

### Kabul kriterleri
- [ ] Telefon ve OTLP hizmeti yalnızca `127.0.0.1` dinler (R44)
- [ ] Eşleşmemiş, kaldırılmış ya da yanlış `Origin`'li istek reddedilir (R45, R47). Not: bu issue'da çerezsiz ve yanlış `Origin`
- [ ] `/security-review` çalıştırılmıştır

### Bağımlılıklar
Bağımlı: F6-01

## F6-03 [Faz 6] Eşleşme ve cihazlar: çekirdek

Etiketler: `faz/6`, `tur/ozellik`, `alan/guvenlik` · Milestone: Faz 6: Telefon · GitHub: henüz açılmadı

### Amaç
Telefonu tek kullanımlık kod ve masaüstü onayıyla eşlemek.

### İlgili kurallar
R45, R47, R58, R59

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/06-authentication-authorization.md`: "Telefon eşleşmesi"
- `docs/08-api-contract.md`: "Telefon HTTP", "Hatalar", "Masaüstü komutları (Tauri)"
- `docs/04-database-design.md`: "Tablolar", "Kaybolma ve yedek"
- `docs/modules/phone-remote.md`

### Kapsam
- `POST /pair`, `GET /pair/{pairing_id}`, `pairing_start`, `pairing_confirm`, `pairing.requested`; `PAIRING_INVALID`
- `devices_list`, `device_revoke`; 30 gün; yedekten dönüşte bütün eşleşmelerin düşmesi

### Kabul kriterleri
- [ ] Eşleşmemiş, kaldırılmış ya da yanlış `Origin`'li istek reddedilir (R45, R47)
- [ ] 30 gün kullanılmayan eşleşme reddedilir (R58)
- [ ] Bozuk veritabanında yedek ve yeni kurallar geri gelir, eski telefon eşleşmesi çalışmaz (R59, R47). Not: bu issue'da telefon eşleşmesi
- [ ] Kod ikinci kez kullanılamaz ve 5 dakika sonra geçersizdir
- [ ] 30 gün kullanılmayan eşleşme reddedilir

### Bağımlılıklar
Bağımlı: F6-02

## F6-04 [Faz 6] Tailscale durumu ve serve ayarı

Etiketler: `faz/6`, `tur/ozellik`, `alan/telefon` · Milestone: Faz 6: Telefon · GitHub: henüz açılmadı

### Amaç
Dışarı açmayı kullanıcının gördüğü bir komutla yapmak.

### İlgili kurallar
R44

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/06-authentication-authorization.md`: "Tailscale"
- `docs/modules/phone-remote.md`

### Kapsam
- Kurulum, oturum ve HTTPS denetimi; komutu gösterme ve onayla çalıştırma; çakışma; kapatınca geri alma

### Kabul kriterleri
- [ ] Hizmet kapatılınca Lonca'nın serve ayarı kalmaz
- [ ] Funnel hiçbir durumda açılmaz
- [ ] Kullanıcının var olan serve ayarının üzerine yazılmaz

### Bağımlılıklar
Bağımlı: F6-02

## F6-05 [Faz 6] Telefon ekranı (masaüstü)

Etiketler: `faz/6`, `tur/ozellik`, `alan/arayuz` · Milestone: Faz 6: Telefon · GitHub: henüz açılmadı

### Amaç
Telefonu açmak, eşlemek ve kaldırmak.

### İlgili kurallar
R44, R45, R47, R58

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/phone-remote.md`
- `docs/05-ui-ux-guidelines.md`: "Figma"
- `docs/06-authentication-authorization.md`: "Tailscale", "Telefon eşleşmesi"

### Figma kareleri
- E8-01 Telefon, kapalı: `44:11727`
- E8-02 Telefon, açık: `44:11794`
- E8-03 Telefon, koyu: `44:11883`
- E8-04 Telefon, Tailscale denetimi: `44:11972`
- E8-05 Telefon, komut onayı: `44:12055`
- E8-06 Telefon, QR: `44:12123`
- E8-07 Telefon, masaüstü onayı: `44:12220`
- E8-08 Telefon, kaldırma onayı: `44:12318`
- E8-09 Telefon, çakışma: `44:12416`
- E8-10 Telefon, yükleniyor: `44:12479`
- E8-11 Telefon, hata: `44:12528`
- E8-12 Telefon, dar: `44:12576`

### Kapsam
- Adım adım denetim, komut onayı, QR, cihaz onayı, cihaz listesi

### Kabul kriterleri
- [ ] Makine adının herkese açık kayda yazılacağı açmadan önce söylenir
- [ ] QR yalnızca istenince görünür; süresi dolunca kalkar

### Bağımlılıklar
Bağımlı: F6-03, F6-04

## F6-06 [Faz 6] Telefon okuma adresleri ve canlı akış

Etiketler: `faz/6`, `tur/ozellik`, `alan/telefon` · Milestone: Faz 6: Telefon · GitHub: henüz açılmadı

### Amaç
Telefonun oturumları ve bekleyenleri canlı görmesi.

### İlgili kurallar
R31, R46, R49

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/08-api-contract.md`: "Telefon HTTP", "Ortak alanlar"
- `docs/modules/phone-remote.md`
- `docs/06-authentication-authorization.md`: "Yetkiler"

### Kapsam
- `GET /sessions`, `GET /sessions/{id}`, `GET /sessions/{id}/events`, `GET /approvals`, `GET /approvals/{id}`, `GET /work-mode`, `GET /stream`

### Kabul kriterleri
- [ ] Gizli bilgi veritabanında, spool'da ve telefon yanıtında bulunmaz (R31). Not: bu issue'da telefon yanıtı
- [ ] Kaldırılan cihazın açık SSE bağlantısı da kapanır
- [ ] Karar iki yönde 2 saniyede görünür

### Bağımlılıklar
Bağımlı: F6-03

## F6-07 [Faz 6] Telefon işlem adresleri

Etiketler: `faz/6`, `tur/ozellik`, `alan/telefon` · Milestone: Faz 6: Telefon · GitHub: henüz açılmadı

### Amaç
Telefondan karar vermek, cevaplamak ve durdurmak.

### İlgili kurallar
R10, R22, R46, R73, R74, R75

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/08-api-contract.md`: "Telefon HTTP", "Hatalar"
- `docs/06-authentication-authorization.md`: "Yetkiler"
- `docs/modules/phone-remote.md`

### Kapsam
- `POST /approvals/{id}/decision`, `POST /approvals/{id}/answer`, `POST /approvals/{id}/terminal`, `POST /sessions/{id}/stop`, `POST /work-mode/careful`

### Kapsam dışı
- Mesaj adresleri (F6-13)

### Kabul kriterleri
- [ ] Telefonun yasak işlemleri için adres yoktur (R46)
- [ ] Telefonda otomatik modu açan adres yoktur; telefondan kapatınca bütün oturumlar Dikkatli olur ve masaüstü hemen gösterir (R73)
- [ ] Telefon ve masaüstü aynı soruyu birlikte cevaplarsa biri `ALREADY_DECIDED` alır (R22, R74)
- [ ] Masaüstü ve telefon aynı anda karar verince biri `ALREADY_DECIDED` alır

### Bağımlılıklar
Bağımlı: F6-06

## F6-08 [Faz 6] Telefon arayüzü kabuğu ve eşleşme

Etiketler: `faz/6`, `tur/ozellik`, `alan/telefon` · Milestone: Faz 6: Telefon · GitHub: henüz açılmadı

### Amaç
Telefonda açılan uygulamayı ve eşleşme ekranlarını kurmak.

### İlgili kurallar
R45, R50

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/05-ui-ux-guidelines.md`: "Telefon ekranları", "Cam", "Figma"
- `docs/modules/phone-remote.md`
- `docs/06-authentication-authorization.md`: "Telefon eşleşmesi"

### Figma kareleri
- M4-01 Eşleşme, cihaz adı açık: `46:13488`
- M4-02 Eşleşme, cihaz adı koyu: `46:13501`
- M4-03 Eşleşme, onay bekleniyor: `46:13515`
- M4-04 Eşleşme, kod geçersiz: `46:13521`
- M4-05 Eşleşme, eşleşti: `46:13529`
- M4-06 Eşleşme, reddedildi: `46:13535`

### Kapsam
- Ayrı giriş, gezinme, düz buzlu cam, bağlantı durumu, ana ekrana ekleme

### Kabul kriterleri
- [ ] 360 px'te taşmaz; dokunma hedefleri en az 44 px'tir
- [ ] Kod adres çubuğunda ve günlükte kalmaz

### Bağımlılıklar
Bağımlı: F6-06

## F6-09 [Faz 6] Telefon: onay kartı

Etiketler: `faz/6`, `tur/ozellik`, `alan/telefon` · Milestone: Faz 6: Telefon · GitHub: henüz açılmadı

### Amaç
Tek elle, yanlış dokunmadan karar vermek.

### İlgili kurallar
R21, R24, R61, R63, R67, R68

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/phone-remote.md`
- `docs/05-ui-ux-guidelines.md`: "Telefon ekranları", "Onay kartı", "Figma"
- `docs/modules/approvals.md`

### Figma kareleri
- M1-01 Onaylar, açık: `45:12455`
- M1-02 Onaylar, koyu: `45:12503`
- M1-03 Onaylar, uzun işlem: `45:12551`
- M1-04 Onaylar, süre dolmak üzere: `45:12603`
- M1-05 Onaylar, notla ret: `45:12645`
- M1-09 Onaylar, bilgisayardan karar: `45:12873`
- M1-10 Onaylar, geç kalan karar: `45:12916`
- M1-11 Onaylar, bilgisayara ulaşılamıyor: `45:12960`
- M1-12 Onaylar, bekleyen yok: `45:12992`
- M1-13 Onaylar, yükleniyor: `45:13006`
- M1-14 Onaylar, hata: `45:13023`
- M1-15 Onaylar, 360 px: `45:13039`

### Kapsam
- Tek kart, notla ret, uzun işlem; kopan bağlantı; masaüstü kartıyla eşzamanlı karar

### Kabul kriterleri
- [ ] Telefon onayladıktan hemen sonra masaüstünde Reddet'e basılır: kart yerinde kalır, "Telefondan onaylandı" yazar, sıradaki açılmaz. Tersi de denenir (R61, R22)
- [ ] Telefonun bağlantısı kopukken açık kart kapanırsa kart yerinde kalır ve bağlantı gelince sonucu yazar (R61)
- [ ] Çift tıklama ve basılı tutulan Enter yalnızca bir işlemi onaylar; masaüstü ve telefon (R63)
- [ ] Çift dokunma sıradaki işlemi onaylamaz; masaüstünde karar verilen açık kart yerinde kalır

### Bağımlılıklar
Bağımlı: F6-07, F6-08

## F6-10 [Faz 6] Telefon: soru, plan ve form

Etiketler: `faz/6`, `tur/ozellik`, `alan/telefon` · Milestone: Faz 6: Telefon · GitHub: henüz açılmadı

### Amaç
Agent'ın sorusunu telefondan cevaplamak.

### İlgili kurallar
R61, R63, R74, R75, R78

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/phone-remote.md`
- `docs/05-ui-ux-guidelines.md`: "Soru kartı ve yazı alanı", "Figma"

### Figma kareleri
- M1-06 Onaylar, soru: `45:12692`
- M1-07 Onaylar, plan: `45:12758`
- M1-08 Onaylar, form: `45:12808`

### Kapsam
- Masaüstündeki biçimlerin tamamı; terminale bırakma

### Kabul kriterleri
- [ ] Her biçim telefondan cevaplanır; planın sonu görülmeden onaylanmaz
- [ ] Kart kapanınca yazılan taslak kopyalanabilir

### Bağımlılıklar
Bağımlı: F6-09

## F6-11 [Faz 6] Telefon: Oturumlar

Etiketler: `faz/6`, `tur/ozellik`, `alan/telefon` · Milestone: Faz 6: Telefon · GitHub: henüz açılmadı

### Amaç
Oturumları canlı görmek ve gerekirse Otomatik modu kapatmak.

### İlgili kurallar
R46, R65, R66, R69, R73, R77

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/phone-remote.md`
- `docs/05-ui-ux-guidelines.md`: "Telefon ekranları", "Durum metinleri", "Figma"

### Figma kareleri
- M2-01 Oturumlar, açık: `45:13088`
- M2-02 Oturumlar, koyu: `45:13188`
- M2-03 Oturumlar, Otomatik açık: `45:13288`
- M2-04 Oturumlar, kapatma onayı: `45:13390`
- M2-05 Oturumlar, oturum yok: `45:13500`
- M2-06 Oturumlar, yükleniyor: `45:13518`
- M2-07 Oturumlar, hata: `50:14778`

### Kapsam
- Liste, mod, kapatma onayı, "Daha eski"

### Kabul kriterleri
- [ ] Otomatik modu açan bir düğme yoktur
- [ ] Sıra ve durum metinleri masaüstüyle aynıdır

### Bağımlılıklar
Bağımlı: F6-07, F6-08

## F6-12 [Faz 6] Telefon: oturum ayrıntısı

Etiketler: `faz/6`, `tur/ozellik`, `alan/telefon` · Milestone: Faz 6: Telefon · GitHub: henüz açılmadı

### Amaç
Bir oturumun akışını ve iş dağılımını telefonda görmek, durdurmak.

### İlgili kurallar
R10, R36, R37, R46

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/phone-remote.md`
- `docs/modules/delegation-map.md`
- `docs/05-ui-ux-guidelines.md`: "Telefon ekranları", "Figma"

### Figma kareleri
- M3-01 Oturum ayrıntısı, akış açık: `46:13095`
- M3-02 Oturum ayrıntısı, akış koyu: `46:13152`
- M3-03 Oturum ayrıntısı, iş dağılımı: `46:13209`
- M3-05 Oturum ayrıntısı, durdurma onayı: `46:13334`
- M3-06 Oturum ayrıntısı, durdurma istendi: `46:13399`
- M3-08 Oturum ayrıntısı, boş: `50:14800`
- M3-09 Oturum ayrıntısı, yükleniyor: `50:14857`
- M3-10 Oturum ayrıntısı, hata: `50:14917`

### Kapsam
- Akış, girintili iş dağılımı, yumuşak durdurma ve onayı

### Kabul kriterleri
- [ ] "Durdurmayı kaldır" telefonda bulunmaz
- [ ] Eski olaylar kaydırdıkça yüklenir

### Bağımlılıklar
Bağımlı: F6-11

## F6-13 [Faz 6] Telefondan mesaj yazma

Etiketler: `faz/6`, `tur/ozellik`, `alan/telefon` · Milestone: Faz 6: Telefon · GitHub: henüz açılmadı

### Amaç
Kullanıcı izin verirse telefondan oturuma yazmak.

### İlgili kurallar
R46, R76, R78

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/phone-remote.md`
- `docs/08-api-contract.md`: "Telefon HTTP", "Hatalar"
- `docs/05-ui-ux-guidelines.md`: "Soru kartı ve yazı alanı", "Figma"
- `docs/06-authentication-authorization.md`: "Yetkiler"

### Figma kareleri
- M3-04 Oturum ayrıntısı, mesaj açık: `46:13275`
- M3-07 Oturum ayrıntısı, mesaj yaz: `46:13450`
- E9-03 Ayarlar, telefon ayarıyla 0.3: `43:11813`

### Kapsam
- Ayarda izin, varsayılan kapalı; `MESSAGES_DISABLED`
- `POST /sessions/{id}/messages`, `PUT /sessions/{id}/messages/{message_id}`, `DELETE /sessions/{id}/messages/{message_id}`, `POST /sessions/{id}/messages/{message_id}/resend`

### Kabul kriterleri
- [ ] İki cihaz aynı anda mesaj yazarsa biri `MESSAGE_PENDING` alır; teslimle yarışan düzeltme `MESSAGE_DELIVERED` alır; yinelenen istek ikinci kez iletilmez (R76)
- [ ] Ayar kapalıyken sıradaki mesajın metni de telefona gönderilmez

### Bağımlılıklar
Bağımlı: F6-12

## F6-14 [Faz 6] Telefon bildirimi

Etiketler: `faz/6`, `tur/ozellik`, `alan/telefon` · Milestone: Faz 6: Telefon · GitHub: henüz açılmadı

### Amaç
Telefon kilitliyken bekleyen istekten haberdar olmak.

### İlgili kurallar
R48, R51

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/06-authentication-authorization.md`: "Telefon bildirimi"
- `docs/modules/phone-remote.md`
- `docs/08-api-contract.md`: "Telefon HTTP"

### Kapsam
- `POST /push`, `DELETE /push`; web-push; isteğe bağlı
- Tıklanınca Onaylar ekranı; iPhone'da ana ekrana ekleme yönlendirmesi

### Kabul kriterleri
- [ ] Telefon bildirimi kapalıyken Lonca dışarıya istek yapmaz; yazı tipleri paketten yüklenir (R51)
- [ ] Bildirimde komut metni bulunmaz

### Bağımlılıklar
Bağımlı: F6-09

## F6-15 [Faz 6] Faz 6 kapanışı: gerçek telefonda denetim

Etiketler: `faz/6`, `tur/denetim`, `alan/telefon`, `elle` · Milestone: Faz 6: Telefon · GitHub: henüz açılmadı

### Amaç
Telefon kurallarını gerçek iPhone ya da Android telefonda görmek.

### İlgili kurallar
R46, R49, R61, R63, R65, R66, R67, R68, R69, R73, R74, R75, R76, R77, R78

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/10-roadmap.md`: "Yol Haritası"
- `docs/07-test-strategy.md`: "Katmanlar"
- `docs/modules/phone-remote.md`

### Çalışma biçimi
- Kod üretmez ve PR açılmaz. Sonuç bu issue'ya yazılır; bulunan her hata ayrı issue olur, engelleyenler kapanmadan bu issue kapanmaz.

### Kapsam
- Kapanış ölçütündeki kuralların listesi; uyku, ağ değişimi, cihaz kaldırma

### Kapsam dışı
- Bulunan hataların düzeltilmesi; her biri ayrı issue olur

### Kabul kriterleri
- [ ] Kural × sonuç tablosu, cihaz ve sürümle birlikte issue'ya yazılır
- [ ] Yanlış dokunmayla onay verilemez
- [ ] Kullanıcıyla birlikte elle yapılır; yapılamayan adım sonuçta açıkça yazılır

### Bağımlılıklar
Bağımlı: F6-05, F6-10, F6-13, F6-14

# Faz 7: Terminal

## F7-01 [Faz 7] S7 denemesi: CLI'lar gömülü terminalde

Etiketler: `faz/7`, `tur/deneme`, `alan/terminal`, `elle` · Milestone: Faz 7: Terminal · GitHub: henüz açılmadı

### Amaç
CLI arayüzlerinin ConPTY ve xterm içinde düzgün çizildiğini görmek.

### İlgili kurallar
R7

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/03-technical-architecture.md`: "Önce denenecek varsayımlar", "Yığın"
- `docs/09-decisions.md`

### Çalışma biçimi
- Deneme kodu `main` dalına girmez. Temizlenmiş olay örnekleri `fixtures/` altına PR ile girer.
- Sonuç kasadaki "Kararlar" belgesine yazılır ve ayrı `docs:` PR'ı ile gelir; repodaki `docs/` elle düzenlenmez. Bu PR birleşmeden bağımlı iş başlamaz. Fixture yoksa issue'yu bu PR kapatır.

### Kapsam
- Claude Code, Codex ve Copilot CLI; boyutlandırma, Türkçe karakter, renk, yapıştırma

### Kabul kriterleri
- [ ] Agent × sorun tablosu yazılıdır; çizilemeyen agent dış terminalde açılır
- [ ] Faz 5 bitmemişse yalnızca bağlı agent denenir ve bu yazılır
- [ ] Kullanıcıyla birlikte elle yapılır; yapılamayan adım sonuçta açıkça yazılır

### Bağımlılıklar
Bağımlı: F4-14

## F7-02 [Faz 7] Gömülü terminalin koşullara uygunluğu

Etiketler: `faz/7`, `tur/denetim`, `alan/terminal`, `elle` · Milestone: Faz 7: Terminal · GitHub: henüz açılmadı

### Amaç
Açık kalan hukuki belirsizliği kod yazmadan önce karara bağlamak.

### İlgili kurallar
R7, R8

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/09-decisions.md`
- `docs/03-technical-architecture.md`: "Temel yaklaşım"

### Çalışma biçimi
- Kod üretmez ve PR açılmaz. Sonuç bu issue'ya yazılır; bulunan her hata ayrı issue olur, engelleyenler kapanmadan bu issue kapanmaz.

### Kapsam
- Güncel Anthropic, OpenAI ve GitHub koşullarının resmî bağlantılarla okunması

### Kapsam dışı
- Hukuki görüş vermek; karar kullanıcının

### Kabul kriterleri
- [ ] Karar 09'a yazılır: gömülü terminal ya da dış terminal
- [ ] Dış terminal seçilirse F7-03 – F7-06 buna göre güncellenir
- [ ] Kullanıcıyla birlikte elle yapılır; yapılamayan adım sonuçta açıkça yazılır

### Bağımlılıklar
Bağımlı: F7-01

## F7-03 [Faz 7] Oturum başlatma: çekirdek

Etiketler: `faz/7`, `tur/ozellik`, `alan/terminal` · Milestone: Faz 7: Terminal · GitHub: henüz açılmadı

### Amaç
Resmî CLI'ı Lonca içinden başlatmak ve oturumuyla eşlemek.

### İlgili kurallar
R7, R8, R11

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/sessions.md`
- `docs/03-technical-architecture.md`: "Yığın", "Temel yaklaşım"
- `docs/08-api-contract.md`: "Masaüstü komutları (Tauri)", "Hatalar"
- `docs/04-database-design.md`: "Tablolar"

### Kapsam
- `session_launch`, `terminal_write`, `terminal_resize`, `terminal.output`; `LONCA_LAUNCH_ID`; Job Object
- `CLI_NOT_FOUND`, `CLI_UNSUPPORTED`

### Kabul kriterleri
- [ ] Doğru agent ve klasörle resmî CLI açılır (R7)
- [ ] Gömülü oturum listede iki kez çıkmaz
- [ ] Terminal çıktısı kayda, günlüğe ya da telefona yazılmaz

### Bağımlılıklar
Bağımlı: F7-02

## F7-04 [Faz 7] Oturum başlatma penceresi

Etiketler: `faz/7`, `tur/ozellik`, `alan/arayuz` · Milestone: Faz 7: Terminal · GitHub: henüz açılmadı

### Amaç
Agent ve klasör seçip oturum başlatmak.

### İlgili kurallar
R7

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/05-ui-ux-guidelines.md`: "Figma"
- `docs/modules/sessions.md`

### Figma kareleri
- E1-36 Oturumlar, Oturum başlat düğmesi 0.3: `50:13966`
- E1-37 Oturumlar, oturum başlatma 0.3: `50:14223`

### Kapsam
- "Oturum başlat" düğmesi, agent ve klasör seçimi, hata durumları

### Kabul kriterleri
- [ ] Yalnızca bağlı agent'lar seçilebilir
- [ ] Başlayan oturumun terminali açılır

### Bağımlılıklar
Bağımlı: F7-03

## F7-05 [Faz 7] Terminal sekmesi

Etiketler: `faz/7`, `tur/ozellik`, `alan/arayuz` · Milestone: Faz 7: Terminal · GitHub: henüz açılmadı

### Amaç
Lonca'dan açılan oturumu Lonca içinde kullanmak.

### İlgili kurallar
R7

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/05-ui-ux-guidelines.md`: "Figma"
- `docs/modules/sessions.md`

### Figma kareleri
- E2-09 Oturum ayrıntısı, Terminal 0.3: `39:7815`

### Kapsam
- xterm, boyutlandırma, yazı tipi ve tema; kopyala ve yapıştır

### Kabul kriterleri
- [ ] Dışarıda açılan oturumda sekme bulunmaz
- [ ] Sekmeden çıkıp dönünce içerik kaybolmaz; klavyeyle terminalden çıkılabilir

### Bağımlılıklar
Bağımlı: F7-04

## F7-06 [Faz 7] Zorla kapatma ve çıkış uyarısı

Etiketler: `faz/7`, `tur/ozellik`, `alan/arayuz` · Milestone: Faz 7: Terminal · GitHub: henüz açılmadı

### Amaç
Donan gömülü oturumu bilerek kapatmak.

### İlgili kurallar
R11, R12

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/modules/sessions.md`
- `docs/05-ui-ux-guidelines.md`: "Figma"
- `docs/08-api-contract.md`: "Masaüstü komutları (Tauri)"

### Figma kareleri
- E2-10 Oturum ayrıntısı, zorla kapat 0.3: `39:7941`
- E1-38 Oturumlar, gömülü oturumla çıkış 0.3: `50:14345`

### Kapsam
- `session_kill` ve onayı; gömülü oturum açıkken çıkış uyarısı

### Kabul kriterleri
- [ ] Zorla kapatma dışarıda açılan oturumda bulunmaz
- [ ] Çıkışta açık gömülü oturum için uyarı verilir
- [ ] Kapatınca alt süreç kalmaz

### Bağımlılıklar
Bağımlı: F7-05

## F7-07 [Faz 7] 0.3 yayını

Etiketler: `faz/7`, `tur/yayin`, `alan/paket`, `elle` · Milestone: Faz 7: Terminal · GitHub: henüz açılmadı

### Amaç
Telefon ve terminalle ilk kapsamı tamamlamak.

### İlgili kurallar
R7, R51

### Okunacak belgeler
- `AGENTS.md`
- `docs/02-functional-requirements.md`
- `docs/01-project-overview.md`
- `docs/07-test-strategy.md`: "Katmanlar"
- `docs/10-roadmap.md`: "Yol Haritası"
- `docs/11-development-workflow.md`: "Yayın"
- `docs/06-authentication-authorization.md`: "Tailscale"

### Kapsam
- README: telefon kurulumu, Tailscale kişisel plan notu, iOS 17.2

### Kabul kriterleri
- [ ] Telefon ve terminal gerçek işte kullanılmıştır
- [ ] Sürüm öncesi kontrol listesi geçer
- [ ] Yayın kullanıcının onayıyla yapılır
- [ ] Kullanıcıyla birlikte elle yapılır; yapılamayan adım sonuçta açıkça yazılır

### Bağımlılıklar
Bağımlı: F5-16, F6-15, F7-06

# Kural karşılıkları

| Kural | Issue |
|---|---|
| R1 | F2-13, F2-14, F3a-16, F5-08, F5-12, F5-15 |
| R2 | F2-13, F2-14, F3a-16, F5-08, F5-12 |
| R3 | F2-13, F2-14, F5-08, F5-12 |
| R4 | F1-03, F2-13, F2-14, F2-16, F3a-16, F5-05, F5-08, F5-12, F5-14 |
| R5 | F2-14, F3a-16, F5-08, F5-12 |
| R6 | F2-08, F2-11, F2-12, F2-15 |
| R7 | F7-01, F7-02, F7-03, F7-04, F7-05, F7-07 |
| R8 | F1-07, F2-13, F7-02, F7-03 |
| R9 | F2-11, F2-15, F3a-13 |
| R10 | F1-03, F3a-14, F3a-15, F3c-01, F3c-02, F4-12, F5-07, F5-11, F6-07, F6-12 |
| R11 | F7-03, F7-06 |
| R12 | F3a-15, F3c-02, F7-06 |
| R13 | F2-06, F2-07, F2-08, F2-09 |
| R14 | F2-06, F2-17 |
| R15 | F1-04, F2-05, F2-07 |
| R16 | F2-06, F2-07, F2-09, F3a-03 |
| R17 | F2-06, F2-07, F2-09, F2-10, F2-17, F2-18 |
| R18 | F2-06, F2-07, F2-10, F2-17, F5-08, F5-12 |
| R19 | F2-17, F3a-11 |
| R20 | F3a-01, F3a-17, F4-08 |
| R21 | F3a-01, F3a-04, F4-06, F5-15, F6-09 |
| R22 | F3a-01, F3b-01, F6-07 |
| R23 | F2-06, F3a-06 |
| R24 | F3a-01, F3a-04, F6-09 |
| R25 | F1-02, F3a-02, F3a-17, F3b-01 |
| R26 | F1-02, F3a-02, F3a-17, F5-01, F5-02, F5-07, F5-11 |
| R27 | F2-10, F2-18, F3a-02, F3a-10 |
| R28 | F3a-03, F3a-17, F3b-01, F5-01, F5-07 |
| R29 | F3a-01 |
| R30 | F2-02, F2-09, F4-01 |
| R31 | F2-04, F2-09, F2-10, F5-14, F6-06 |
| R32 | F4-01 |
| R33 | F4-02 |
| R34 | F4-02 |
| R35 | F2-10 |
| R36 | F2-11, F4-05, F4-06, F4-11, F5-09, F5-13, F5-15, F6-12 |
| R37 | F4-05, F5-09, F5-13, F6-12 |
| R38 | F1-03, F4-05, F4-06, F5-09, F5-10, F5-13 |
| R39 | F4-05, F5-06 |
| R40 | F1-03, F5-03, F5-05, F5-06, F5-10, F5-14 |
| R41 | F5-04, F5-05, F5-10 |
| R42 | F5-02, F5-03, F5-05, F5-10, F5-14 |
| R43 | F5-04, F5-05 |
| R44 | F6-01, F6-02, F6-04, F6-05 |
| R45 | F6-02, F6-03, F6-05, F6-08 |
| R46 | F6-02, F6-06, F6-07, F6-11, F6-12, F6-13, F6-15 |
| R47 | F6-03, F6-05 |
| R48 | F6-01, F6-14 |
| R49 | F6-01, F6-06, F6-15 |
| R50 | F2-01, F2-03, F6-08 |
| R51 | F1-01, F2-01, F2-03, F4-14, F5-16, F6-14, F7-07 |
| R52 | F1-07, F2-09 |
| R53 | F4-03 |
| R54 | F1-02, F2-08, F2-14, F2-18, F5-01, F5-02, F5-08, F5-12 |
| R55 | F2-16, F3a-15, F4-11, F5-03, F5-08, F5-12 |
| R56 | F4-07, F4-09, F5-08, F5-12 |
| R57 | F3a-04, F3a-07, F3a-13, F4-01, F5-07, F5-11 |
| R58 | F6-03, F6-05 |
| R59 | F4-04, F6-03 |
| R60 | F1-05, F2-15, F4-06, F4-09, F4-10, F4-11, F4-12, F4-13 |
| R61 | F3a-05, F3a-07, F3a-15, F3b-02, F4-12, F6-09, F6-10, F6-15 |
| R62 | F4-06, F4-12 |
| R63 | F3a-05, F3a-06, F3b-02, F3b-03, F4-06, F4-12, F6-09, F6-10, F6-15 |
| R64 | F1-05, F4-10, F4-11 |
| R65 | F1-03, F2-12, F2-15, F4-03, F6-11, F6-15 |
| R66 | F3a-07, F3b-01, F4-12, F6-11, F6-15 |
| R67 | F3a-04, F4-12, F6-09, F6-15 |
| R68 | F3a-04, F3a-06, F3b-03, F4-12, F6-09, F6-15 |
| R69 | F2-12, F2-15, F4-06, F6-11, F6-15 |
| R70 | F3a-10, F3a-11, F3a-16, F5-09, F5-13 |
| R71 | F3a-10, F3a-11, F3a-17, F5-09, F5-13 |
| R72 | F3a-08, F3a-09, F3a-11, F3a-12, F5-09, F5-13 |
| R73 | F3a-10, F3a-11, F4-01, F5-09, F5-13, F6-07, F6-11, F6-15 |
| R74 | F1-06, F3b-01, F3b-02, F3b-03, F3b-04, F4-12, F5-01, F5-02, F5-09, F5-13, F6-07, F6-10, F6-15 |
| R75 | F1-06, F3b-01, F3b-02, F5-09, F5-13, F6-07, F6-10, F6-15 |
| R76 | F1-06, F3c-01, F3c-02, F4-12, F5-01, F5-02, F5-09, F5-13, F6-13, F6-15 |
| R77 | F3c-02, F5-09, F5-13, F6-11, F6-15 |
| R78 | F2-10, F3b-01, F3b-04, F3c-01, F3c-02, F5-09, F5-13, F6-10, F6-13, F6-15 |
| R79 | F2-10, F2-17, F2-18, F3a-10, F3a-15, F5-01, F5-02, F5-09, F5-13 |
