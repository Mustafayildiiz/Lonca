---
title: "API Sözleşmesi"
tags:
  - proje/lonca
  - tur/dokuman
created: 2026-12-24
updated: 2027-01-02
---

⬆️ [[Lonca]]

# API Sözleşmesi

Üç arayüz vardır: hook kanalı, masaüstü komutları ve telefon HTTP'si. Tipler Rust'ta tanımlanır, TypeScript karşılıkları ts-rs ile üretilir. Alan adları JSON'da `snake_case`, sabit değerler [[Lonca/docs/04-database-design|Veritabanı Tasarımı]] ile aynıdır.

## Hook kanalı
Adlandırılmış kanal, satır başına bir JSON. Kanal adı uygulama kimliğidir:

| Sürüm | Kanal | Telefon portu | OTLP portu |
|---|---|---|---|
| Yayın | `\\.\pipe\app.lonca.desktop` | 47600 | 47601 |
| Geliştirme | `\\.\pipe\app.lonca.desktop.dev` | 47610 | 47611 |

Hook, agent türünü tek argüman olarak alır: `lonca-hook.exe CLAUDE_CODE`. Değerler `agent_kind` ile aynıdır. Kanal yalnızca geçerli Windows kullanıcısına açıktır; hook olayı göndermeden önce kanalın sahibini doğrular.

İstek:
```json
{
  "v": 1,
  "event_id": "0197...",
  "agent_kind": "CLAUDE_CODE",
  "hook_event": "PreToolUse",
  "launch_id": null,
  "messaging": null,
  "payload": {}
}
```
`messaging`, oturumun mesaj kanalının adresini ve belirtecini taşır (`{ "socket", "token" }`); yalnızca bellekte tutulur, spool'a yazılmaz. `payload` agent'ın gönderdiği ham olaydır; çevirme `lonca-adapters` içinde yapılır.

Yanıt:
```json
{ "v": 1, "outcome": "DENIED", "reason": "Kural: ana dala force push", "stop": false }
```
- `outcome`: NO_DECISION, ALLOWED, DENIED, ASKED, ANSWERED. ANSWERED yanıtında `answer` alanı bulunur. Hook bunu agent'ın biçimine çevirir.
- `stop`: olay durdurulmuş bir agent'tan geliyorsa `true`. Oturumun isteği açıksa bütün agent'lar, kullanıcının yeni görevinden sonra yalnızca `agents.stop_requested_at` dolu olanlar durdurulmuştur (R10).
- Karar beklenirken bağlantı açık kalır. Süre dolunca çekirdek R26 yanıtını gönderir; bu EXPIRED'dır, kopma sayılmaz. Hook bağlantısı çekirdek yanıt vermeden koparsa onay CANCELLED olur.
- `v` uyuşmazsa hook yerel kurala döner ve bağlantı BROKEN görünür.

## Masaüstü komutları (Tauri)
| Komut | İş | Kurallar |
|---|---|---|
| `connections_list` | Agent durumları | R1 |
| `connection_preview` | Yazılacak farkı üret | R2 |
| `connection_install`, `connection_remove` | Bağla, kaldır | R2, R3 |
| `connection_test` | Deneme olayı | R5 |
| `sessions_list`, `session_get` | Liste, ayrıntı. Liste R69'daki kapsamı döndürür; `older_count` eskilerin sayısıdır, `older: true` ile kendileri gelir | R6, R9, R60, R65, R66, R69 |
| `session_launch` | `agent_kind`, `project_path` | R7 |
| `session_stop`, `session_stop_cancel`, `session_kill` | Yumuşak durdur, durdurmayı kaldır, zorla kapat | R10, R11 |
| `terminal_write`, `terminal_resize` | Gömülü terminal | R7 |
| `events_query` | Süzme ve sayfalama | R32 |
| `events_export` | JSONL ya da CSV | R33 |
| `event_clear`, `session_title_clear`, `session_delete` | İçeriği temizle, oturum adını temizle, oturumu sil | R53, R65 |
| `approvals_list`, `approval_get`, `approval_decide` | Kuyruk, tek kayıt, karar. `approval_decide` `save_rule: true` ile kuralı aynı işlemde ekler | R20–R24, R61, R67 |
| `question_answer` | Soru ya da form cevabı: soru sırası, seçenek sıraları, "Diğer" metni, alan değerleri | R74, R78 |
| `request_to_terminal` | İsteği terminale bırak | R75 |
| `message_send`, `message_update`, `message_cancel`, `message_resend` | Mesaj gönder; sıradakini düzelt, sil; Durdur nedeniyle bekletileni ya da iletilemeyeni yeniden gönder. Düzeltmek bekletilen mesajı göndermez. Mesaj kimliğini arayüz üretir; aynı kimlik ikinci kez iletilmez | R10, R76 |
| `work_mode_get`, `work_mode_set` | Çalışma modu | R70, R73 |
| `rules_list`, `rule_save`, `rule_delete`, `rule_test` | Kurallar | R13–R19 |
| `builtin_rule_set` | Yerleşik DANGEROUS kuralını kapat ya da aç | R17 |
| `usage_query` | Kullanım toplamı | R40–R43 |
| `phone_status`, `phone_enable`, `phone_disable` | Telefon hizmeti | R44 |
| `pairing_start`, `pairing_confirm` | Eşleşme | R45 |
| `devices_list`, `device_revoke` | Cihazlar | R47 |
| `settings_get`, `settings_set` | Ayarlar; `settings_get` Windows'un çift tıklama süresini de `double_click_ms` ile verir | R34, R50, R63 |

