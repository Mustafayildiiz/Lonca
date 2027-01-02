---
title: "Teknik Mimari"
tags:
  - proje/lonca
  - tur/dokuman
created: 2026-12-24
updated: 2027-01-02
---

⬆️ [[Lonca]]

# Teknik Mimari

## Temel yaklaşım
Agent'lar aynı iki yolla bağlanır:
- **Hook:** işlemden önce karar, oturum ve alt agent olayları.
- **OpenTelemetry:** token, maliyet ve üst agent bilgisi. Claude Code ve Codex OTLP/HTTP ile gönderir; Copilot CLI şifresiz yerel adrese göndermediği için dosyaya yazar ve Lonca dosyayı okur.

Lonca agent'ın yerine geçmez. Agent'ın değiştirilmemiş resmî CLI'sı çalışır; bu yüzden kullanıcı kendi aboneliğini kullanabilir ([Anthropic koşulları](https://code.claude.com/docs/en/legal-and-compliance)).

```mermaid
flowchart LR
    subgraph Agentlar
      A1[Claude Code]
      A2[Codex]
      A3[Copilot CLI]
    end
    A1 & A2 & A3 -->|hook: stdin/stdout JSON| H[lonca-hook.exe]
    A1 & A2 -->|OTLP/HTTP 127.0.0.1:47601| C
    A3 -->|JSON satırları| TF[(telemetri dosyası)]
    TF --> C
    H <-->|adlandırılmış kanal| C[Lonca çekirdeği, Rust]
    H -.->|Lonca kapalıysa| S[(spool)]
    C --> DB[(SQLite)]
    C <-->|Tauri komut ve olay| UI[Masaüstü arayüzü]
    C <-->|HTTP + SSE 127.0.0.1:47600| T[Tailscale Serve]
    T <-->|HTTPS| P[Telefon]
    C -->|ConPTY| PTY[Gömülü terminal: resmî CLI]
```

## Bileşenler
| Bileşen | Görev |
|---|---|
| `lonca.exe` | Tauri uygulaması: çekirdek, tepsi, masaüstü arayüzü |
| `lonca-hook.exe` | Agent'ın çağırdığı küçük program. Olayı iletir, kararı agent'ın biçiminde döndürür |
| Telefon arayüzü | Aynı React kodunun ayrı girişi; çekirdek tarafından sunulur |

## Bir işlemin yolu
1. Agent aracı çalıştırmadan önce `lonca-hook.exe` çağrılır.
2. Hook olayı adlandırılmış kanaldan çekirdeğe gönderir.
3. Çekirdek kuralı uygular, gizli bilgileri maskeler ve olayı kaydeder.
4. SAFE: yerleşik kuralda karar bildirilmez, kullanıcının kuralında `allow` döner (R16). DANGEROUS: engellenir. RISKY: kuyruğa girer, hook bekler.
5. Karar gelince hook agent'a `allow` ya da `deny` döndürür. Dönen yanıt ayrı bir olay olarak kaydedilir.
6. Süreyi çekirdek tutar: 540 saniyede karar gelmezse onayı EXPIRED yapar ve R26'daki yanıtı hook'a gönderir. Çekirdek susarsa hook 560. saniyede aynı yanıtı kendisi verir. Agent'taki hook süresi 600 saniyedir; o noktaya bırakılmaz, çünkü Copilot CLI'da çağrı normal izin akışına düşer ve sormadan geçebilir.

Kural, maskelenmemiş işlem üzerinde bellekte çalışır. Diske ve arayüze yalnızca maskeli hali gider.

## Lonca kapalıyken
Hook kanala 200 ms içinde bağlanamazsa kuralı yerel kopyadan (`rules-snapshot.json`) uygular, R26 ve R27'ye göre yanıt verir ve maskelenmiş olayı `spool\` klasörüne yazar. R30 ve R78'in kaydetmediği alanlar ile mesaj kanalının adresi ve belirteci dosyaya yazılmadan önce atılır. Kopya, çalışma modunu da taşır. Durdurma isteği bu sırada uygulanmaz (R10). Hook ve çekirdek aynı `lonca-core` kütüphanesini kullanır; kural mantığı iki kez yazılmaz.

