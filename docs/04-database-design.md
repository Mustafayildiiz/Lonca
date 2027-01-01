---
title: "Veritabanı Tasarımı"
tags:
  - proje/lonca
  - tur/dokuman
created: 2026-12-24
updated: 2026-12-31
---

⬆️ [[Lonca]]

# Veritabanı Tasarımı

SQLite, WAL modu, `foreign_keys = ON`, `secure_delete = ON`; FTS5 dizininde de `secure-delete` açık. Kimlikler UUIDv7 metin, zamanlar UTC milisaniye tamsayı. Şema sürümü `PRAGMA user_version` ile izlenir; migration'lar uygulama açılışında çalışır ve öncesinde `VACUUM INTO` ile yedek alınır.

## Sabit değerler
| Ad | Değerler |
|---|---|
| `agent_kind` | CLAUDE_CODE, CODEX, COPILOT |
| `connection_status` | NOT_INSTALLED, UNSUPPORTED_VERSION, NOT_CONNECTED, NEEDS_TRUST, CONNECTED, BROKEN |
| `session_origin` | EXTERNAL (terminal), EMBEDDED (Lonca) |
| `session_status` | RUNNING, WAITING_APPROVAL, IDLE, LOST, ENDED |
| `agent_status` | RUNNING, DONE, FAILED, STOPPED |
| `title_source` | USER_TITLE (kullanıcının verdiği ad), FIRST_PROMPT (ilk görev) |
| `tool_kind` | READ, WRITE, SHELL, NETWORK, MCP, AGENT, OTHER |
| `risk_level` | SAFE, RISKY, DANGEROUS |
| `approval_source` | RULE, AGENT |
| `approval_status` | PENDING, APPROVED, DENIED, ANSWERED, EXPIRED, CANCELLED, TERMINAL (kullanıcı terminale bıraktı) |
| `request_kind` | APPROVAL, QUESTION, PLAN, FORM |
| `work_mode` | CAREFUL, AUTO |
| `decision_basis` | RULE, USER, AUTO (Otomatik modda sorulmadı), EXPIRY |
| `decided_via` | DESKTOP, PHONE, STOP (oturum durduruldu) |
| `outcome` | NO_DECISION, ALLOWED, DENIED, ASKED, ANSWERED |
| `link_type` | DELEGATION, RESULT, MESSAGE |
| `cost_source` | REPORTED, ESTIMATED |
| `rule_scope` | BUILTIN, GLOBAL, PROJECT |
| `rule_match` | EXACT (birebir aynı işlem), PREFIX (komut öneki), PATH (yol deseni), TOOL (araç adı ya da MCP sunucusu) |

## Oturum durumu
```mermaid
stateDiagram-v2
    [*] --> IDLE: oturum açıldı
    IDLE --> RUNNING: yeni tur başladı (görev, alt agent raporu, zamanlanmış görev)
    IDLE --> WAITING_APPROVAL: arka plandaki alt agent onay istedi
    RUNNING --> WAITING_APPROVAL: onay kuyruğa girdi
    WAITING_APPROVAL --> RUNNING: bekleyen onay kalmadı
    RUNNING --> IDLE: tur bitti
    RUNNING --> LOST: 30 dakika olay yok
    IDLE --> LOST: 24 saat olay yok
    LOST --> RUNNING: işlem olayı geldi
    LOST --> IDLE: tur bitti olayı geldi
    LOST --> WAITING_APPROVAL: onay kuyruğa girdi
    LOST --> ENDED: 7 gün olay yok
    IDLE --> ENDED: oturum kapandı
    RUNNING --> ENDED: oturum kapandı
    WAITING_APPROVAL --> ENDED: oturum kapandı
    LOST --> ENDED: oturum kapandı
    ENDED --> IDLE: oturum sürdürüldü
    ENDED --> RUNNING: açık kalan terminalde yeni görev verildi
```

