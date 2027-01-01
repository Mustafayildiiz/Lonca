---
title: "UI/UX Kuralları"
tags:
  - proje/lonca
  - tur/dokuman
created: 2026-12-24
updated: 2026-12-31
---

⬆️ [[Lonca]]

# UI/UX Kuralları

Bu belge temayı, ekranları, durumları ve her ekranda geçerli kuralları tanımlar. Tema 2026-12-30'da onaylandı; çalışan örneği kod klasöründeki `prototip/oturumlar.html` dosyasıdır.

## İlke
Kullanıcı ekrana baktığında önce şunu görür: **beni bekleyen bir şey var mı?** Bekleyen istek sayısı her ekranda aynı yerde, ikinci çubuğun sağında, mod düğmesinin solunda durur. Oturumlar ekranında kart, isteği gönderen agent'ın kolunun ucunda açılır.

## Tema: Kol
Her agent, soldan sağa akan zamanda bir koldur. Alt agent üstünün kolundan ayrılır, işi bitince geri katılır.

- "Şimdi" çizgisinin solunda agent'ın ne zaman başladığı ve kimden ayrıldığı, sağında durumu ve son işlemi bulunur.
- Her agent türünün kendi damgası vardır; tür hangi projede çalışırsa çalışsın damga aynıdır. Tanınmayan türde damga yerine türün ilk iki harfi yazar.
- Birden çok agent ürünü bağlıysa oturum adının yanında ürünün adı da yazar (ör. Codex).

| Kolun görünümü | Anlamı |
|---|---|
| Dolu | Çalışıyor |
| Ucu sarı | Seni bekleyen istek var (onay, soru, plan ya da form); sarı uzadıkça bekleme uzar |
| Dış çizgi | Durdu ya da bitti; hata verdiyse düğümde çarpı bulunur |
| Noktalı | Haber alınamıyor |
| Kırmızı kesik çizgi | Korumasız |

Durumlar çakışırsa çizgi için sıra: korumasız, haber alınamıyor, hata, durdu ya da bitti, çalışıyor. Sarı uç bunların hepsiyle birlikte görünebilir ve yanında ince bir ayırıcı çizgi bulunur. Durum her zaman sağda metinle de yazar.