### Ortak alanlar
Masaüstü ve telefon aynı tipleri kullanır.

| Tip | Alanlar |
|---|---|
| Oturum | Kimlik, ad, agent'ın izin modu, mesaj alabiliyor mu ve alamıyorsa nedeni, sıradaki mesajın kimliği, durumu (sırada, Durdur nedeniyle bekliyor, iletilemedi) ve metni (yalnızca `session_get` ve `GET /sessions/{id}`; telefonda mesaj izni açıksa), agent'ın son mesajı (maskeli), agent türü, proje, durum, "terminalde soruldu", korumasız nedeni, durdurma isteği, başlama, son olay, bitiş, agent'lar, bekleyen onayların kimliği |
| Agent | Kimlik, üst agent ve bilinme durumu, tür, görev, durum, "terminalde soruldu", durdurma isteği, başlama, son olay, bitiş, son işlem |
| Onay | Kimlik, tür (`request_kind`), sorular ya da form alanları (maskeli), planda onay sonrası izin modu, oturum, agent, kaynak, `summary_key` ve `summary_params` (açıklama cümlesi, R67), maskeli işlem, iş zinciri, tetikleyen kural, kritik nedeni, `expires_at`, `on_expiry` (süre dolunca ASKED, DENIED ya da NO_DECISION), durum, karar verilen yer |

`summary_params` maskelenmiş değerler taşır. Cümle arayüz dilinde kurulur.

Masaüstü olayları: `mode:changed`, `session:changed`, `event:added`, `approval:changed`, `usage:changed`, `connection:changed`, `terminal:output`, `pairing:requested`. Tauri olay adında noktaya izin vermez; telefonun `/stream` adları noktalıdır.

## Telefon HTTP
0.3 sürümünde gelir.

Taban adres `/api/v1`. `POST /pair` dışında her istek cihaz çerezi ister. Durum değiştiren istekler `X-Lonca-Client: phone` başlığı taşır.

| Yöntem ve yol | İş |
|---|---|
| `POST /pair` | `{ code, device_name }` → 202 ve `pairing_id` |
| `GET /pair/{pairing_id}` | Masaüstü onayını bekle; onaylanınca çerez verir |
| `GET /sessions?older=` | R69'daki kapsamla oturumlar; adları, agent'ları ve `older_count` ile |
| `GET /sessions/{id}` | Ayrıntı, agent ağacı, bağlantılar |
| `GET /sessions/{id}/events?before=&limit=` | Akış; `limit` en çok 100 |
| `POST /sessions/{id}/stop` | Yumuşak durdur |
| `GET /approvals?status=PENDING` | Bekleyenler |
| `GET /approvals/{id}` | Tek onay; kapanmışsa sonucu ve karar yeriyle |
| `POST /approvals/{id}/decision` | `{ "decision": "APPROVED" \| "DENIED", "note": null }` |
| `POST /approvals/{id}/answer`, `POST /approvals/{id}/terminal` | Soruyu cevapla, terminale bırak |
| `POST /sessions/{id}/messages` | Mesaj yaz (`message_id`, `text`); ayar kapalıysa 403 |
| `PUT /sessions/{id}/messages/{message_id}`, `DELETE /sessions/{id}/messages/{message_id}` | Sıradaki mesajı düzelt, sil |
| `POST /sessions/{id}/messages/{message_id}/resend` | Bekletilen mesajı gönder |
| `GET /work-mode`, `POST /work-mode/careful` | Modu oku; Otomatik modu kapat. Açan adres yoktur |
| `GET /stream` | SSE: `mode.changed`, `session.changed`, `event.added`, `approval.changed` |
| `POST /push`, `DELETE /push` | Bildirim aboneliği |