- Bekleyen son onay kapandığında ana agent'ın turu bitmişse oturum RUNNING yerine IDLE olur.
- WAITING_APPROVAL kendi süresiyle biter; LOST olmaz.
- Turun bittiği; bitiş, API hatası ya da kullanıcı kesmesi olaylarından biriyle anlaşılır (Claude Code: `Stop`, `StopFailure`, `Interrupt`).
- Lonca bir oturumu ilk kez ortasında görürse kayıt gelen olaya uygun durumla açılır.

## Alt agent durumu
| Olay | Sonuç |
|---|---|
| Başlama olayı | RUNNING. Aynı `external_id` yeniden başlarsa aynı satır kullanılır, `ended_at` boşaltılır, `started_at` değişmez |
| Bitiş olayı | DONE. Alt agent'ı başlatan çağrı `tool.failed` ile döndüyse FAILED; bitiş olayı hata bilgisi taşımaz |
| Başlaması ve hiçbir işlemi görülmemiş agent'ın bitişi | Atılır; Claude Code'un iç agent'ları da bitiş olayı gönderir |
| Oturum ENDED oldu | Çalışan alt agent'lar STOPPED olur |

- 30 dakika olayı gelmeyen RUNNING alt agent, durumu değişmeden "Haber alınamıyor" görünür. R10'da çalışıyor sayılır; Claude Code tur sonunda süren işleri bildirirse o liste geçerlidir.
- Ana agent'ın görünümü `agents.status` değil `sessions.status` alanından gelir.
- "Terminalde soruldu" (R66) saklanmaz, işlemden türetilir: yanıtı ASKED olan ya da TERMINAL veya EXPIRED ile kapanan soru ve plan için `tool.finished` ya da `tool.failed` yok, agent'ın turu ve oturum bitmemiş. Formda ve bağlantı isteğinde çağrı kimliği yoktur; `question.left` olayıyla başlar, form sonucu olayı ya da agent'ın tur sonuyla biter. Bağlantı isteğinde yalnızca alan adı yazılır. Süresi dolan AGENT kaynaklı onayda 03'teki eşleşen işlem kullanılır; eşleşme yoksa agent'ın turu bitene kadar sürer. LOST görünümünden önce gelir.

## Onay durumu
```mermaid
stateDiagram-v2
    [*] --> PENDING
    PENDING --> APPROVED: onaylandı
    PENDING --> DENIED: reddedildi
    PENDING --> ANSWERED: soru ya da form cevaplandı
    PENDING --> TERMINAL: terminale bırakıldı
    PENDING --> EXPIRED: çekirdek 540 saniyeyi doldurdu
    PENDING --> CANCELLED: agent kapandı, Lonca kapandı ya da güncellendi, plan değişti
```

Karar tek bir koşullu güncellemeyle yazılır: `UPDATE approvals SET ... WHERE id = ? AND status = 'PENDING' AND expires_at > ?`. Son koşul, uykudan dönen bilgisayarda süresi geçmiş kartın onaylanmasını önler. Etkilenen satır yoksa `ALREADY_DECIDED` döner.

Süre dolması da aynı koşullu güncellemeyle yazılır. Böylece son anda verilen onay ile süre dolması yarışırsa yalnızca biri kazanır ve hook'a kazanan yanıt gider. Durdurma isteği bekleyen onayları DENIED yapar ve `decided_via` alanına STOP yazar.

"Hep izin ver" ile gelen kararda kural aynı veritabanı işleminde eklenir; güncelleme satır etkilemezse kural da yazılmaz.

## Tablolar
### `projects`
| Alan | Tür | Not |
|---|---|---|
| id | TEXT PK | |
| root_path | TEXT UNIQUE | Ortak Git klasörü; aynı deponun worktree'leri tek proje sayılır. Git yoksa çalışma klasörü. Büyük/küçük harf farkı tekleştirilir |
| name | TEXT | Klasör adı |
| created_at | INTEGER | |