### Renk
| Ad | Açık | Koyu | Kullanım |
|---|---|---|---|
| Zemin | `#eaece6` | `#1b1c1a` | Pencere |
| Yazı | `#22241f` | `#e9ebe4` | Ana metin |
| İkincil yazı | `#5a5e54` | `#a7ab9f` | Açıklama, son işlem |
| Çizgi | `#cdd1c6` | `#383b35` | Zaman çizgileri |
| Yüzey | `#f7f8f4` | `#272924` | Onay kartı |
| Komut zemini | `#e6e9e1` | `#1b1c1a` | Karttaki komut |
| Ana düğme | `#22241f` | `#ffc93c` | Onayla |
| Ana düğme yazısı | `#f7f8f4` | `#231c05` | |
| Bekleyen | `#ffc93c` | `#ffc93c` | Yalnızca seni bekleyen istek (Lonca'da ya da terminalde) ve koyu temada her ekrandaki ana düğme |
| Bekleyen yazısı | `#231c05` | `#231c05` | |
| Uyarı | `#a3261a` | `#f0917f` | Korumasız oturum |
| Proje 1 | `#2f62a8` | `#7faae3` | Hat rengi |
| Proje 2 | `#8a4b87` | `#d09acd` | Hat rengi |
| Proje 3 | `#3f6f4c` | `#8cc49b` | Hat rengi |
| Proje 4 | `#0f5a66` | `#84dde3` | Hat rengi |
| Proje 5 | `#633a16` | `#b98d5c` | Hat rengi |
| Proje 6 | `#3f434d` | `#dcdfe6` | Hat rengi |

Yedinci projeden başlayarak ekranda en az kullanılan renk yinelenir. Renk tek başına projeyi anlatmaz; adı da yazar.

### Yazı
Arayüzde Instrument Sans, komut ve dosya yollarında Sometype Mono. İkisi de SIL Open Font License 1.1 ile dağıtılır ve uygulamanın içinde gelir; internetten indirilmez (R51).

### Biçim
Menü, seçici, zaman ekseni, kollar ve düğmeler hap biçimindedir.

| Ölçü (px) | Geniş pencere | 1200 px'ten dar |
|---|---|---|
| Ana agent satırı, kolu, düğümü | 58, 36, 48 | 50, 32, 40 |
| Alt agent satırı, kolu, düğümü | 50, 28, 36 | 42, 24, 31 |
| Bekleyen işlem satırı | 46 | 38 |
| "Şimdi" sütunu | 70 | 56 |

Dar pencerede kollardaki proje adları gizlenir; ad, kolun ipucunda, onay kartında ve Liste görünümünde yazar. Üst menüye sığmayan ekranlar "Diğer" menüsünde toplanır.

Pencerede özel başlık çubuğu vardır; küçült, büyüt ve kapat düğmeleri sağ üst haptadır (K28).

### Cam
- Cam yalnızca yüzen parçalardadır: üst menü, görünüm seçici, zaman ekseni, "Şimdi" sütunu ve zaman merceği. Tek kattır; cam camın üstüne binmez.
- Onay kartı, komut ve düğmeler her zaman dolu zemindedir.
- Işığın kenarda kırılması `backdrop-filter` içindeki SVG süzgeciyle yapılır ve Chromium gerektirir (WebView2). Desteklemeyen tarayıcıda, ör. iPhone'da, düz buzlu cam görünür.
- Windows'ta saydamlık kapalıysa cam yerine dolu zemin kullanılır. iPhone bu ayarı sayfaya bildirmez.
- Windows karşıtlık temasında Liste görünümü açılır; kart, düğme ve satırlar kenarlıkla ayrılır.

### Hareket
Hareket bir değişikliği anlatır; süs için eklenmez. Hepsi yarıda kesilip yön değiştirebilir.

| Olay | Hareket |
|---|---|
| Onay ya da ret | Sarı kola geri çekilir, sonuç yazılır, sıradaki kart açılır |
| Kart kendiliğinden kapandı | Kart yerinde kalır; düğmelerin yerine sonuç gelir |
| Yeni istek | Sarı düğümden karta uzanır |
| Yeni işlem | Kol boyunca bir ışık akar, sonra işlem metni değişir |
| Katlanan agent'ı açma | Alt kollar ana koldan çıkar |
| Harita ve Liste geçişi | Kollar düğüme toplanır |
| Sekme değişimi | Seçili hap uzayarak yeni sekmeye geçer |

- Konumlar yay ile hareket eder (sertlik 170–300, sönüm 21–32; kütle 1). Seçili hapın önde giden kenarı daha hızlıdır (420, 38).
- İşlemler art arda gelirse hareketler sıraya girmez; yalnızca son işlem gösterilir.
- Klavyeyle yapılan işlem hareketsizdir. "Hareketi azalt" açıksa konum hareketi yapılmaz.

## Figma
Dosya: [Lonca](https://www.figma.com/design/OcT9bNs1hJvdmCYIWE0vkE). Ekranlar 2026-12-31 tarihinde onaylandı; Figma tek kaynaktır. Figma'ya ulaşılamıyorsa ekran uydurulmaz. "Tema yönleri" sayfaları eski denemelerdir, kullanılmaz.

| Sayfa | İçerik |
|---|---|
| [Tasarım sistemi](https://www.figma.com/design/OcT9bNs1hJvdmCYIWE0vkE?node-id=18-10) | Renk, yazı, ölçü, cam, hareket: açık `25:2`, koyu `25:671`. Bütün bileşenler: açık `28:1941`, koyu `28:3038` |
| [Bileşenler](https://www.figma.com/design/OcT9bNs1hJvdmCYIWE0vkE?node-id=18-11) | Bileşenlerin asılları. Adlar İngilizcedir ve koddaki bileşen adıyla aynıdır |
| [Ekranlar](https://www.figma.com/design/OcT9bNs1hJvdmCYIWE0vkE?node-id=23-2) | 167 kare, 14 bölüm. Katman adları `data-testid` olur |

Değişkenler: "Lonca / Renk" (Açık, Koyu), "Lonca / Kol rengi" (Proje 1–6, Uyarı), "Lonca / Damga", "Lonca / Boşluk ve köşe", "Lonca / Ölçü" (Geniş, Dar). Her değişkenin web karşılığı Figma'da yazar, ör. `var(--bg)`.

| Ekran | Durumlar ve düğüm kimlikleri |
|---|---|
| [E1 Oturumlar](https://www.figma.com/design/OcT9bNs1hJvdmCYIWE0vkE?node-id=36-2275) | 01 Harita açık `23:3`, 02 koyu `23:327`, 03 Liste açık `36:2276`, 04 koyu `36:2525`, 05 dar 960 `36:5077`, 06 dar İngilizce `36:5370`, 07 agent bağlı değil `36:3357`, 08 oturum yok `36:3403`, 09 bekleyen yok `36:3447`, 10 yükleniyor `36:3628`, 11 hata `36:3675`, 12 kalabalık `36:5663`, 13 Otomatik mod ve terminalde soruldu `37:3344`, 14 mod penceresi `37:3639`, 15 uzun işlem `37:3954`, 16 süre dolmak üzere ve iki istek `37:4165`, 17 kural önizlemesi `37:4455`, 18 notla ret `37:4738`, 19 telefondan onaylandı `37:5003`, 20 süre doldu `37:5282`, 21 karardan sonra `37:5567`, 22 tek seçim `37:5848`, 23 çok seçim `37:6069`, 24 plan `37:8301`, 25 plan değişti `37:8510`, 26 değişiklik iste `37:8707`, 27 form `37:8909`, 28 mesaj `37:9129`, 29 yazarken gelen istek `37:9324`, 30 durdurma ve bekletilen mesaj `37:9519`, 31 engellenen işlem `39:6240`, 32 çıkış uyarısı `37:9979`, 33 güncelleme ve yedek `39:6457`, 34 tepsi ve bildirim `37:10385`, 35 klavye odağı `47:13377`, 36 Oturum başlat düğmesi 0.3 `50:13966`, 37 oturum başlatma 0.3 `50:14223`, 38 gömülü oturumla çıkış 0.3 `50:14345` |
| [E2 Oturum ayrıntısı](https://www.figma.com/design/OcT9bNs1hJvdmCYIWE0vkE?node-id=39-6566) | 01 açık `39:6569`, 02 koyu `39:6725`, 03 agent'a süzülmüş `39:6881`, 04 üst agent belirsiz `39:7012`, 05 durdurma istendi `39:7172`, 06 oturumu sil `39:7330`, 07 adı temizle `39:7493`, 08 Kullanım 0.2 `39:7658`, 09 Terminal 0.3 `39:7815`, 10 zorla kapat 0.3 `39:7941`, 11 dar `39:8076`, 12 boş `39:8184`, 13 yükleniyor `39:8258`, 14 hata `39:8303` |
| [E3 Onaylar](https://www.figma.com/design/OcT9bNs1hJvdmCYIWE0vkE?node-id=41-6892) | 01 açık `41:6893`, 02 koyu `41:7042`, 03 bekleyen yok `41:7191`, 04 karar yok `41:7295`, 05 yükleniyor `41:7378`, 06 hata `41:7424`, 07 dar `41:7468` |
| [E4 Kayıt](https://www.figma.com/design/OcT9bNs1hJvdmCYIWE0vkE?node-id=41-7617) | 01 açık `41:7642`, 02 koyu `41:7845`, 03 sorulmayanlar `41:8048`, 04 ayrıntı `41:8167`, 05 temizleme onayı `41:8402`, 06 temizlenmiş `41:8646`, 07 sonuç yok `41:8876`, 08 dışa aktarma `41:8944`, 09 boş `41:9039`, 10 yükleniyor `41:9106`, 11 hata `41:9151`, 12 dar `41:9195` |
| [E5 Kullanım](https://www.figma.com/design/OcT9bNs1hJvdmCYIWE0vkE?node-id=42-10404) | 01 açık `42:10429`, 02 koyu `42:10566`, 03 eksik `42:10703`, 04 takip kapalı `42:10842`, 05 veri yok `42:10902`, 06 yükleniyor `42:10960`, 07 hata `42:11021`, 08 dar `42:11081` |
| [E6 Kurallar](https://www.figma.com/design/OcT9bNs1hJvdmCYIWE0vkE?node-id=42-8787) | 01 açık `42:8788`, 02 koyu `42:8969`, 03 komut deneme `42:9150`, 04 kural kapatma onayı `42:9349`, 05 kural ekleme `42:9539`, 06 kritik listesi `42:9755`, 07 proje kuralı yok `42:9979`, 08 yükleniyor `42:10144`, 09 hata `42:10189`, 10 dar `42:10233` |
| [E7 Bağlantılar](https://www.figma.com/design/OcT9bNs1hJvdmCYIWE0vkE?node-id=43-10272) | 01 açık `43:10273`, 02 koyu `43:10384`, 03 bozuk, güven bekliyor, eski sürüm `43:10495`, 04 fark `43:10616`, 05 test başarılı `43:10734`, 06 test başarısız `43:10868`, 07 yeniden bağla `43:10999`, 08 dosya değişmiş `43:11109`, 09 bilinen sınırlar `43:11201`, 10 yükleniyor `43:11321`, 11 hata `43:11367`, 12 dar `43:11411`, 13 takip kapalı `44:11633`, 14 kaldırma farkı `50:14624` |
| [E8 Telefon](https://www.figma.com/design/OcT9bNs1hJvdmCYIWE0vkE?node-id=44-11726) | 01 kapalı `44:11727`, 02 açık `44:11794`, 03 koyu `44:11883`, 04 Tailscale denetimi `44:11972`, 05 komut onayı `44:12055`, 06 QR `44:12123`, 07 masaüstü onayı `44:12220`, 08 kaldırma onayı `44:12318`, 09 çakışma `44:12416`, 10 yükleniyor `44:12479`, 11 hata `44:12528`, 12 dar `44:12576` |
| [E9 Ayarlar](https://www.figma.com/design/OcT9bNs1hJvdmCYIWE0vkE?node-id=43-11522) | 01 açık `43:11523`, 02 koyu `43:11668`, 03 telefon ayarıyla 0.3 `43:11813`, 04 saklama onayı `43:11976`, 05 kaydedilemedi `43:12130`, 06 dar `43:12281`, 07 yükleniyor `50:14705` |
| [E10 İlk kurulum](https://www.figma.com/design/OcT9bNs1hJvdmCYIWE0vkE?node-id=43-12426) | 01 agent seç açık `43:12450`, 02 koyu `43:12493`, 03 agent bulunamadı `43:12519`, 04 fark `43:12568`, 05 test `43:12606`, 06 çalışma modu `43:12643`, 07 dar `43:12680` |
| [M1 Onaylar](https://www.figma.com/design/OcT9bNs1hJvdmCYIWE0vkE?node-id=45-12454) | 01 açık `45:12455`, 02 koyu `45:12503`, 03 uzun işlem `45:12551`, 04 süre dolmak üzere `45:12603`, 05 notla ret `45:12645`, 06 soru `45:12692`, 07 plan `45:12758`, 08 form `45:12808`, 09 bilgisayardan karar `45:12873`, 10 geç kalan karar `45:12916`, 11 bilgisayara ulaşılamıyor `45:12960`, 12 bekleyen yok `45:12992`, 13 yükleniyor `45:13006`, 14 hata `45:13023`, 15 360 px `45:13039` |
| [M2 Oturumlar](https://www.figma.com/design/OcT9bNs1hJvdmCYIWE0vkE?node-id=45-13087) | 01 açık `45:13088`, 02 koyu `45:13188`, 03 Otomatik açık `45:13288`, 04 kapatma onayı `45:13390`, 05 oturum yok `45:13500`, 06 yükleniyor `45:13518`, 07 hata `50:14778` |
| [M3 Oturum ayrıntısı](https://www.figma.com/design/OcT9bNs1hJvdmCYIWE0vkE?node-id=46-13094) | 01 akış açık `46:13095`, 02 koyu `46:13152`, 03 iş dağılımı `46:13209`, 04 mesaj açık `46:13275`, 05 durdurma onayı `46:13334`, 06 durdurma istendi `46:13399`, 07 mesaj yaz `46:13450`, 08 boş `50:14800`, 09 yükleniyor `50:14857`, 10 hata `50:14917` |
| [M4 Eşleşme](https://www.figma.com/design/OcT9bNs1hJvdmCYIWE0vkE?node-id=46-13478) | 01 cihaz adı açık `46:13488`, 02 koyu `46:13501`, 03 onay bekleniyor `46:13515`, 04 kod geçersiz `46:13521`, 05 eşleşti `46:13529`, 06 reddedildi `46:13535` |

Ekranlar çizilirken netleşen kurallar:
- Kartın ikincil bağlantıları düğmelerin yanına sığmazsa alt satıra iner (dar pencere, İngilizce).
- Telefonda kart düğmeleri tam genişlikte ve 48 px, diğer dokunma hedefleri en az 44 px'tir. "Bu projede hep izin ver" telefonda yoktur (R23).
- 0.3'te ikinci çubukta, sayacın solunda "Oturum başlat" düğmesi bulunur (R7).
- Haritada klavyeyle seçilen satırın çevresinde odak halkası görünür.
- Kurallar ekranında kapatılabilen yerleşik kuralda "Kapat", kullanıcının kuralında "Düzenle" bulunur; kilitli kuralda kilit simgesi durur.
- Oturum ayrıntısında geniş pencerede iş dağılımı solda, akış sağda yan yanadır; dar pencerede ikisi sekme olur.
- Kullanım ekranında proje payları projenin kol rengiyle çizilir; günlük sütunlar yazı rengindedir.

## Masaüstü ekranları
| No | Ekran | İçerik | Kurallar | Sürüm |
|---|---|---|---|---|
| E1 | Oturumlar (açılış) | Harita ve Liste görünümü; tek açık onay kartı; bekleyen işlem sayısı; korumasız oturum uyarısı | R6, R9, R36, R55, R60–R78 | 0.1 |
| E2 | Oturum ayrıntısı | Akış ve İş dağılımı (ağaç listesi); 0.2'de Kullanım; 0.3'te Terminal | R10, R11, R36–R40 | 0.1 |
| E3 | Onaylar | Bekleyenler ve son kararların listesi; karar verilmez, "İncele" kartı E1'de açar (R61) | R20–R29, R57, R61, R66 | 0.1 |
| E4 | Kayıt | Süzme, arama, dışa aktarma, içerik temizleme | R30–R35, R53 | 0.1 |
| E5 | Kullanım | Gün, proje, agent ve modele göre token ve maliyet | R40–R43 | 0.2 |
| E6 | Kurallar | Yerleşik, genel ve proje kuralları; yerleşik kuralı kapatma; komut deneme; kritik listesi; bilinen sınırlar | R13–R19, R72 | 0.1 |
| E7 | Bağlantılar | Desteklenen agent'ların durumu, kurulum farkı, test, bilinen sınırlar | R1–R5, R54 | 0.1 |
| E8 | Telefon | Tailscale durumu, QR, eşleşmiş cihazlar | R44–R48, R58 | 0.3 |
| E9 | Ayarlar | Dil, tema, çalışma modu, telefondan mesaj izni, saklama, otomatik başlatma | R34, R46, R50, R70 | 0.1 |
| E10 | İlk kurulum | Agent seç, farkı gör, bağla, test et, çalışma modunu seç | R1–R5, R70 | 0.1 |

Ayrıca: tepsi menüsü (bekleyen onay sayısı, pencereyi aç, çık) ve masaüstü bildirimi.

## Telefon ekranları
Tamamı 0.3 sürümündedir.

| No | Ekran | İçerik |
|---|---|---|
| M1 | Onaylar (açılış) | Tek açık kart: onay, soru, plan ya da form (R61, R63, R67, R68, R74); diğer bekleyenler tek satır |
| M2 | Oturumlar | Canlı liste; çalışma modu ve Otomatik açıksa kapatma (R73) |
| M3 | Oturum ayrıntısı | Akış, iş dağılımı (girintili liste), durdur |
| M4 | Eşleşme | Kod, cihaz adı, masaüstü onayını bekleme |

Telefon ekranları masaüstünün küçültülmüşü değildir; tek elle karar vermeye göre düzenlenir.

## Onay kartı
Sırasıyla:
1. Kalan süre ve işlemin tek cümlelik açıklaması
2. İşlemin tamamı, sabit genişlikli yazıyla; en çok 8 satır görünür (dar pencerede 5), gerisi kart içinde kayar ve "N satır daha" yazar
3. İş zinciri, tek satır: `Claude Code › reviewer › test-runner`
4. Proje ve tetikleyen kural
5. Süre dolunca ne olacağı
6. Onayla, Reddet; ikincil olarak "Bu projede hep izin ver" (yalnızca masaüstü, R23) ve "Notla reddet" (R24)

- Açıklama R67'ye göre şablondan üretilir, model kullanılmaz.
- "Bu projede hep izin ver" önce eklenecek kuralı kartın içinde gösterir; "Kuralı ekle ve onayla" ile ikisi birlikte kaydedilir (R23). Önizleme açıkken kart kapanırsa önizleme kalkar; sonuç kural eklenmiş gibi görünmez.
- Maskelenen yer "gizlendi" diye işaretlenir.
- Onayla düğmesi kendiliğinden odaklanmaz; Enter ile yanlışlıkla onay verilmez. Karar klavyeyle verildiyse odak sıradaki kartın başlığına gider.
- Aynı anda tek kart açıktır; diğerleri kalan süre, açıklama ve "İncele" ile tek satırda bekler (R61).
- Kullanıcının kararı dışında kapanan kart yerinde kalır, sonucu yazar ve "Sıradaki" ya da "Kapat" gösterir (R61).
- Açık kartın düğmeleri kullanıcı bir şey yapmadan yerinden oynamaz (R63).
- Karardan sonra kart iki adımı ayrı gösterir: "İzin verildi", ardından "Çalıştı" ya da "Hata verdi". Çalıştığı bilgisi gelmezse "Çalıştığı görülmedi" yazar.
- Üst agent bilgisi gecikirse zincirde "belirleniyor" yazar.

## Soru kartı ve yazı alanı
- Soru, plan, form ve mesaj onay kartıyla aynı yerde, aynı tek kart olarak açılır; ayrı bir sohbet çubuğu yoktur.
- Birden çok soru sırayla gösterilir: "1 / 2", "Geri" ve "İleri"; son soruda "Gönder". Tek seçimde yuvarlak, çok seçimde kare işaret kullanılır.
- "Terminalde cevapla" soru, plan ve form kartının sağ altındadır.
- Plan kartında onaydan sonraki izin modu yazar, ör. "Onaydan sonra: her düzenlemeyi sorar".
- Metin alanı sabit yüksekliktedir ve içinde kayar. Enter gönderir, Shift+Enter alt satıra geçer.
- Mesaj alabilen oturumun satır sonunda "Yaz" bulunur; son mesajı soruysa "Cevapla", sırada mesaj varsa "Sıradaki mesaj" yazar. Alt agent'a doğrudan yazılmaz.
- Yazı alanı açıkken aynı oturumdan istek gelirse alan açık kalır, istek sayaca girer; alan kapanınca isteğin kartı açılır.
- Vazgeç ve Esc yazılanı silmez; aynı oturumda yeniden açılınca metin durur.
- Mod düğmesi ikinci çubuğun sağ ucundadır; sayaç onun solunda durur. Tıklanınca iki modun ne sorduğunu yazan bir pencere açılır; kritik türlerin tamamı, kalanın agent'ın kendi iznine kaldığı, bilinen sınır ve agent'ın kendi sorularını da sorduğu oturum sayısı yazar.
- Otomatik modda sorulmayan işlem için satırda ayrı bir işaret çıkmaz; kayıtta süzülür (R73).
- Durdur'dan sonra bekletilen mesaj satırda "Mesaj bekletildi" ve "Mesajı aç" ile görünür.

## Durum metinleri
| Değer | Türkçe | İngilizce |
|---|---|---|
| RUNNING | Çalışıyor | Running |
| WAITING_APPROVAL | Onay bekliyor; istek soru ya da form ise "Cevabını bekliyor" | Waiting for approval / Waiting for your answer |
| IDLE | Yeni görev bekliyor | Waiting for a new task |
| LOST | Haber alınamıyor | No signal |
| ENDED | Kapandı | Ended |
| Son mesajı soru olan IDLE (R77) | Cevabını bekliyor | Waiting for your reply |
| Terminalde soruldu (R66) | Terminalde soruldu | Asked in terminal |
| DONE (alt agent) | Bitti | Done |
| FAILED (alt agent) | Hata verdi | Failed |
| STOPPED (alt agent) | Durdu | Stopped |
| SAFE | Güvenli | Safe |
| RISKY | Riskli | Risky |
| DANGEROUS | Tehlikeli | Dangerous |
| PENDING | Bekliyor | Pending |
| APPROVED | Onaylandı | Approved |
| ANSWERED | Cevaplandı | Answered |
| TERMINAL | Terminale bırakıldı | Left to terminal |
| CAREFUL | Dikkatli | Careful |
| AUTO | Otomatik | Automatic |
| DENIED | Reddedildi | Denied |
| EXPIRED | Süresi doldu | Expired |
| CANCELLED | İptal oldu | Cancelled |

## Her ekranda tasarlanacak durumlar
Boş, yükleniyor, hata ve dolu. Ayrıca:
- E1: hiç agent bağlı değil; agent bağlı ama oturum yok; bekleyen işlem yok; çok sayıda agent; eksenden eski oturum; "Daha eski (N)"; korumasız oturum; terminalde soruldu; kapanmış kart; uzun komut; aynı agent'ın iki isteği; her soru biçimi; yazarken gelen istek; mesaj alamayan oturum; Durdur nedeniyle bekletilen mesaj; değişen plan; otomatik mod
- E1 ve M1 onay kartı: süre dolmak üzere; karar başka cihazdan verildi; karar geç kaldı
- E3: bekleyen yok; henüz karar yok
- E4: içeriği temizlenmiş kayıt
- E5: veri yok; kullanım takibi kapalı; toplam eksik
- E7: NEEDS_TRUST, UNSUPPORTED_VERSION, BROKEN ve güncelleme sonrası "yeniden bağla"
- M1: bilgisayara ulaşılamıyor

## Kalite kuralları
- Durum yalnızca renkle anlatılmaz; yanında metin bulunur.
- Metin kontrastı en az 4,5:1. Odak halkası görünür. "Hareketi azalt" ayarına uyulur.
- Tüm işler klavyeyle yapılabilir. Haritada yukarı ve aşağı ok satırlar arasında gezer, Enter oturum ayrıntısını açar.
- Üst menü 960 px'te Türkçe ve İngilizce adlarla taşmaz.
- Tam beyaz (`#ffffff`) zemin kullanılmaz. Açık ve koyu tema vardır.
- Ekranda tek ana eylem öne çıkar; renk süs için kullanılmaz.
- Masaüstünde en küçük pencere 960×640 (bilinen sınır: 1920 px ekranda %125 ölçekte yarım ekran 768 px'tir, pencere oraya sığmaz); telefonda en dar ekran 360 px. İçerik ölçeklenmez, yeniden düzenlenir.
- 200 olaydan uzun akış sanal liste ile çizilir.
- Örnek veri gerçekçi ve Türkçedir.

## Kaçınılacaklar
Mor-mavi ve neon gradyan, parlayan kenar, cam üstüne cam, kart ve komutta cam, kat kat gölge, emoji simge, sahte "AI" rozeti, anlamsız sayı kartı, boş selamlama, her karta simge ve rozet.