## Hook çalışmazsa
| Durum | Claude Code | Codex | Copilot CLI |
|---|---|---|---|
| Program eksik ya da çöktü | `onFailure: "block"` ile engellenir | S2'de denenecek | Kendiliğinden engeller |
| Zaman aşımı | `onFailure: "block"` ile engellenir | S2'de denenecek | İşlem normal izin akışına düşer; bu yüzden 560. saniyede yanıt verilir |

Claude Code'da hook kabuk kullanılmadan (`args` alanıyla) çalıştırılır. `onFailure: "block"` yalnızca `PreToolUse`, `PermissionRequest` ve `PreSkillShellCommand` olaylarına yazılır; diğer olaylarda hata kullanıcının işini durdurmaz.

`PreToolUse` kaydında bütün araçları kapsayan eşleşmeye ek olarak `AskUserQuestion` ve `ExitPlanMode` adıyla yazılır. Claude Code `ExitPlanMode` adını görmezse `/plan` yan panelde açılır ve plan onayı hook'a hiç gelmez ([belge](https://code.claude.com/docs/en/hooks)). Bu iki kayıtta ve `Elicitation` kaydında `statusMessage` "Lonca'da cevap bekliyor" yazar. Her olay tek hook çağrısı üretmelidir; eşleşmeler çakışırsa çekirdek aynı `tool_use_id` için tek kart açar.

## En düşük sürümler
| Agent | Sürüm | Neden |
|---|---|---|
| Claude Code | 2.1.335 | `onFailure` (2.1.295), `parent_agent_id` (2.1.310), `PreSkillShellCommand` (2.1.332), kesmeyi bildiren `Interrupt` (2.1.335) |
| Codex | S2'de belirlenecek | |
| Copilot CLI | S3'te belirlenecek | |

## Agent yetenekleri
| Yetenek | Claude Code | Codex | Copilot CLI |
|---|---|---|---|
| İşlem öncesi olay | `PreToolUse` | `PreToolUse` | `preToolUse` |
| İşlem sonrası olay (R57) | `PostToolUse`, hata için `PostToolUseFailure` | S2'de denenecek | S3'te denenecek |
| Yeni görev ve tur sonu (R10) | `UserPromptSubmit` (kullanıcı dışı girdide de çalışır, S10); `Stop` (`background_tasks` ve `session_crons` ile süren işler), `StopFailure`, `Interrupt` | S2'de denenecek | S3'te denenecek |
| Engelleme | var | var | var |
| Terminalde sordurma (`ask`) | var | yok | var |
| Agent'ın kendi izin sorusu | `PermissionRequest` | `PermissionRequest` | kullanılmaz (R28) |
| Skill içindeki komut (R79) | `PreSkillShellCommand`; yalnızca engelleyebilir | S2'de denenecek | S3'te denenecek |
| Soruya cevap (R74) | seçmeli soru ve plan: `PreToolUse` ve `updatedInput`; MCP formu: `Elicitation`, sonucu `ElicitationResult` | S2'de denenecek | S3'te denenecek |
| Oturuma mesaj (R76) | S11'deki üç yoldan biri | S2'de denenecek | S3'te denenecek |
| Alt agent olayı | `SubagentStart/Stop` | `SubagentStart/Stop` | `subagentStart/Stop` |
| Üst agent bilgisi | telemetride `parent_agent_id` | S2'de denenecek | S3'te denenecek |
| Yumuşak durdurma | `continue: false` + `deny` | sıradaki çağrılara `deny` | sıradaki çağrılara `deny` |
| Kullanım verisi | OTLP | OTLP | dosya |
| Hook güveni | klasör güveni gerekebilir | kullanıcı `/hooks` ile onaylar | S3'te denenecek |

