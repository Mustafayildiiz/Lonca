---
title: "Kararlar"
tags:
  - proje/lonca
  - tur/dokuman
created: 2026-12-24
updated: 2027-01-02
---

⬆️ [[Lonca]]

# Kararlar

Yeni karar sona eklenir. Değişen karar silinmez; "yerine geçti" diye işaretlenir.

| No | Karar | Gerekçe | Vazgeçilen |
|---|---|---|---|
| K1 | Tauri 2, Rust, React | Küçük paket; süreç ve kanal işleri Rust'ta; aynı arayüz telefonda da çalışır | Electron, Go + Flutter |
| K2 | Kontrol hook ile, kullanım verisi OpenTelemetry ile; Copilot CLI'da telemetri dosyadan okunur | Agent'ların belgelediği yollar; konuşma dosyası biçimleri kararlı arayüz sayılmıyor. Copilot şifresiz yerel adrese göndermiyor | Konuşma dosyasını okumak |
| K3 | Lonca resmî CLI'yı gömülü terminalde açar; ACP ilk sürümde yok | Üçüncü taraf uygulama istekleri abonelik üzerinden yönlendiremez; değiştirilmemiş CLI'ya kullanıcının kendi girişi serbest | ACP ile özel sohbet ekranı |
| K4 | HTTP hook yerine `lonca-hook.exe` | Lonca kapalıyken de kural uygulanır; HTTP hatası çoğu agent'ta işlemi geçirir | Agent'ın HTTP hook'u |
| K5 | Karar yoksa yanıt agent'a göre değişir (R26) | `ask` her agent'ta yok; desteklenmeyen yanıt Codex'te işlemi geçirir | Tek ortak davranış |
| K6 | Yerleşik SAFE kuralında karar bildirilmez; `allow` yalnızca kullanıcının kendi kuralında ya da onayında döner | Lonca, agent'ın kendi iznini kendiliğinden gevşetmemeli | Her SAFE işlemde `allow` |
| K7 | Tanınmayan komut RISKY | Yanlış güven, fazla sorudan daha kötü; "hep izin ver" yorgunluğu azaltır | Tanınmayanı geçirmek |
| K8 | Kurallar repoda değil Lonca'da | Agent repodaki kural dosyasını değiştirebilir | Repoda kural dosyası |
| K9 | Telefon bağlantısı Tailscale Serve ile | Geçerli HTTPS, ana ekrana kurulum ve bildirim; kendinden imzalı sertifika iPhone'da sorunlu | Yerel ağda kendi sertifikamız, aktarma sunucusu |
| K10 | Telefona canlı akış SSE ile | Tek yön yeterli; karar normal istekle gider | WebSocket |
| K11 | Kayıt "değiştirilemez" diye tanıtılmaz | Agent aynı kullanıcıyla çalıştığı için bu iddia kanıtlanamaz | İmzalı kayıt zinciri |
| K12 | Lisans Apache-2.0 | Serbest kullanım ve patent koruması | MIT, AGPL-3.0 |
| K13 | Ad Lonca kalır | Anlamı uygun; Lorca ile karışma riski kabul edildi | Yeni ad |
| K14 | 0.1–0.3'te otomatik güncelleme ve kod imzası yok | İmza ücretli olabilir. İmzasız uygulama SmartScreen uyarısı verir ve [Smart App Control](https://learn.microsoft.com/en-us/windows/apps/develop/smart-app-control/overview) açık bilgisayarda engellenir; README'de yazılır, 0.1 yayınından önce yeniden değerlendirilir | İmzalı kurulum |
| K15 | "Hep izin ver" birebir eşleşir; SAFE kuralı yerleşik DANGEROUS'u ezemez | Önek izni `--force` gibi ekleri de geçiriyordu | Önek izni |
| K16 | Gemini CLI kapsamdan çıktı; Antigravity CLI sonraki fazda | Gemini CLI 18 Haziran 2026'dan beri ücretsiz, Pro ve Ultra hesaplara kapalı ([duyuru](https://developers.googleblog.com/an-important-update-transitioning-gemini-cli-to-antigravity-cli/)); Antigravity'nin hook sözleşmesi farklı | Gemini CLI'ı desteklemek |
| K17 | Üç adımda yayın: 0.1, 0.2, 0.3 | Tek geliştirici için ilk kullanılabilir sürüm erken çıkar | Tek büyük sürüm |
| K18 | Hook programı çalışmazsa işlem engellenir; Codex için S2 sonucu beklenir | Koruma sessizce düşmemeli | İşlemi geçirmek |
| K19 | Kayıt içeriği temizlenebilir; temizleme eski yedekleri de siler | Maskeleme garanti değildir; silinen bilgi yedekte kalmamalı | Silinemez kayıt; yedeklerin süreyle temizlenmesi |
| K20 | Süreyi çekirdek tutar, hook yalnızca yedektir | Son anda verilen onay ile süre dolması yarışıyordu | Süreyi hook'un tutması |
| K21 | OTLP belirteci ve bildirim anahtarı veritabanında durur | Aynı Windows kullanıcısı agent ayarlarını zaten okuyabilir | Ayrı anahtar kasası |
| K22 | Tema "Kol": zaman soldan sağa akar, her agent bir kol, tek onay kartı açık | Kim ne zaman başladı ve ne kadardır bekliyor tek bakışta görünür | Panel düzenleri, Halka, Atölye; bütün kartları açık tutmak |
| K23 | Harita 0.3 yerine 0.1'de | Onaylanan temanın ana ekranı haritadır | 0.1'de yalnızca ağaç listesi |
| K24 | Harita hazır graf kütüphanesi olmadan yazılır | Yerleşim serbest graf değil, zamana bağlı satırlardır; düğüm, kol ve kart aynı karede hareket etmeli | @xyflow/react |
| K25 | Işığı kıran cam yalnızca yüzen parçalarda ve tek kat; kart ve komut dolu zeminde. iPhone'da düz buzlu cam | Komut her zaman net okunmalı; kırılma yalnızca Chromium'da çalışıyor | Her yerde cam |
| K26 | Oturum adı kullanıcının ilk görevinden gelir. **K27 yerine geçti** | Agent'ın oturuma ad bildirmediği sanılıyordu | Modelle özet üretmek |
| K27 | Oturum adı önce kullanıcının agent'ta verdiği addan, yoksa ilk görevinden gelir (R65) | Claude Code kullanıcının verdiği adı `session_title` ile bildiriyor ([belge](https://code.claude.com/docs/en/hooks)); kendi ürettiği adı bildirmiyor | Yalnızca ilk görev; modelle özet |
| K28 | Özel başlık çubuğu, hap biçiminde pencere düğmeleri | Onaylanan görünüm. Windows yerleşim menüsü S9'da denenir | Standart başlık çubuğu |
| K29 | Kullanıcının kararı dışında kapanan kart yerinde kalır; üstteki değişiklikte görünüm kartı yerinde tutar | Kendiliğinden açılan kartın Onayla düğmesi eskisinin üstüne geliyordu; okunmamış işlem onaylanabiliyordu | Sıradaki kartı hemen açmak; üstteki satırları bekletmek (R6'daki 1 saniye bozulur) |
| K30 | Uzun işlemin sonu görülmeden onay verilemez (R68) | Riskli parça komutun sonunda olabilir | Yalnızca uyarı yazmak |
| K31 | Masaüstünde karar yalnızca Oturumlar ekranındaki kartta verilir; Onaylar ekranı listeler | Yanlış onay koruması tek yerde kalır | Aynı kartı iki ekranda göstermek |
| K32 | Kullanıcının görev metni kayda yazılmaz | Aynı metnin ikinci kopyası temizlemeden kaçabilirdi | Metni olayda da saklayıp birlikte temizlemek |
| K33 | İki mod: Dikkatli ve Otomatik. Otomatik yalnızca kritik işlemi sorar, kalanını agent'ın kendi iznine bırakır; Lonca kendiliğinden `allow` döndürmez | Her riskli işlemi sormak kullanıcıyı yoruyor. Claude Code terminalde kendi `auto` modunda başlıyor ve işlemleri kendisi de denetliyor ([belge](https://code.claude.com/docs/en/permission-modes)); `allow` bu denetimi ve kullanıcının "sor" kuralını atlatabilirdi | Kritik olmayana `allow` dönmek; hiç sormayan mod; oturum ya da proje başına mod |
| K34 | Kritik ayrı bir seviye değil, RISKY işlemin işaretidir. Bağlamı bilinmeyen işlem kritik sayılır | Üç seviye, sıralama ve var olan kurallar değişmez; `git push` ve silmenin etkisi yalnızca metinden bilinemez | Dördüncü risk seviyesi |
| K35 | Agent'ın soruları onay kartında cevaplanır | Tek yer, tek yanlış tıklama koruması; Claude Code bunu hook ile destekliyor | Ayrı sohbet ekranı |
| K36 | Terminaldeki oturuma mesajın yolu S11'de seçilir: tur sonu hook'u, oturumun mesaj kanalı ya da bekleyen hook | Üçü de değiştirilmemiş CLI ile çalışır; hiçbiri bu iş için kanıtlı değil | Kanallar (`--channels`, önizlemede); tuş göndermek; `claude -p --resume` |
| K37 | Kullanıcının serbest yazdığı metin (mesaj, form, "Diğer") kaydedilmez ve oturuma ad vermez | Parola içerebilir; kaydedilmeyen metin temizlemeden kaçamaz | Maskeleyip kaydetmek |
| K38 | Skill içindeki kritik komut sorulmadan engellenir (R79) | Agent bu olayda yalnızca engellemeye izin veriyor | Kaydedip geçirmek |
| K39 | Komut ancak ham metni izinli biçime uyuyorsa SAFE olabilir; ayrıştırıcı ağacı seviyeyi yalnızca yükseltir. Uymayan komut çözümlenemeyen sayılır: RISKY ve kritik. Kullanıcının önekli SAFE kuralı da bu denetimden geçer; birebir kural değişmez | S8 olumsuz: 77 kötü niyetli örneğin 13'ünde ağaç hatasız göründü ama gizli komutu göstermedi, 12'si zararsız göründü (`fixtures/command-parsing/`). Bedeli: değişken içeren zararsız komutlar da sorulur | Ağaçta hata yoksa sonuca güvenmek; yalnızca ASCII dışı karakterleri elemek (kaçakların çoğu saf ASCII) |

## Kapsam aşamasından sonra değişenler
- ACP ilk sürümden çıktı (K3).
- Lonca'dan başlatılan oturumun da terminali olduğu için "cevap gelene kadar bekler" kuralı kalktı; R26 her oturumda aynıdır.
- Telefon "aynı ağda" yerine Tailscale ile bağlanır (K9).
- Gemini CLI çıktı, yayın üç adıma bölündü (K16, K17). Bu iki değişiklik plan denetimi sonrasında onaylandı.
- Harita 0.1'e geldi (K23). Tema onayıyla birlikte 2026-12-30'da değişti.
- Plan denetiminin üçüncü turundan sonra R10 değişti, R61–R65 düzeltildi ve R66–R69 eklendi (2026-12-31).

## Açık kalan belirsizlik
Anthropic'in koşulları, değiştirilmemiş Claude Code'a kullanıcının kendi hesabıyla girmesine izin veriyor. Gömülü terminalin (R7) "ürün içinde çalıştırma" sayılıp ticari koşullara girip girmediği hukuken net değil. 0.3'ten önce yeniden bakılır; sorun çıkarsa CLI dış terminalde açılır.