### `connections`
| Alan | Tür | Not |
|---|---|---|
| agent_kind | TEXT PK | |
| status | TEXT | `connection_status` |
| cli_version | TEXT NULL | |
| usage_enabled | INTEGER | R4 |
| installed_keys | TEXT NULL | Lonca'nın eklediği ayar anahtarları (JSON); kaldırmada kullanılır |
| last_test_at | INTEGER NULL | |
| last_error | TEXT NULL | |

### `sessions`
| Alan | Tür | Not |
|---|---|---|
| id | TEXT PK | |
| agent_kind | TEXT | |
| external_id | TEXT | Agent'ın oturum kimliği; `(agent_kind, external_id)` UNIQUE |
| project_id | TEXT FK NULL | Yalnızca telemetriyle görülen korumasız oturumda boş |
| origin | TEXT | `session_origin` |
| launch_id | TEXT NULL | Gömülü terminali hook olayıyla eşler |
| status | TEXT | |
| permission_mode | TEXT NULL | Agent'ın bildirdiği mod |
| stop_requested_at | INTEGER NULL | R10; silinme koşulları R10'dadır |
| title_masked | TEXT NULL | R65; maskeli, en çok 300 karakter. Boşsa proje adı ve saat gösterilir |
| title_source | TEXT NULL | `title_source` |
| title_cleared_at | INTEGER NULL | Doluysa ad yeniden yazılmaz |
| unprotected_reason | TEXT NULL | Doluysa oturum "korumasız" görünür (R55) |
| started_at, last_event_at | INTEGER | |
| ended_at | INTEGER NULL | |

### `agents`
| Alan | Tür | Not |
|---|---|---|
| id | TEXT PK | |
| session_id | TEXT FK | |
| external_id | TEXT NULL | Ana agent'ta boş |
| parent_id | TEXT FK NULL | Ana agent'ta boş |
| parent_known | INTEGER NULL | Boş: henüz belli değil. 1: biliniyor. 0: bildirilmedi (R38) |
| name | TEXT | Agent türü |
| task | TEXT NULL | Alt agent'a verilen işin maskeli özeti, en çok 300 karakter. Ana agent'ta boş; onun görevi `sessions.title_masked` alanıdır |
| origin_tool_use_id | TEXT NULL | Alt agent'ı başlatan çağrı; içerik temizlemede kullanılır |
| stop_requested_at | INTEGER NULL | R10; durdurma anında çalışan alt agent'a yazılır, bitince silinir |
| status | TEXT | `agent_status` |
| started_at | INTEGER | |
| ended_at | INTEGER NULL | |

### `events`
Yalnızca ekleme yapılır; tek istisna R53'teki içerik temizlemedir. İşlem isteği `tool.requested`, agent'a dönen yanıt `decision.returned`, işlemin çalıştığı bilgisi `tool.finished` ya da hata verdiyse `tool.failed` olayıdır. "Çalıştı" bilgisi (R57) yalnızca bu iki olaydan biri geldiyse gösterilir.

| Alan | Tür | Not |
|---|---|---|
| id | TEXT PK | Hook üretir; yinelenen kaydı önler |
| session_id, agent_id | TEXT FK NULL | Genel olaylarda (ör. oturum silindi) boş |
| type | TEXT | Ör. `turn.started`, `tool.requested`, `decision.returned`, `tool.finished`, `tool.failed`, `session.started`, `turn.ended`, `mode.changed`, `message.sent`, `question.left`, `form.answered`, `skill.command`, `content.cleared` |
| tool_name | TEXT NULL | |
| tool_kind | TEXT NULL | |
| tool_use_id | TEXT NULL | İstek ve sonucu eşler |
| input_masked | TEXT NULL | En çok 16 KB |
| input_truncated | INTEGER | Kesildiyse 1 |
| output_masked | TEXT NULL | En çok 4 KB |
| output_truncated | INTEGER | Kesildiyse 1 |
| risk_level, rule_id | TEXT NULL | `tool.requested` olayında |
| critical_reason | TEXT NULL | `tool.requested` olayında; R72 tablosunda eşleşen satır |
| outcome | TEXT NULL | Yalnızca `decision.returned` olayında |
| decision_basis | TEXT NULL | `decision.returned` olayında; AUTO: Otomatik modda RISKY işlem sorulmadı, `outcome` NO_DECISION (R73) |
| content_cleared_at | INTEGER NULL | R53; doluysa içerik alanları boştur |
| offline | INTEGER | Spool'dan geldiyse 1 |
| occurred_at | INTEGER | |

