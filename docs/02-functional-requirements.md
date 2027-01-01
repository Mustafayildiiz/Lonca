---
title: "İşlevsel Gereksinimler"
tags:
  - proje/lonca
  - tur/dokuman
created: 2026-12-24
updated: 2026-12-31
---

⬆️ [[Lonca]]

# İşlevsel Gereksinimler

Sabit değerlerin (durum, seviye, tür) tek kaynağı: [[Lonca/docs/04-database-design|Veritabanı Tasarımı]], "Sabit değerler". Hangi kuralın hangi sürümde geldiği: [[Lonca/docs/10-roadmap|Yol Haritası]].

## Agent bağlantısı
- **R1** Lonca üç CLI'yı (Claude Code, Codex, Copilot CLI) algılar; sürümünü ve bağlantı durumunu gösterir. Sürüm çıktısı okunamayan kısayol kurulu sayılmaz. En düşük sürümün altındaki CLI bağlanmaz ve nedeni yazılır.
- **R2** Agent ayar dosyasına yazmadan önce değişikliği fark olarak gösterir, onay ister ve yedek alır.
- **R3** Bağlantıyı kaldırmak yalnızca Lonca'nın eklediği kayıtları siler; kullanıcının kayıtlarına dokunmaz.
- **R4** Kullanıcının kendi OpenTelemetry ayarı varsa değiştirilmez. O agent'ta kullanım takibi kapalı görünür ve nedeni yazılır.
- **R5** Bağlantı testi, zararsız bir deneme olayını uçtan uca gönderir ve sonucu gösterir.

## Oturumlar
- **R6** Terminalde açılan oturum, ilk hook olayından sonra en geç 1 saniyede listede görünür.
- **R7** Kullanıcı agent ve proje klasörü seçerek oturum başlatır. Lonca, agent'ın değiştirilmemiş resmî CLI'sını gömülü terminalde açar.
- **R8** Lonca hiçbir agent'ın giriş bilgisini okumaz, saklamaz ya da iletmez. Giriş agent'ın kendi akışında yapılır.
- **R9** Her oturum şu durumlardan birindedir: RUNNING, WAITING_APPROVAL, IDLE, LOST, ENDED.
- **R10** "Durdur" yumuşaktır: bekleyen onaylar reddedilir, oturumun ve o anda çalışan alt agent'ların her yeni adımı engellenir. Bu sürede "durdurma istendi" ve masaüstünde "Durdurmayı kaldır" görünür.
  - Alt agent'ın bitmesi isteği tek başına silmez; raporu ana agent'a sonraki turda gelir ve o tur da engellenir. Zamanlanmış görev ve başka oturumun mesajı da silmez.
  - İstek, ana agent'ın turu bittiğinde çalışan alt agent, arka plan işi ve zamanlanmış görev yoksa kendiliğinden silinir. Oturum kapanınca da silinir.
  - Kullanıcının yazdığı yeni görev ana agent'ı serbest bırakır; durdurma anında çalışan alt agent'lar bitene kadar engelli kalır. Görevi kullanıcının yazdığı kesin değilse istek açık kalır.
  - Durdurulduğu anda sırada mesaj varsa (R76) mesaj bekletilir ve "Durduruldu; mesaj gönderilsin mi?" sorulur. Kullanıcı yeniden göndermedikçe iletilmez ve isteği kaldırmaz.
  - Boşta duran ve arkada işi olmayan oturumda "Durdur" sunulmaz. Lonca kapalıyken durdurma uygulanmaz; açık istek varken çıkışta bu söylenir.
- **R11** "Zorla kapat" yalnızca gömülü terminaldeki oturumda vardır; onay ister ve süreç ağacını kapatır.
- **R12** Pencere kapanınca Lonca tepside çalışmaya devam eder. Gömülü oturum açıkken çıkış uyarı verir.