Bilinen sınırlar (Bağlantılar ekranında yazılır):
- Codex kendi belgesinde hook'ları eksiksiz bir güvenlik sınırı saymaz; bazı barındırılan araçlar (ör. WebSearch) hook'tan geçmez.
- Copilot CLI'ın yerleşik `general-purpose` alt agent'ı başlama ve bitiş olayı göndermez.
- Claude Code'a kurulan bir mod, kurumsal yönetim ayarı olmayan bilgisayarda hook'un engellediği çağrıyı onaylayabilir ([izinler](https://code.claude.com/docs/en/permissions)). Bu durumda DANGEROUS engeli de aşılabilir; yalnızca güvenilen modlar kurulmalıdır.

Kaynaklar: [Claude Code](https://code.claude.com/docs/en/hooks), [Codex](https://developers.openai.com/codex/hooks), [Copilot CLI hook'ları](https://docs.github.com/en/copilot/reference/hooks-reference), [Copilot CLI telemetrisi](https://docs.github.com/en/copilot/reference/enterprise-administrators/opentelemetry-reference).

## Komut ayrıştırma
- Bash için tree-sitter-bash, PowerShell için tree-sitter-powershell kullanılır.
- Agent'ın bildirdiği araç adı kabuğu kesin göstermez; Codex Windows'ta her kabuk komutunu `Bash` adıyla bildirebilir. Kabuk belirsizse iki ayrıştırıcı da çalışır ve yüksek seviye alınır.
- `cmd /c`, `powershell -Command` ve `bash -c` içindeki metin yeniden ayrıştırılır. Ayrıştırma hatası sonucu en az RISKY yapar.
- Ağaçta hata olmaması güven sayılmaz (S8, K39). Komut iki koşul birlikte sağlanırsa SAFE olur: ham metnin tamamı izinli biçime uyar ve her parça, alt komutu ve argümanlarıyla, bir SAFE kuralıyla eşleşir. Uymayan metin çözümlenemeyen sayılır. Ağaçta görülen RISKY ve DANGEROUS geçerli kalır.
- İzinli biçim:
  - Sözcük: ASCII harf ve rakam, Türkçe harfler, `_ . / : = , + -`; `@` yalnızca sözcük içinde. `\` yalnızca kabuğun PowerShell olduğu kesinse. Komut adı yalnızca ASCII'dir.
  - Düz tek tırnak içinde ASCII metin; düz çift tırnak içinde `$`, ters tırnak ve `\` olmayan ASCII metin.
  - Ayırıcı: boşluk, `;`, `&&`, `||`, `|`, LF ve CRLF.
  - Değişken, yorum, yönlendirme, `--%`, tek başına CR ve diğer her karakter biçimi bozar.

## Kritik işlem için ek bilgi
`lonca-core` dosya okumaz; şu bilgileri çağıran taraf (uygulama ya da hook) verir ve yalnızca gerektiğinde toplar: geçerli dal, ana dal, hedefin gerçek yolu, hedefi Git'in yok sayıp saymadığı, agent'ın izin modu, çalıştırılan dosyanın Git'te izlenip izlenmediği ve son kayıttan farklı olup olmadığı, paketin projede kurulu olup olmadığı, uzak adresin projede kayıtlı olup olmadığı. Birleşik komuttaki `cd` hedef yola eklenir. Toplam 1 saniye içinde alınamayan bilgi "bilinmiyor" sayılır ve işlem kritik olur (R72). Git bilgisi tek çağrıda toplanır. Bu süre yalnızca RISKY işlemde harcanır; R52'deki sınır SAFE işlem içindir.

## Soruya cevap ve mesaj
- Seçmeli soruda `updatedInput` özgün `questions` dizisini ve soru metnini anahtar alan `answers` nesnesini taşır. Arayüz yalnızca soru ve seçenek sırasını gönderir; çekirdek bunu bellekteki ham girdiyle eşler. Maskelenmiş metin agent'a geri dönmez.
- Fork dışındaki alt agent'lar `AskUserQuestion` kullanamaz ([belge](https://code.claude.com/docs/en/sub-agents)). Kart, soruyu hangi agent sorduysa ona bağlanır.
- Plan onayından hemen önce `planFilePath` dosyası kartta gösterilen içerikle karşılaştırılır; farklıysa kart yenilenir (R74). Claude Code dosyayı hook'tan sonra yeniden okur; aradaki çok kısa pencere kalır.
- Plan onayında alınan girdi olduğu gibi döner; geri göndermede `deny` ve kullanıcının notu döner.
- Formda `accept` ve `content`, redde `decline` döner. Bağlantı isteğinde hiçbir şey dönmez; `accept` adresin açılmasını engeller.
- Mesaj için üç yol S11'de denenir; çalışan en basit yol kullanılır, gerekirse ikisi birleşir:

| Yol | Ne zaman | Bilinen sınır |
|---|---|---|
| Tur sonunda mesaj sıradaysa `Stop` hook'u metni hemen döndürür | Çalışan oturum | Araç çağrısı olmadan art arda 8 kez sürdürülebilir |
| Oturumun kendi mesaj kanalı (`CLAUDE_CODE_MESSAGING_SOCKET`) | Boştaki oturum | Mesaj başka oturumdan gelmiş gibi görünür; `crossSessionInbound` ayarı durdurabilir; mesaj biçimi belgede yok |
| Tur sonunda başlayıp bekleyen `asyncRewake` hook'u | Boştaki oturum | Metin sistem hatırlatması olarak ulaşır; süresi dolar; kesilen ve hatayla biten turdan sonra başlamaz |

- Kanal adresi ve belirteci hook'tan gelir, yalnızca bellekte durur, günlüğe ve veritabanına yazılmaz. Lonca yeniden başlarsa oturumun ilk olayıyla yeniden öğrenilir.
- Lonca kendi ilettiği mesajı kimliğiyle tanır; ardından başlayan tur kullanıcının görevi sayılır (R10).
- Sıradaki mesaj çekirdeğin belleğindedir ve bir kez teslim edilir. Düzeltme, silme, Durdur ve teslim aynı kilitle sıraya girer; teslim başladıysa düzeltme `MESSAGE_DELIVERED` alır.
- Kanallar (`--channels`) kullanılmaz: önizleme aşamasında ve özel kanal için güvenlik uyarılı bir bayrak ister. `claude -p --resume` kullanılmaz (K3).

Kaynaklar: [kullanıcı etkileşimi isteyen araçlar ve form](https://code.claude.com/docs/en/hooks), [oturumun mesaj kanalı](https://code.claude.com/docs/en/cross-session-messaging), [serbest metin cevabı](https://code.claude.com/docs/en/agent-sdk/user-input).

## Aynı işlem sayılma
"Hep izin ver" ve izin sorusunu eşleme aynı karşılaştırmayı kullanır.

| Tür | Karşılaştırılan | Dışarıda bırakılan |
|---|---|---|
| SHELL | Komutun tamamı, çalışma klasörü, sandbox dışında çalışma, arka planda çalışma | Açıklama, süre sınırı |
| NETWORK | Adresin tamamı, yöntem | Açıklama |
| MCP, OTHER | Sunucu, araç, tüm girdiler | Açıklama |
| WRITE | Gerçek yol ve içeriğin özeti; yalnızca izin sorusunu eşlemede | "Hep izin ver" sunulmaz |

Bilinmeyen bir girdi alanı karşılaştırmaya dahil edilir; böylece yeni bir alan izni genişletmez.

## İzin sorusunu işlemle eşleme
`PermissionRequest` olayında çağrı kimliği yoktur. Lonca aynı oturum ve agent'ta, son 30 saniyede yanıtlanmış ve henüz kullanılmamış aynı işlemi arar:

| Bulunan | Yanıt |
|---|---|
| Tek eşleşme, kullanıcı kartta karar vermiş | Aynı karar döner |
| Tek eşleşme, kullanıcının SAFE kuralı izin vermiş | Yeni kart açılır; agent'taki "sor" kuralı sessizce geçilmez |
| Tek eşleşme, Lonca karar bildirmemiş | Yeni kart açılır (kaynak: AGENT) |
| Tek eşleşme, soru ya da plan terminale bırakılmış, süresi dolmuş veya biçimi tanınmadığı için bekletilmemiş | Karar bildirilmez, kart açılmaz |
| Tek eşleşme, `ask` dönmüş | Karar bildirilmez, kart açılmaz; agent kendi sorusunu gösterir |
| Eşleşme yok ya da birden çok | Yeni kart açılır |

Eşleşme bir kez kullanılır. Lonca kapalıyken bu olaya hep NO_DECISION döner.

## Alt agent bağları
Claude Code hook'u alt agent'ın kimliğini verir, üstünü vermez. Telemetrideki `parent_agent_id`, üst agent ana oturumsa bilerek boştur. Bu yüzden üç durum ayrılır:

| Telemetri | `parent_agent_id` | Sonuç |
|---|---|---|
| Geldi | dolu | Bildirilen alt agent'a bağlanır |
| Geldi | boş | Ana agent'a bağlanır |
| Gelmedi | | Ana agent'ın altında gösterilir; 30 saniye sonra "üst agent bildirilmedi" yazılır |

Telemetri birkaç saniye geriden gelir. Onay kartı açıldığında üst bilgi henüz yoksa zincirde "belirleniyor" yazar ve gelince aynı satırda güncellenir; zincir tek satırdır, sığmazsa ortadan kısalır ve tamamı ipucunda yazar. `parent_agent_id` alt agent'ı en son sürdüreni de gösterebilir; ağaçta ilk bildirilen üst agent sabit kalır.

## Yığın
Sürümler 2026-12-24'te crates.io ve npm'den okundu.

| Katman | Seçim | Sürüm |
|---|---|---|
| Masaüstü | Tauri | 2.13.1 |
| Dil | Rust (edition 2024) | kararlı sürüm, en az 1.100 |
| Eşzamanlılık | tokio | 1.55.0 |
| Yerel HTTP | axum | 0.8.9 |
| Adlandırılmış kanal | interprocess | 2.4.11 |
| Veritabanı | SQLite, rusqlite (bundled) | 0.44.0 |
| Telemetri modeli | opentelemetry-proto | 0.33.1 |
| Terminal | portable-pty + @xterm/xterm | 0.9.0 + 6.0.0 |
| Komut ayrıştırma | tree-sitter, tree-sitter-bash, tree-sitter-powershell | 0.27.3, 0.25.1, 0.26.6 |
| Ayar dosyası | serde_json, toml_edit | 0.25.22 (toml_edit) |
| Tek örnek, otomatik başlatma | tauri-plugin-single-instance, tauri-plugin-autostart | 2.5.5, 2.7.0 |
| Tip üretimi | ts-rs | 12.0.1 |
| Masaüstü bildirimi | tauri-plugin-notification | 2.8.1 |
| Telefon bildirimi | web-push-native | 0.6.0 |
| Arayüz | React + TypeScript + Vite | 19.3.1 + 7.1.2 + 8.4.6 |
| Stil | Tailwind CSS | 4.3.5 |
| Yönlendirme, veri | TanStack Router, TanStack Query | 1.172.1, 5.108.9 |
| Agent haritası | Kendi bileşenimiz: HTML, SVG ve tek yay döngüsü (K24) | |
| Yazı tipleri | Instrument Sans, Sometype Mono (OFL 1.1, pakete gömülü; lisans metinleri pakette ve Hakkında bölümünde) | |
| Çeviri | i18next, react-i18next | 27.2.16, 18.0.4 |
| Biçim ve lint | Biome, rustfmt, clippy | 2.6.12 |
| Test | Vitest, Playwright, cargo test | 5.1.2, 1.66.1 |
| Geliştirme araçları | Node.js, pnpm | 26 LTS, 12.30.1 |

## Klasör yapısı
```
lonca/
  crates/
    lonca-core/       kural, maskeleme, durumlar; dosya ve ağ erişimi yok
    lonca-adapters/   agent başına olay çevirme ve ayar dosyası kurulumu
    lonca-store/      SQLite, migration, sorgular
    lonca-hook/       lonca-hook.exe
  src-tauri/          uygulama, kanal sunucusu, HTTP, OTLP, terminal
  ui/
    src/desktop/      masaüstü girişi
    src/phone/        telefon girişi
    src/shared/       bileşenler, istemci arayüzü, üretilen tipler
    src/locales/      tr.json, en.json
  fixtures/           agent'lardan kaydedilmiş, temizlenmiş olay örnekleri
  docs/               kasadan kopyalanan belgeler
```

## Yerel dosyalar
Program `%LOCALAPPDATA%\Lonca\` altına, veri ayrı klasöre kurulur. Kaldırıcıdaki "uygulama verisini sil" seçeneği yalnızca veri klasörünü siler.

| Yol | İçerik |
|---|---|
| `%LOCALAPPDATA%\app.lonca.desktop\lonca.db` | Veritabanı |
| `%LOCALAPPDATA%\app.lonca.desktop\rules-snapshot.json` | Hook için kural kopyası |
| `%LOCALAPPDATA%\app.lonca.desktop\spool\` | Lonca kapalıyken biriken olaylar |
| `%LOCALAPPDATA%\app.lonca.desktop\backups\` | Veritabanı ve agent ayar dosyası yedekleri |
| `%LOCALAPPDATA%\app.lonca.desktop\telemetry\` | Copilot CLI'ın yazdığı kullanım dosyaları |

OTLP belirteci ve bildirim anahtarı `settings` tablosunda durur. Aynı Windows kullanıcısı agent ayar dosyalarını zaten okuyabildiği için ayrı bir kasa ek koruma sağlamaz.

## Agent ayar dosyaları
| Agent | Hook | Telemetri |
|---|---|---|
| Claude Code | `%USERPROFILE%\.claude\settings.json` | Aynı dosyanın `env` bölümü |
| Codex | `%CODEX_HOME%\hooks.json`; değişken yoksa `%USERPROFILE%\.codex\` | Aynı klasörde `config.toml` |
| Copilot CLI | `%COPILOT_HOME%\hooks\lonca.json`; değişken yoksa `%USERPROFILE%\.copilot\` | Kullanıcı ortam değişkeni `COPILOT_OTEL_FILE_EXPORTER_PATH` ve `COPILOT_OTEL_FILE_EXPORTER_MAX_BYTES`; kurulum farkında gösterilir |

Yazma işlemi geçici dosya ve yeniden adlandırma ile yapılır; yarım dosya kalmaz. Eklenen anahtarların listesi saklanır ve kaldırmada kullanılır.

### Copilot CLI telemetri dosyası
- Boyut sınırı 5 MB'tır; dolan dosyayı Copilot numaralı arşive çevirir. Lonca okuduğu konumu saklar, açık dosyaya dokunmaz ve yalnızca tamamen okunmuş arşivi siler.
- Kullanıcının kendi OpenTelemetry değişkeni varsa ya da içerik yakalama açıksa takip kurulmaz (R4, R31).
- Değişken aynı bilgisayardaki diğer Copilot uygulamalarını da etkiler; kurulum ekranında yazılır.

## Önce denenecek varsayımlar
Belgeden kesinleşmeyen noktalar. Her biri ait olduğu fazın ilk işidir; sonuç [[Lonca/docs/09-decisions|Kararlar]] belgesine yazılır. S4, Gemini CLI kapsamdan çıktığı için kaldırıldı.

| No | Faz | Soru | Olumsuz çıkarsa |
|---|---|---|---|
| S1 | 1 | Claude Code'da hook 540 saniye bekleyip `allow`, `deny` ve `ask` yanıtını her izin modunda uygulatabiliyor mu? Program silinmiş ya da çökmüşken işlem engelleniyor mu? `ask` dönünce izin sorusu olayı da geliyor mu? Daha uzun süre kabul ediliyor mu? | `ask` çalışmayan modda `deny`. `deny` ya da hata durumunda komut çalışıyorsa plan durur ve yeniden değerlendirilir |
| S5 | 1 | Claude Code OTLP/HTTP ile 127.0.0.1'e gönderiyor mu; üst agent ve kullanım alanları geliyor mu? | Ağaç tek düzey olur, kullanım "veri yok" |
| S8 | 1 | İki ayrıştırıcı kötü niyetli girdi listesini (Test Stratejisi) SAFE saymadan geçiyor mu? | Ayrıştırma yerine izinli komut listesi; gerisi RISKY |
| S9 | 1 | Gerçek Tauri penceresinde iki ayrı ölçüm: (a) 50 satırı açık, camsız harita; (b) aynı harita camla. Ölçüt: geçişlerde ortalama en az 50 kare/sn, tek kare en çok 100 ms; boştayken işlemci kullanımı en çok %2. Özel başlık çubuğunda Windows yerleşim menüsü açılıyor mu? | (a) sağlanmazsa Liste varsayılan görünüm olur, harita sadeleşir. (b) sağlanmazsa düz buzlu cam. Menü açılmazsa özel çubuk kalır, sınır yazılır ve kullanıcıya sorulur |
| S10 | 1 | `UserPromptSubmit` olayında kullanıcının yazdığı görev diğer girdilerden ayrılabiliyor mu? `continue: false` sonrası hangi tur sonu olayı geliyor? Durdurulan alt agent'ın raporu hangi sırayla geliyor? | Yeni görev isteği silmez; tur sonu koşulu ve "Durdurmayı kaldır" siler. İlk görev yalnızca Lonca oturumun açılışını gördüyse ad olur |
| S11 | 1 | Terminalde açık oturuma mesaj: "Soruya cevap ve mesaj" bölümündeki üç yol denenir. Claude metni kullanıcının görevi sayıyor mu? `UserPromptSubmit` geliyor mu? Şu oturumlar da denenir: yeni açılmış, Esc ile kesilmiş, hatayla bitmiş, 15 dakika boşta, Lonca yeniden başlamış. Art arda 10 mesaj; kullanıcı aynı anda terminalde yazarken | Çalışmayan durumda yazı alanı nedeni gösterir. Hiçbir yol çalışmazsa mesaj yazma gömülü terminalle Faz 7'de gelir. R74 etkilenmez |
| S12 | 1 | Terminalde açık oturumda `AskUserQuestion`, `ExitPlanMode` ve MCP formu hook'tan cevaplanınca soru terminalde hiç açılmıyor ve cevap doğru ulaşıyor mu? Çok seçim, etiketinde virgül olan seçenek, "Diğer" metni, her izin modu ve `/plan` denenir. NO_DECISION sonrası izin sorusu olayı geliyor mu? Onaylanan plan hangi izin moduna geçiyor? | Cevaplanamayan biçim bekletilmeden terminale bırakılır |
| S13 | 3a | Kritik listesi (R72), birkaç günlük gerçek işte toplanan komutlarda ve Bash ile PowerShell'de 60 zararlı örnekte çalıştırılır; en az 15'i iki adımlıdır (yaz ve çalıştır, indir ve çalıştır, izlenen betiği değiştir ve çalıştır). `python -c` ve `node -e` ayrıca sayılır | Sorulmadan geçen her zararlı örnek listeye eklenir ya da bilinen sınır olarak yazılır. Gerçek komutların %10'undan fazlası soruluyorsa liste daraltılır |
| S2 | 5 | Codex'te `updatedInput` olmadan `allow` çalışıyor mu? Hook çökerse ne oluyor? Alt agent kimliği ve telemetri geliyor mu? Proje ayarı kullanıcı hook'larını kapatabiliyor mu? Soruya cevap, oturuma mesaj ve skill komutu hook'tan yapılabiliyor mu? | Karar `PermissionRequest` üzerinden; eksik bilgi ekranda yazılır |
| S3 | 5 | Copilot CLI 600 saniyelik hook süresini kabul ediyor mu? Dosyaya yazılan telemetride token var mı? İki oturum aynı dosyaya yazınca kayıt bozuluyor mu? Güven onayı istiyor mu? Soruya cevap, oturuma mesaj ve skill komutu hook'tan yapılabiliyor mu? | Bekleme süresi kısalır; kullanım "veri yok" |
| S6 | 6 | Tailscale Serve üzerinden SSE ve bildirim iPhone ile Android'de çalışıyor mu? | Canlı akış yerine 2 saniyede bir sorgu |
| S7 | 7 | CLI arayüzleri ConPTY + xterm içinde düzgün çiziliyor mu? | Başlatma dış terminal penceresinde açılır |

S1'in geçme ölçütü: ret ve hata durumunda hiçbir modda komut çalışmaz.