Arama için `events_fts` (FTS5): `tool_name`, `input_masked`, `output_masked`.

### `approvals`
| Alan | Tür | Not |
|---|---|---|
| id | TEXT PK | |
| event_id | TEXT FK | Aynı olay için en çok bir PENDING kayıt olur (koşullu tekil dizin). Plan değişince eski kayıt CANCELLED olur, yenisi eklenir |
| cancel_reason | TEXT NULL | SESSION_ENDED, APP_CLOSED, PLAN_CHANGED |
| source | TEXT | `approval_source` |
| kind | TEXT | `request_kind`; plan onayı APPROVED, geri gönderme DENIED olur |
| input_full_masked | TEXT NULL | İşlemin tamamı, maskeli. Kayıt PENDING'den çıkınca silinir (R21) |
| status | TEXT | |
| requested_at, expires_at | INTEGER | |
| decided_at | INTEGER NULL | |
| decided_via | TEXT NULL | |
| device_id | TEXT FK NULL | Telefondan verildiyse |
| note | TEXT NULL | R24 ve plandaki değişiklik notu; maskeli |
| answer_masked | TEXT NULL | Seçilen seçenekler (JSON), maskeli. "Diğer" için yalnızca `other: true` yazılır (R78) |
| content_digest | TEXT NULL | Planın gösterilen hâlinin özeti (R74) |

### `agent_links`
| Alan | Tür | Not |
|---|---|---|
| id | TEXT PK | |
| session_id | TEXT FK | |
| from_agent_id, to_agent_id | TEXT FK | |
| type | TEXT | `link_type` |
| summary_masked | TEXT NULL | |
| tool_use_id | TEXT NULL | Özetin geldiği çağrı; içerik temizlemede kullanılır |
| occurred_at | INTEGER | |

### `usage`
| Alan | Tür | Not |
|---|---|---|
| id | TEXT PK | Agent'ın istek kimliği varsa ondan türetilir |
| session_id | TEXT FK | |
| agent_id | TEXT FK NULL | |
| model | TEXT | |
| input_tokens, output_tokens, cache_read_tokens, cache_write_tokens | INTEGER | |
| cost_micros | INTEGER NULL | Milyonda bir USD |
| cost_source | TEXT NULL | |
| occurred_at | INTEGER | |

### `rules`
Yerleşik kurallar koddadır; tabloda yalnızca kullanıcının kuralları bulunur.

| Alan | Tür | Not |
|---|---|---|
| id | TEXT PK | |
| scope | TEXT | GLOBAL ya da PROJECT |
| project_id | TEXT FK NULL | PROJECT ise zorunlu |
| tool_kind | TEXT | |
| match | TEXT | `rule_match` |
| pattern | TEXT | EXACT için "aynı işlem sayılma" alanlarının tamamı; diğerlerinde desen. İçinde maskelenen bilgi bulunamaz |
| level | TEXT | EXACT kuralda yalnızca SAFE |
| enabled | INTEGER | |
| created_at | INTEGER | |

### `disabled_builtin_rules`
Kullanıcının adıyla kapattığı yerleşik DANGEROUS kuralları (R17). Kilitli kural buraya yazılamaz.