## Risk kuralları
- **R13** Her işlem SAFE, RISKY ya da DANGEROUS seviyesini alır.
- **R14** Seviye şu sırayla bulunur: kilitli yerleşik kural → açık yerleşik DANGEROUS kuralı → proje kuralı → genel kural → diğer yerleşik kurallar. Aynı kapsamda en yüksek seviye kazanır. Sonuç RISKY ise birebir eşleşen izin (R23) onu SAFE yapar; sonuç DANGEROUS ise etkisizdir.
- **R15** Birleşik komutta en riskli parça geçerlidir. Çözümlenemeyen ya da tanınmayan komut RISKY sayılır.
- **R16** Yerleşik kuralla SAFE çıkan işlemde Lonca karar bildirmez; agent'ın kendi izin kuralları geçerli kalır. Kullanıcının kendi yazdığı SAFE kuralı açık izin sayılır ve `allow` döndürür. Lonca hiçbir modda agent'ın iznini kendiliğinden gevşetmez.
- **R17** DANGEROUS işlem gerekçesiyle engellenir ve onay kuyruğundan onaylanamaz. Kilitli olmayan yerleşik DANGEROUS kuralı, yalnızca masaüstündeki Kurallar ekranında adıyla kapatılabilir. Kapatılınca eşleşen işlem en az RISKY olur; onu yalnızca birebir eşleşen izin SAFE yapabilir, önek ya da yol kuralı yapamaz.
- **R18** Şunlar kilitlidir ve gevşetilemez: Lonca'nın kurulum ve veri klasörlerine yazmak, agent'ların kullanıcı düzeyindeki hook ve telemetri ayarını değiştirmek.
- **R19** Kurallar ekranında bir komut denenebilir; hangi kuralın hangi seviyeyi verdiği görünür.

### Yerleşik kurallar
| Seviye | Örnekler |
|---|---|
| SAFE | Okuma ve arama (aşağıdaki hassas okuma dışında); agent'ın bilinen iç araçları (ör. görev listesi, araç arama); proje içinde dosya düzenleme; `git status`, `git diff`, `git log`; tanınan test, derleme ve lint komutları |
| RISKY | Dosya silme, `git push`, ağ isteği, paket kurma, proje dışına yazma, MCP araç çağrısı, tanınmayan komut ya da araç |
| RISKY | Hassas okuma: `.env`, anahtar dosyaları, `.ssh`, tarayıcı profili, kimlik bilgisi dosyaları, Lonca'nın veri klasörü; ortam değişkenlerini ya da belirteci yazdıran komut (`printenv`, `gh auth token`) |
| RISKY | Korunan yollara yazma: `.git/`, CI tanımları, `.claude/`, `.codex/`, `.github/hooks/` ve kendiliğinden kod çalıştırabilen dosyalar (`.husky/`, `.vscode/`, `.idea/`, `.devcontainer/`, `.npmrc`, `.yarnrc`, `.mcp.json`, `.envrc`, `.pre-commit-config.yaml`, kabuk açılış dosyaları). Tam liste Claude Code'un [korunan yollarını](https://code.claude.com/docs/en/permission-modes) ve oradaki istisnaları içerir |
| SAFE | Agent'ın kendi çalışma dosyalarına yazma: bu oturumun plan dosyası, geçici klasörü (`scratchpad_dir`), bellek klasöründeki `.md` dosyaları. `.claude/worktrees/` içindeki dosya proje içi sayılır |
| DANGEROUS | Proje kökünü ya da kullanıcı klasörünü özyinelemeli silme, disk biçimlendirme, `git push --force` ile ana dala yazma, indirilen betiği doğrudan çalıştırma, kayıt defterinde sistem alanına yazma |

- Kullanıcıya soru soran ve plan sunan araçlar risk kuralına girmez; R74'e göre kartta sorulur.
- Alt agent başlatmak SAFE sayılır; alt agent'ın her işlemi ayrıca değerlendirilir.
- **Bilinen sınır:** Agent zararlı işi kendi yazdığı ya da değiştirdiği bir betiğe, teste veya yapılandırmaya koyup tanınan bir komutla çalıştırabilir. Lonca komutun içindeki programın ne yapacağını bilemez. Bu, Kurallar ekranında, mod penceresinde ve README'de yazılır.