SSE bağlantısı koparsa istemci yeniden bağlanır ve listeleri baştan okur; kaçan olay tekrar oynatılmaz. Açık kart bekleyenler listesinde yoksa kaldırılmaz; sonucu `GET /approvals/{id}` ile alınır (R61).

`GET /pair/{pairing_id}` yalnızca eşleşmeyi başlatan istemcinin aldığı geçici çerezle çalışır.

## Hatalar
```json
{ "error": { "code": "ALREADY_DECIDED", "message": "Bu işleme masaüstünden karar verildi." } }
```

| Kod | HTTP | Anlamı |
|---|---|---|
| `VALIDATION_FAILED` | 400 | Alan eksik ya da geçersiz |
| `NOT_PAIRED` | 401 | Çerez yok, geçersiz ya da kaldırılmış |
| `ORIGIN_REJECTED` | 403 | `Host`, `Origin` ya da başlık uygun değil |
| `NOT_FOUND` | 404 | Kayıt yok |
| `ALREADY_DECIDED` | 409 | Onay artık PENDING değil. Yanıt `approval` alanında kaydın son durumunu ve karar yerini taşır; süre dolmasında da bu kod döner |
| `SESSION_ENDED` | 409 | Kapanmış oturum durdurulamaz |
| `ANSWER_INVALID` | 400 | Zorunlu soru ya da alan boş, değer biçime uymuyor |
| `MESSAGE_UNAVAILABLE` | 409 | Oturum mesaj alamıyor |
| `MESSAGE_PENDING` | 409 | Oturumda zaten sırada bir mesaj var |
| `MESSAGE_DELIVERED` | 409 | Mesaj iletildi; düzeltilemez ya da silinemez |
| `PLAN_CHANGED` | 409 | Plan kart açıkken değişti; yanıt yeni kartın kimliğini taşır |
| `MESSAGES_DISABLED` | 403 | Telefondan mesaj ayarı kapalı |
| `PAIRING_INVALID` | 410 | Kod geçersiz, kullanılmış ya da süresi dolmuş |
| `RULE_LOCKED` | yalnızca masaüstü | Kilitli kural gevşetilemez ya da kapatılamaz |
| `SECRET_IN_RULE` | yalnızca masaüstü | Kural deseninde gizli bilgi var |
| `SESSION_ACTIVE` | yalnızca masaüstü | Açık oturum silinemez |
| `CLI_NOT_FOUND` | yalnızca masaüstü | Agent kurulu değil |
| `CLI_UNSUPPORTED` | yalnızca masaüstü | Sürüm en düşük sürümün altında |
| `CONFIG_CONFLICT` | yalnızca masaüstü | Ayar dosyası önizlemeden sonra değişti |
| `PORT_IN_USE` | yalnızca masaüstü | Yerel port dolu |
| `INTERNAL` | 500 | Beklenmeyen hata; ayrıntı yerel günlükte |

Mesajlar arayüz dilinde gösterilir; istemci koda göre çevirir.

## OTLP alıcısı
`POST /v1/logs` ve `POST /v1/metrics`, `127.0.0.1:47601`. JSON ve protobuf kabul edilir. `x-lonca-token` yoksa 401. Yalnızca kullanım ve üst agent için gereken alanlar okunur; geri kalanı saklanmaz.

Copilot CLI bu alıcıyı kullanmaz. Telemetrisini `telemetry\` klasöründeki JSON satırları dosyasına yazar; okuma kuralları [[Lonca/docs/03-technical-architecture|Teknik Mimari]], "Copilot CLI telemetri dosyası" bölümündedir.
