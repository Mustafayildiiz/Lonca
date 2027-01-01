---
title: "Test Stratejisi"
tags:
  - proje/lonca
  - tur/dokuman
created: 2026-12-24
updated: 2026-12-31
---

⬆️ [[Lonca]]

# Test Stratejisi

## İlke
Testler gerçek agent'a, hesaba ya da internete ihtiyaç duymaz. Agent'lardan kaydedilip gizli bilgisi temizlenen olaylar `fixtures/` altında durur; sahte agent bunları gerçek `lonca-hook.exe` üzerinden oynatır.

## Katmanlar
| Katman | Araç | Neyi sınar | Ne zaman |
|---|---|---|---|
| Birim | cargo test | Kural, öncelik, komut ayrıştırma, maskeleme, durum geçişleri | Her PR |
| Sözleşme | cargo test + fixtures | Desteklenen her agent'ın olayını okuma, yanıtını doğru biçimde yazma | Her PR |
| Entegrasyon | cargo test, geçici SQLite | Hook → kanal → kural → kayıt → karar; spool; migration | Her PR, Windows |
| Arayüz birimi | Vitest | Bileşen durumları, çeviri anahtarları | Her PR |
| Arayüz akışı | Playwright, sahte istemci | Masaüstü ve telefon akışları, klavye, erişilebilirlik (axe) | Her PR |
| Uçtan uca | Playwright, WebView2 bağlantısı | Kurulu uygulamada bir onay turu | Ana dala birleşince |
| Gerçek agent | Elle, kontrol listesi | Kurulum, onay, red, süre dolması, Lonca kapalı, hook programı silinmiş, güncelleme, kaldırma | Agent PR'ı ve sürüm öncesi |