## Onaylar
- **R20** RISKY işlem kuyruğa PENDING olarak girer ve agent bekletilir. Otomatik modda yalnızca kritik olan girer (R71).
- **R21** Onay kartı şunları gösterir: açıklama cümlesi (R67), agent ve iş zinciri, proje, işlemin tamamı (gizli bilgiler maskeli, boyut sınırı uygulanmadan), tetikleyen kural, kalan süre ve süre dolunca ne olacağı.
- **R22** İlk karar geçerlidir. Sonraki karar `ALREADY_DECIDED` alır.
- **R23** Onay yalnızca bekleyen o tek çağrı içindir. "Bu projede hep izin ver", birebir aynı işlem için SAFE seviyeli bir proje kuralı oluşturur; önce kuralı gösterir ve yalnızca masaüstünde bulunur. Kural ile onay birlikte yazılır: onay kabul edilmezse kural da eklenmez. Neyin "birebir aynı" sayıldığı [[Lonca/docs/03-technical-architecture|Teknik Mimari]] belgesindedir. Şu işlemlerde bu seçenek sunulmaz: maskelenen bilgi içeren işlem, dosya yazma, yerel bir betik ya da program dosyasını çalıştıran komut ve hedef dalı yazmayan push. Bunlarda aynı komut sonradan başka bir iş yapabilir.
- **R24** Redde isteğe bağlı not yazılabilir; not agent'a iletilir.
- **R25** Karar için 540 saniye beklenir. Süreyi çekirdek tutar; dolunca kayıt EXPIRED olur ve R26 uygulanır.
- **R26** Karar yoksa (süre doldu ya da Lonca kapalı), sorulması gereken RISKY işlemde davranış aşağıdaki tablodadır. Oturumun nereden başlatıldığı sonucu değiştirmez.
- **R27** Lonca kapalıyken `lonca-hook` son kural kopyasını kullanır; kopya yoksa ya da okunamıyorsa programa gömülü kuralları. DANGEROUS işlem Lonca kapalıyken de engellenir.
- **R28** Claude Code ve Codex kendi izin sorusunu soracağında bu soru da kuyruğa düşer (kaynak: AGENT). Süre dolarsa ya da Lonca kapalıysa karar bildirilmez ve agent kendi sorusunu gösterir. Lonca'nın süresi dolduğu için agent'a geri verdiği işlem ikinci kez kuyruğa girmez. Copilot CLI'da benzer olay izin denetiminden önce çalıştığı için kullanılmaz.
- **R29** Bekleyen işlemin agent'ı kapanırsa kayıt CANCELLED olur.

### Karar yoksa davranış
| Agent | RISKY işlem | Neden |
|---|---|---|
| Claude Code | Agent terminalde sorar (`ask`) | `ask` belgelenmiş. `bypassPermissions` ve `dontAsk` modlarında engellenir |
| Copilot CLI | Agent terminalde sorar (`ask`) | Autopilot modunda `ask` zaten ret sayılır |
| Codex | Engellenir, gerekçe yazılır | `ask` desteklenmiyor; dönerse çağrı devam eder |

## İşlem kaydı
- **R30** Her olay kayda eklenir. Kullanıcının görev metni olaya yazılmaz; yalnızca R65'teki oturum adında saklanır. Arayüzde kayıt düzenlenemez; yalnızca R53 ile içeriği temizlenir.
- **R31** Gizli bilgiler diske yazılmadan ve telefona gönderilmeden önce maskelenir.
- **R32** Kayıt; proje, agent, seviye, karar, tarih ve metne göre süzülür.
- **R33** Süzülen kayıt masaüstünden JSONL ya da CSV olarak dışa aktarılır.
- **R34** Kayıtlar 90 gün saklanır; süre ayarlardan 30, 90, 365 gün ya da sınırsız seçilir.
- **R35** Lonca kapalıyken oluşan hook olayları diskte biriktirilir ve açılışta kayda alınır.

## İş dağılımı
- **R36** Ana agent ve alt agent'lar iki yerde bağlarıyla görünür: Oturumlar ekranının haritasında ad, durum ve son işlemle; oturum ayrıntısındaki ağaçta görev, durum ve süreyle.
- **R37** Agent'lar arasındaki bağlantılar üç türdür: DELEGATION (iş verdi), RESULT (sonuç döndü), MESSAGE (mesaj attı).
- **R38** Doğrudan ana agent'ın başlattığı alt agent ana agent'a bağlanır. Üst agent bilgisi hiç alınamıyorsa (ör. telemetri kapalı) düğüm ana agent'ın altında "üst agent bildirilmedi" diye işaretlenir. Bağ tahmin edilmez.
- **R39** Düğüm seçilince akış, onaylar ve kullanım o agent'a süzülür.