| Alan | Tür | Not |
|---|---|---|
| rule_key | TEXT PK | Yerleşik kuralın kalıcı adı |
| disabled_at | INTEGER | |

### `app_runs`
Lonca'nın açık olduğu aralıklar; eksik kullanımı göstermek için (R42).

| Alan | Tür | Not |
|---|---|---|
| id | TEXT PK | |
| started_at | INTEGER | |
| last_alive_at | INTEGER | Dakikada bir yazılır; çökmede bitiş yerine geçer |
| dropped_usage | INTEGER | Eşleştirilemeyip atılan kullanım kaydı sayısı |

### `devices`
| Alan | Tür | Not |
|---|---|---|
| id | TEXT PK | |
| name | TEXT | |
| token_hash | TEXT UNIQUE | SHA-256 |
| push_subscription | TEXT NULL | R48 |
| paired_at | INTEGER | |
| last_seen_at | INTEGER | 30 günden eskiyse eşleşme geçersizdir (R58) |
| revoked_at | INTEGER NULL | |

### `settings`
`key` TEXT PK, `value` TEXT (JSON). Dil, tema, genel çalışma modu, telefondan mesaj izni, saklama süresi, telefon hizmeti, otomatik başlatma, OTLP belirteci, bildirim anahtarı.

## Saklama
Günde bir kez, süresi dolan kayıtlar yabancı anahtar sırasıyla silinir: `usage`, `agent_links`, `approvals`, `events`, ardından kaydı kalmayan ENDED oturumların `agents` ve `sessions` satırları, son olarak eski `app_runs`. Kurallar, cihazlar ve ayarlar etkilenmez.

Oturum silme (R53) aynı sırayı tek oturum için uygular. İçerik temizleme aynı `tool_use_id` taşıyan olayların girdi ve çıktısını, onay notunu, `answer_masked` alanını, aynı çağrıya bağlı `agents.task` ve `agent_links.summary_masked` alanlarını boşaltır. Bekleyen isteği olan işlemin içeriği temizlenmez. Form değeri ve mesaj metni hiçbir tabloya yazılmaz; `message.sent` ve `form.answered` olaylarında içerik boştur. Soru aracının ve içinde form doldurulan MCP çağrısının `output_masked` alanı da boştur (R78). `spool\bad\` dosyalarının içeriği okunamadığı için temizlemede hepsi silinir ve bu, onay sorusunda yazar. Oturum adını temizleme `title_masked` ve `title_source` alanlarını boşaltır, `title_cleared_at` yazar. Hepsi arama dizinini günceller ve WAL dosyasını boşaltır.

Ardından yeni yedek alınır, sağlamlığı denetlenir ve eski yedekler ile kenara alınmış bozuk veritabanı silinir. Böylece temizlenen bilgi Lonca'nın dosyalarında kalmaz. Yeni yedek alınamazsa eskiler silinmez ve kullanıcıya söylenir.

## Kaybolma ve yedek
- Günde bir kez ve her migration öncesinde `VACUUM INTO` ile yedek alınır; son 7 yedek tutulur. WAL modunda veritabanı dosyası doğrudan kopyalanmaz.
- Açılışta veritabanı bozuksa dosya silinmez, kenara alınır ve 30 gün sonra silinir. Son sağlam yedek geri yüklenir.
- Geri yüklemeden sonra bütün telefon eşleşmeleri geçersiz sayılır; daha önce kaldırılmış bir telefon yeniden yetki kazanmaz.
- Kurallar, kapatılan yerleşik kurallar ve çalışma modu `rules-snapshot.json` ile karşılaştırılır; daha yeni olan kullanılır. Mod için kopya okunamıyorsa Dikkatli seçilir. Böylece kullanıcının sıkılaştırdığı kural sessizce kaybolmaz.
- Ne kaybolduğu kullanıcıya söylenir.