## Mutlaka test edilecek davranışlar
| Konu | Kurallar |
|---|---|
| DANGEROUS işlem Lonca açıkken de kapalıyken de engellenir | R17, R27 |
| Kilitli kural hiçbir kapsamda gevşetilemez | R14, R18 |
| PREFIX ya da EXACT SAFE kuralı varken `git push origin main --force` yine DANGEROUS çıkar | R14, R23 |
| Kapatılan yerleşik DANGEROUS kuralı SAFE değil RISKY verir; kilitli kural kapatılamaz | R17 |
| Birebir izin, kullanıcının RISKY kuralını geçer; kullanıcının ya da yerleşik DANGEROUS kuralını geçemez | R14, R23 |
| Kapatılan yerleşik DANGEROUS ile `git push` SAFE önek kuralı birlikteyken sonuç RISKY'dir | R17 |
| Açıklaması farklı aynı komut eşleşir; klasörü ya da sandbox ayarı farklı olan eşleşmez | R23, R28 |
| Süresi dolup `ask` dönen işlem ikinci kart açmaz; Lonca kapalıyken izin sorusuna karar dönmez | R28 |
| "Hep izin ver" yalnızca birebir aynı işlemi geçirir; onay ikinci çağrıya taşınmaz; maskeli bilgide seçenek yoktur | R23 |
| Yerleşik SAFE kuralında `allow` dönmez, kullanıcının SAFE kuralında döner | R16 |
| Agent'ta "sor" kuralı varken Lonca'nın SAFE kuralına uyan işlemde kart açılır | R16, R28 |
| Birleşik ve çözümlenemeyen komut (Bash ve PowerShell) | R15 |
| Her agent için karar yoksa davranış, tüm izin modlarıyla | R25, R26 |
| Süre 540'ta çekirdekten, çekirdek susarsa 560'ta hook'tan yanıtlanır; her ikisi 600'den öncedir | R25 |
| Aynı anda iki karardan ve karar ile süre dolmasından yalnızca biri geçer | R22, R25 |
| Gizli bilgi veritabanında, spool'da ve telefon yanıtında bulunmaz | R31 |
| Ayar dosyasına kur–kaldır sonrası kullanıcının içeriği aynıdır | R2, R3 |
| Kısayol, eski sürüm ve bozuk sürüm çıktısı doğru algılanır | R1 |
| Lonca agent'ların giriş dosyalarını açmaz (dosya erişimi izlenerek) | R8 |
| Durdurma alt agent'tan sonra ana agent'ı da durdurur; bitiş, hata ve kesme sonrası sonraki göreve taşınmaz | R10 |
| Sırayla: ana agent boşta, alt agent çalışıyor → Durdur → alt agent biter → raporu gelir → ana agent'ın ilk çağrısı reddedilir. Aynısı zamanlanmış görev ve başka oturumun mesajıyla | R10 |
| Durdurup yeni görev yazınca ana agent çalışır, eski alt agent'lar engelli kalır; süren iş yoksa istek tur sonunda silinir; sürdürülen oturum durdurulmuş başlamaz | R10 |
| Pencere kapalıyken hook olayı işlenir | R12 |
| 16 KB'tan uzun işlem kartta eksiksiz, kayıtta kesik işaretli görünür | R21 |
| İzin sorusu doğru işlemle eşleşir; paralel iki aynı komutta yeni kart açılır | R28 |
| Dışa aktarılan JSONL ve CSV geri okunabilir, maskelidir | R33 |
| DELEGATION, RESULT ve MESSAGE bağları doğru yönde kurulur | R37 |
| Üst agent üç durumda doğru gösterilir | R38 |
| Eşleşmemiş, kaldırılmış ya da yanlış `Origin`'li istek reddedilir | R45, R47 |
| Telefonun yasak işlemleri için adres yoktur | R46 |
| Telefon ve OTLP hizmeti yalnızca `127.0.0.1` dinler | R44 |
| 30 gün kullanılmayan eşleşme reddedilir | R58 |
| Veri yokken sıfır yazılmaz | R42 |
| Lonca kapalı kaldıysa ya da kayıt atıldıysa toplam "eksik" görünür | R42 |
| Temizlenen metin veritabanı, WAL, arama dizini, `spool\bad\` ve yedek dosyalarında ham arama ile bulunmaz | R53 |
| Hook programı silinmiş ve çökmüşken komut çalışmaz | R54 |
| Projede `disableAllHooks` varken ya da telemetri gelip hook gelmediğinde "korumasız" görünür | R55 |
| Kaldırma sonrası agent ayarında Lonca kaydı kalmaz ve agent çalışır; varsayılan seçenekle güncelleme sonrası bağlantı durur ya da "yeniden bağla" görünür | R56 |
| Agent'ın kendi yasağı işlemi durdurursa "Çalıştı" yazmaz | R57 |
| Bozuk veritabanında yedek ve yeni kurallar geri gelir, eski telefon eşleşmesi çalışmaz | R59, R47 |
| Bağlantı testi başarıyı ve kopuk kanalı doğru bildirir | R5 |
| Doğru agent ve klasörle resmî CLI açılır | R7 |
| Kayıt içeriğini değiştiren bir komut yoktur; yalnızca temizleme vardır | R30 |
| İlk açılışta sistem dili seçilir, desteklenmeyen dilde İngilizce açılır | R50 |
| Telefon bildirimi kapalıyken Lonca dışarıya istek yapmaz; yazı tipleri paketten yüklenir | R51 |
| Harita ve Liste aynı oturum, agent, durum ve bekleyen işlemleri verir; ikisi de klavyeyle kullanılır | R60 |
| Süresi en az kalan kart açılır; yeni istek açık kartı değiştirmez; kullanıcının kararından sonra sıradaki açılır | R61 |
| Açık kartın süresi dolar, telefondan karar gelir, işlem iptal olur ya da oturum durdurulursa kart yerinde kalır, karar düğmesi bulunmaz ve başka kart açılmaz | R61 |
| Telefon onayladıktan hemen sonra masaüstünde Reddet'e basılır: kart yerinde kalır, "Telefondan onaylandı" yazar, sıradaki açılmaz. Tersi de denenir | R61, R22 |
| Telefonun bağlantısı kopukken açık kart kapanırsa kart yerinde kalır ve bağlantı gelince sonucu yazar | R61 |
| Onaylar ekranında karar düğmesi yoktur | R61 |
| Sayaç bütün masaüstü ekranlarında aynı yerdedir ve her onayı ayrı sayar | R61 |
| Onay bekleyen alt agent ve üstleri katlıyken de görünür; "+N agent" bitenleri saymaz, haber alınamayanı biten göstermez; karar verilen alt agent sonucu yazılmadan katlanmaz | R62 |
| Aynı agent'ın iki isteği ayrı kararlanır ve satırda "+1 işlem" görünür | R62 |
| Kart yerine oturduktan sonra 100 ve 450 ms'de, sistem süresi 900 ms iken 850 ms'de gelen tık onaylamaz; hareket açık ve kapalıyken | R63 |
| Çift tıklama ve basılı tutulan Enter yalnızca bir işlemi onaylar; masaüstü ve telefon | R63 |
| Kural önizlemesi açıkken süre dolar ya da telefondan ret gelirse kural kaydedilmez | R23, R63 |
| Kart açıkken üstünde satır eklenir, çıkar ya da düğüm taşınırsa Onayla 0 px oynar (960×640 ve 1440 px) | R63 |
| Saatler önce başlamış ve durmuş oturumun adı ve düğümü ekranda kalır (960×640 ve 1440 px) | R64 |
| Oturum adı R65'teki sırayla bulunur; zamanlanmış görev ve alt agent raporu ad olmaz | R65 |
| Oturum adı kesilmeden önce maskelenir; "şifre: …", "Şifre: …" ve "ŞİFRE: …" görünmez; temizlenen ad olaylarda, arama dizininde ve yedekte bulunmaz, yeniden dolmaz | R65, R31, R53 |
| Süresi dolan işlem "Terminalde soruldu" görünür; izin sorusu olayı ve aynı agent'ın paralel işlemi kaldırmaz; sonucu, tur sonu ve oturumun kapanması kaldırır; engelleyen izin modunda görünmez | R66 |
| Açıklama birleşik komutta en riskli parçayı söyler; çözümlenemeyen komutta komutun kendisi yazar; maskeli değer açık görünmez | R67 |
| 16 KB'lık işlemde düğmeler ekranda kalır; sonu görülmeden Onayla ve "Kuralı ekle ve onayla" çalışmaz, Reddet çalışır | R68 |
| Satır sırası sabittir; biten ve eski oturumlar doğru zamanda çıkar ya da "Daha eski" altına iner | R69 |
| Otomatik modda R72 tablosundaki her türden örnek sorulur, DANGEROUS engellenir; Bash ve PowerShell | R71, R72 |
| Kritik olmayan RISKY işlemde NO_DECISION döner; hiçbir izin modunda kendiliğinden `allow` dönmez | R71 |
| Betik yazıp çalıştırma, program indirip çalıştırma ve izlenen betiği `sed` ile değiştirip çalıştırma ayrı çağrılarda da sorulur | R72 |
| `rm .env`, `rm dev.db` ve `rm -rf uploads` yok sayılsa da sorulur; `rm -rf dist` sorulmaz | R72 |
| `git checkout .`, `git switch --discard-changes`, kayıtlı olmayan adrese push, `claude --bare -p` ve `Run` kaydı sorulur | R72 |
| Plan dosyasına, geçici klasöre ve belleğe yazma kart açmaz; kurulu paketle `npx tsc` ve `localhost` isteği Otomatik modda sorulmaz | R72 |
| Betik çalıştıran komutta ve dalı yazılmamış push'ta "hep izin ver" yoktur | R23 |
| Yalın `git push` ana daldayken ve dal bilinmiyorken sorulur; Git'in izlediği `build/` ve `cd .. && rm -rf dist` sorulur | R72 |
| Kapatılmış DANGEROUS kuralına uyan işlem Otomatik modda sorulur | R17, R72 |
| Birleşik komutun bir parçası kritikse bütün komut sorulur | R72, R15 |
| Agent'ın kendi izin sorusu Otomatik modda da kart açar ve kendiliğinden onaylanmaz | R28, R71 |
| Moda geçmek bekleyen kartı onaylamaz; Lonca kapalıyken kritik işlem R26'ya göre sorulur; mod değişip Lonca kapanınca hook yeni modu kullanır, okuyamazsa Dikkatli davranır | R71 |
| Telefonda otomatik modu açan adres yoktur; telefondan kapatınca bütün oturumlar Dikkatli olur ve masaüstü hemen gösterir | R73 |
| Otomatik modda sorulmayan RISKY işlem kayıtta işaretlidir | R73 |
| Tek seçim, çok seçim, "Diğer", çok soru, plan onayı, plan notu, form ve form reddi agent'a doğru ulaşır | R74 |
| İçinde gizli bilgi olan sorunun cevabı doğru soruyla eşleşir; maskeli metin agent'a gitmez | R74, R31 |
| "Terminalde cevapla" ve süre dolması soruyu ve planı terminalde açar; ikinci kart açılmaz, "Terminalde soruldu" görünür | R66, R75 |
| Bağlantı isteği ve tanınmayan biçim bekletilmeden terminale geçer; bağlantının yalnızca alan adı kaydedilir | R74 |
| Kart açıkken plan dosyası değişirse eski içerik onaylanamaz, yeni kart açılır | R74 |
| Telefon ve masaüstü aynı soruyu birlikte cevaplarsa biri `ALREADY_DECIDED` alır | R22, R74 |
| Boştaki oturum mesajla devam eder; çalışan oturumda mesaj tur sonunda bir kez iletilir; silinen mesaj gitmez | R76 |
| Yazarken gelen istek ve süre dolması taslağı silmez | R75, R76 |
| Mesaj metni, form değeri ve "Diğer" cevabı veritabanında, `spool\` klasöründe, arama dizininde, günlükte ve yedekte bulunmaz; soru aracının ve form içeren MCP çağrısının çıktısı da | R78 |
| Mesaj sıradayken Durdur'a basılır: mesaj iletilmez, durdurma sürer; yeniden gönderilince iletilir. Durdur'dan hemen önce iletilmiş mesajın turu da engellenir | R10, R76 |
| İki cihaz aynı anda mesaj yazarsa biri `MESSAGE_PENDING` alır; teslimle yarışan düzeltme `MESSAGE_DELIVERED` alır; yinelenen istek ikinci kez iletilmez | R76 |
| Mesaj alamayan her durumda doğru neden yazar ve metin kaybolmaz | R76 |
| Soru işaretiyle biten son mesaj "Cevabını bekliyor" yazar ve sayacı değiştirmez | R77 |
| Skill içindeki DANGEROUS ve kritik komut iki modda da çalışmaz; diğerleri çalışır ve kaydedilir | R79 |
| Başlaması görülmemiş bitiş satır açmaz; sürdürülen alt agent aynı satırda kalır; oturum kapanınca alt agent çalışıyor görünmez | R36, R69 |

## Kötü niyetli girdi
Komut ayrıştırıcıya kaçış karakterleri, iç içe tırnak, `$(...)`, ters tırnak, `;`, `&&`, `|`, satır sonu, Unicode benzer harfler ve PowerShell `-EncodedCommand` verilir. Beklenen: emin olunamayan hiçbir girdi SAFE çıkmaz.

## Başarım
Hook gecikmesi 200 ardışık SAFE çağrıyla geliştirme bilgisayarında ölçülür (R52). CI'da eşik uygulanmaz, sonuç yalnızca raporlanır; ortak makinede ölçüm oynaktır.

## Kapsam ölçütü
`lonca-core` için satır kapsamı en az %90. Diğer katmanlarda sayı hedefi yoktur; yukarıdaki tablo esastır.