## Kullanım ve maliyet
- **R40** Token; oturum, agent, model, proje ve güne göre toplanır.
- **R41** Maliyetin kaynağı yazılır: REPORTED (agent bildirdi) ya da ESTIMATED (Lonca'nın fiyat tablosundan). Fiyatı bilinmeyen modelde yalnızca token gösterilir.
- **R42** Veri yoksa "veri yok" yazar, sıfır yazmaz. Lonca'nın kapalı kaldığı aralık ya da eşleştirilemeyen kullanım kaydı varsa toplamın yanında "eksik" yazar ve nedeni görünür.
- **R43** Tutarın API fiyatına göre hesaplandığı ve abonelik faturası olmadığı ekranda belirtilir.

## Telefon
- **R44** Telefon hizmeti varsayılan olarak kapalıdır ve yalnızca `127.0.0.1` üzerinde dinler. Dışarı açma işini Tailscale Serve yapar.
- **R45** Eşleşme QR ile yapılır. Kod tek kullanımlıktır, 5 dakika geçerlidir ve masaüstünde ayrıca onay ister.
- **R46** Telefon oturumları ve bekleyen istekleri görür, onaylar, reddeder, soruları cevaplar ya da terminale bırakır, oturumu yumuşak durdurur ve Otomatik modu kapatır. Oturuma mesaj yazma ayardan açılırsa bulunur; varsayılan kapalıdır. Kural değiştiremez, Otomatik modu açamaz, oturum başlatamaz, bağlantı kuramaz, cihaz ekleyemez, kayıt dışa aktaramaz.
- **R47** Eşleşme masaüstünden kaldırılır ve anında geçersiz olur.
- **R48** Telefon bildirimi isteğe bağlıdır. İçinde yalnızca agent ve proje adı bulunur; komut bulunmaz.
- **R49** Masaüstünde ya da telefonda verilen karar diğerinde en geç 2 saniyede görünür.

## Genel
- **R50** Arayüz Türkçe ve İngilizcedir; ilk açılışta sistem dili seçilir.
- **R51** Lonca kendi kullanım verisini toplamaz. İnternete kendiliğinden yaptığı tek istek, açılmışsa telefon bildirimidir.
- **R52** SAFE işlemde hook gecikmesi geliştirme bilgisayarında p95 150 ms'yi geçmez.

## Dayanıklılık
Bu bölümdeki kurallar plan denetiminden sonra eklendi.
- **R53** Kullanıcı bir işlemin içeriğini ya da oturumun adını temizleyebilir, kapanmış bir oturumu silebilir. Oturum açıkken de adı temizlenebilir. Temizleme, aynı işlemin istek, sonuç, cevap, onay notu ve özetlerini birlikte kapsar; zaman, tür ve karar kalır. Eski yedekler de silinip yenisi alınır. Silme işlemi kayda yazılır.
- **R54** Hook programı eksikse ya da çökerse Claude Code ve Copilot CLI işlemi engeller. Codex'in davranışı S2 denemesiyle belirlenir ve Bağlantılar ekranında yazılır.
- **R55** Bilinen bir projenin ayarı hook'ları kapatıyorsa ya da bir oturumdan telemetri gelip hook olayı gelmiyorsa Lonca bunu "korumasız" diye gösterir ve bildirim verir. **Bilinen sınır:** Lonca'nın hiç görmediği ve telemetriyi de kapatan bir proje fark edilemez.
- **R56** Lonca kaldırılırken önce tüm agent bağlantıları sökülür. Güncelleme öncesi bekleyen onaylar iptal edilir ve çalışan `lonca-hook` süreçleri kapatılır. Güncelleme bağlantıları söktüyse Lonca ilk açılışta bunu bildirir ve tek adımda yeniden bağlar.
- **R57** Kartta ve kayıtta "izin verildi", "çalıştı" ve "hata verdi" ayrı gösterilir. Agent'ın kendi yasağı, Lonca'nın izin verdiği işlemi yine durdurabilir.
- **R58** 30 gün kullanılmayan telefon eşleşmesi kendiliğinden geçersiz olur.
- **R59** Veritabanı her gün yedeklenir, son 7 yedek tutulur. Veritabanı bozulursa son sağlam yedek geri yüklenir ve kurallar `rules-snapshot.json` ile karşılaştırılıp yeni olanı kullanılır. Geri yüklemeden sonra tüm telefon eşleşmeleri geçersiz olur. Ne kaybolduğu kullanıcıya söylenir.

## Oturumlar ekranı
Bu bölümdeki kurallar tema onayından sonra eklendi.
- **R60** Masaüstünde Oturumlar ekranının Harita ve Liste görünümü vardır. İkisi de aynı oturumları, agent'ları, durumları ve bekleyen işlemleri gösterir; her iş iki görünümde de yapılabilir. Telefonda harita yoktur.
- **R61** Karar yalnızca masaüstünün Oturumlar ve telefonun Onaylar ekranında verilir; ikisinde de aynı anda tek onay kartı açıktır. Masaüstünün Onaylar ekranı listeler; "İncele" kartı Oturumlar ekranında açar.
  - Açık kart yokken süresi en az kalan işlem açılır. Kullanıcının o ekrandaki kararı kabul edilince sıradaki açılır. Yeni istek açık kartın yerini almaz.
  - Kart başka bir nedenle kapanırsa (süre doldu, başka cihazdan karar verildi, işlem iptal oldu, oturum durduruldu) yerinde kalır: karar düğmeleri kalkar ve sonuç yazar. Kullanıcı "Sıradaki"ne, "Kapat"a ya da başka bir karta basana kadar yeni kart açılmaz.
  - Karar geç kaldıysa (`ALREADY_DECIDED`) kart yerinde kalır ve işlemin gerçek sonucunu yazar, ör. "Telefondan onaylandı". Bağlantı koptuğunda da açık kart kaldırılmaz; bağlantı gelince sonucu yazılır.
  - Açılan kart görünür alanın dışındaysa ekran ona kayar.
  - Bekleyen istek sayısı masaüstünde her ekranda aynı yerde görünür; her onay, soru, plan ve form ayrı sayılır.
- **R62** Masaüstünde onay beklemeyen alt agent'lar oturum adının yanında toplanır ve tıklanınca açılır. "+N agent" bitmemiş olanları sayar; hepsi bittiyse "+N biten" yazar.
  - Onay bekleyen alt agent ile üst agent'ları her zaman görünür.
  - Karar verilen alt agent, işlemin sonucu yazılana ya da agent başka işleme geçene kadar katlanmaz.
  - Aynı agent'ın birden çok isteği varsa satırda süresi en az kalan görünür, yanında "+1 işlem" yazar; tıklanınca o işlemin kartı açılır.
- **R63** Kullanıcı görmediği bir işlemi yanlışlıkla onaylayamaz. Masaüstünde ve telefonda geçerlidir:
  - Kart yerine oturduğu andan başlayarak en az 500 milisaniye karar almaz. Windows'ta çift tıklama süresi daha uzunsa o süre kullanılır. Kart hareketsiz açılırsa süre açılışta başlar. Kural önizlemesi açılınca süre yeniden başlar.
  - Çift tıklamanın ikinci tıkı ve basılı tutulan tuşun yinelemesi karar sayılmaz.
  - Bu koruma onay veren her düğme içindir; "Kuralı ekle ve onayla" da buna girer.
  - Açık kartın düğmeleri, kullanıcının kendi eylemi (kaydırma, boyutlandırma, açma, katlama) dışında ekranda yerinden oynamaz. Üstünde satır eklenir, çıkar ya da taşınırsa görünüm kartı yerinde tutacak kadar kayar.
- **R64** Harita son 40 dakikayı gösterir. Daha önce başlayan kol sol kenarda kesilir; daha önce duran agent'ın düğümü sol kenarda durur. Ad ve durum her durumda ekranda kalır.
- **R65** Oturumun adı şu sırayla bulunur: kullanıcının agent'ta verdiği ad, kullanıcının o oturumdaki ilk görevi, proje adı ve başlama saati. Projesi bilinmeyen oturumda "Korumasız oturum, 14:20" biçimi kullanılır.
  - Metin önce maskelenir, sonra 300 karakterde kesilir. Yapıştırma etiketleri çıkarılır.
  - Zamanlanmış görev, alt agent raporu ve başka oturumun mesajı ad olmaz. Görevi kullanıcının yazdığı kesin değilse proje adı ve saat kullanılır.
  - Temizlenen ad kendiliğinden yeniden dolmaz.
- **R66** Lonca'nın süresi dolduğu ya da kapalı olduğu için agent'ın terminalde sorduğu işlem "Terminalde soruldu" diye görünür. Sayaçta ayrı yazar: "3 işlem seni bekliyor, 1 terminalde".
  - İşaret işleme bağlıdır: o işlemin sonucu gelince, agent'ın turu bitince ya da oturum kapanınca kalkar. Aynı agent'ın başka işlemi ve agent'ın kendi izin sorusu olayı kaldırmaz.
  - Terminalde verilen izin Lonca'ya bildirilmez; işlem sürerken de "Terminalde soruldu" yazar. İşlemi sormadan engelleyen izin modlarında bu durum gösterilmez.
- **R67** Karttaki açıklama cümlesi şablondan üretilir ve yalnızca işlemden kesin okunan bilgiyi söyler, ör. "3 yol silinecek: dist, .vite, node_modules/.cache". Birleşik komutta en riskli parça anlatılır ve "+2 komut daha" yazılır. Komut çözümlenemezse ya da şablon yoksa komutun kendisi yazılır.
- **R68** Uzun işlem kart içinde kayar; karar düğmeleri her zaman görünür ve "N satır daha" yazar. İşlemin sonu görülmeden onay veren hiçbir düğme çalışmaz; "Sona git" tek adımda oraya götürür. Reddet her zaman çalışır.
- **R69** Satırlar projeye göre gruplanır. Projeler ekrana ilk girdikleri sırada, oturumlar ve alt agent'lar başlama sırasında durur. Haber alınamayan, ardından korumasız oturumlar en alttadır.
  - Kapanan oturum ve biten alt agent 40 dakika sonra ekrandan çıkar; Kayıt ekranında ve oturum ayrıntısında kalır.
  - 4 saattir olay gelmeyen durmuş ya da haber alınamayan oturumlar "Daha eski (N)" altında toplanır. Korumasız, onay bekleyen ve terminalde soran oturum bu gruba girmez.

## Çalışma modu
- **R70** İki mod vardır ve bütün oturumlar için tektir. **Dikkatli** her RISKY işlemi sorar. **Otomatik** yalnızca kritik işlemi sorar. İlk kurulumda kullanıcı seçer; seçmezse Dikkatli'dir.
- **R71** Otomatik modda kritik işlem sorulur, DANGEROUS engellenir. Kalan işlemde Lonca karar bildirmez; işlem agent'ın kendi iznine kalır.
  - Lonca bu modda da kendiliğinden `allow` döndürmez. Agent kendi iznini soracaksa kart açılır (R28); kullanıcının agent'a yazdığı "sor" kuralı geçerli kalır.
  - Agent'ı her işlemi soran modda açan kullanıcı soruları görmeye devam eder. Mod penceresi hangi oturumlarda böyle olduğunu ve agent'ın kendi otomatik moduna nasıl geçileceğini yazar.
  - Moda geçmek bekleyen kartları onaylamaz. Mod değişikliği sonraki işlemden başlar ve kayda yazılır.
  - Lonca kapalıyken de seçili mod geçerlidir; sorulması gereken işlemde R26 uygulanır. Mod okunamazsa Dikkatli sayılır.
- **R72** Kritik işlemler:

| Tür | Kritik olan |
|---|---|
| Okuma | Hassas okuma |
| Silme | Her silme ve içerik boşaltma; kabuk, PowerShell ve .NET çağrıları aynı sayılır. Tek istisna: proje içinde, Git'in yok saydığı, adı açıkça yazılmış ve türetilmiş olduğu bilinen klasör (`dist`, `build`, `out`, `target`, `coverage`, `node_modules`, `.next`, `.vite`, `.cache`) ve agent'ın geçici klasörü. `.env`, veritabanı ve yükleme klasörü yok sayılsa da sorulur |
| Git | Çalışma dosyasındaki değişikliği atan her komut (`reset --hard`, `clean`, `restore`, `checkout -- <yol>`, `checkout .`, `checkout -f`, `switch --discard-changes`); `stash drop` ve `clear`; birleşmemiş dalı ve etiketi silme; gönderilmiş geçmişi yeniden yazma; uzak adres ekleme ve değiştirme. `restore --staged` ve `branch -d` kritik değildir |
| Push | Ana dala, etikete ya da bilinmeyen dala push; projede kayıtlı olmayan adrese push; her `--force` |
| Dışarıya etki | Yayımlama, dağıtım, uzak depo ya da altyapı silme, veritabanı silme (`npm publish`, `terraform destroy`, `docker system prune`, `DROP TABLE`) |
| Ağ | Veri gönderen istek; adresinde değişken, komut çıktısı ya da maskelenen bilgi bulunan istek. Yalnızca bu bilgisayara (`localhost`, `127.0.0.1`) giden istek kritik değildir |
| Yazma | Proje dışına ve korunan yollara yazma; açılışta çalışan kayıt (kayıt defterinde `Run`, zamanlanmış görev, hizmet) |
| Kod çalıştırma | Komutun içinde taşınan kod; Git'in izlemediği, son kayıttan farklı ya da bu oturumda indirilmiş betik, program ya da kaynak dosyası; projede kurulu olmayan paketi çalıştırma (`npx`, `pnpm dlx`, `uvx`); `iex`, `Start-Process`, değişkenle çağrılan program |
| Denetimi atlatma | Yeni bir agent'ı hook'suz ya da ayarı değiştirilmiş başlatma (`claude --bare`, `--settings`, `disableAllHooks`; Codex ve Copilot karşılıkları) |
| Belirsiz | Çözümlenemeyen komut, tanınmayan araç, sandbox dışı çalışma, zamanlanmış ya da uzak görev kurma |
| İzinsiz | Kullanıcının SAFE kuralı olmayan MCP aracı |
| Kullanıcı kuralı | Kullanıcının RISKY kuralına ya da kapattığı yerleşik DANGEROUS kuralına uyan işlem |

  - Hedefi, dalı ya da Git durumu öğrenilemeyen işlem kritik sayılır.
  - Paket kurma, başka dala normal push ve tanınmayan ama çözümlenen komut kritik değildir. Agent `bypassPermissions` ya da `plan` modundaysa tanınmayan komut da kritiktir; bu modlarda arkada başka denetim olmayabilir.
  - Birebir izin (R23) ve kullanıcının SAFE kuralı kritik işlemi de geçirir. DANGEROUS işlemi ikisi de geçiremez; kapatılmış DANGEROUS kuralına uyan işlemi yalnızca birebir izin geçirir (R17).
  - Liste Kurallar ekranında görünür. Bir MCP aracına ya da sunucusunun tamamına kalıcı izin yalnızca orada verilir.
  - Kart, kayıt ve komut deneme, tablonun hangi satırının eşleştiğini gösterir.
- **R73** Otomatik mod yalnızca masaüstünden açılır, telefondan kapatılabilir; kapatma bütün oturumlarda geçerlidir. Mod masaüstünde üst çubukta, telefonda Oturumlar ekranında görünür. Otomatik modda sorulmadan geçen RISKY işlemler kayıtta işaretlenir ve süzülebilir.

## Sorular ve mesajlar
- **R74** Agent'ın sorusu onayla aynı kartta cevaplanır; R22, R25, R61 ve R63 burada da geçerlidir. Lonca hiçbir modda soruyu kullanıcının yerine cevaplamaz.

| Biçim | Kartta | Cevap |
|---|---|---|
| Seçmeli soru (1–4 soru, tek ya da çok seçim) | Seçenekler, açıklamaları ve "Diğer" metni; sorular sırayla | Seçilenler agent'a döner |
| Plan | Planın tamamı; sonu görülmeden onaylanmaz (R68). Onaydan sonra agent'ın hangi izin modunda çalışacağı; bilinmiyorsa "bilinmiyor" | Onay ya da değişiklik notuyla geri gönderme |
| MCP formu | Metin, sayı, evet/hayır ve seçim alanları; zorunlu alanlar denetlenir | Gönder ya da reddet |
| Düz yazıyla soru | Agent'ın son mesajı ve yazı alanı | Mesaj olarak gider (R76) |
| MCP bağlantısı, tanınmayan biçim | Kart açılmaz | Bekletilmeden terminalde sorulur; satırda "Terminalde soruldu" yazar |

  - Plan, kart açıkken değişirse eski kart "Plan değişti" yazarak kapanır ve yeni içerikle yeni kart açılır; süre uzamaz.
- **R75** Lonca beklerken soru terminalde görünmez; terminalde "Lonca'da cevap bekliyor" yazar. "Terminalde cevapla" soruyu hemen terminale bırakır; süre dolunca da öyle olur. Aynı soru ikinci kez kart açmaz ve "Terminalde soruldu" görünür (R66). Kart başka nedenle kapanırsa yazılan taslak silinmez, kopyalanabilir.
- **R76** Kullanıcı Lonca'dan oturuma mesaj yazabilir. Boştaki oturum hemen devam eder; çalışan oturumda mesaj sıraya girer ve tur bitince iletilir. Yazarken gelen istek yazı alanının yerini almaz.
  - Oturum başına en çok bir mesaj sırada bekler; iletilene kadar düzeltilebilir ya da silinebilir. İletildikten sonra gelen düzeltme "Mesaj iletildi" sonucunu alır. Aynı mesajın yinelenen isteği ikinci kez iletilmez.
  - Lonca'dan yazılan mesaj kullanıcının yeni görevi sayılır ve R10'daki isteği kaldırır; Durdur'dan önce yazılmış mesaj, iletilmiş olsa da bunun dışındadır. Mesaj oturuma ad vermez.
  - Mesaj alamayan oturumda yazı alanı yerine nedeni yazar: kapanmış, korumasız, haber alınamıyor, agent desteklemiyor ya da oturumla mesaj bağlantısı yok (ör. yeni açılmış, kesilmiş, Lonca yeniden başlamış). İletilemeyen mesaj silinmez, nedeniyle birlikte gösterilir.
- **R77** Son mesajı soru işaretiyle biten boştaki oturum "Cevabını bekliyor", diğerleri "Yeni görev bekliyor" yazar. Bu bir tahmindir; sayaca girmez.
- **R78** Kullanıcının serbest yazdığı metin kaydedilmez: form değerleri, mesajlar ve "Diğer" cevabı. Yalnızca zaman ve biçim kaydedilir. Seçilen seçenekler maskelenerek kaydedilir ve R53 ile temizlenir.
  - Sorunun cevabı aracın girdisinde ve çıktısında geri gelir; soru aracının `answers` girdisi ve çıktısı, form doldurulan MCP çağrısının çıktısı kaydedilmez. Hangi çağrı olduğu belirsizse o sunucunun süren bütün çağrılarının çıktısı atılır.
  - Bu metinler, kullanıcının görevi ve agent'ın son mesajı Lonca kapalıyken yazılan geçici dosyaya da girmez.
  - Agent'ın son mesajı yalnızca bellekte durur. Sırada mesaj varken çıkış uyarı verir.

## Skill komutları
- **R79** Bir skill yüklenirken kendiliğinden çalışan kabuk komutu da sınıflandırılır. Agent bu anda sormaya izin vermediği için DANGEROUS ve kritik olan iki modda da engellenir; neden ve komut agent'a ve kayda yazılır. Diğerleri geçer ve kaydedilir; Dikkatli modun "her RISKY işlemi sorar" kuralının tek istisnası budur. Engellenen komut masaüstünde bildirilir; kullanıcı Kurallar ekranında izin verebilir.
