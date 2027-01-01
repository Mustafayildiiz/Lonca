---
title: "Modül: Agent Bağlantıları"
tags:
  - proje/lonca
  - tur/modul
created: 2026-12-24
updated: 2026-12-31
---

⬆️ [[Lonca]]

# Modül: Agent Bağlantıları

## Amaç
Desteklenen CLI'ları algılamak, hook ve telemetri ayarını güvenle kurmak ve bağlantının çalıştığını göstermek.

## Kurallar
R1, R2, R3, R4, R5, R18, R54, R55, R56, R79

## Davranış
- Algılama: CLI `PATH` üzerinde aranır ve sürüm çıktısı okunur. Bulunamazsa ya da sürüm okunamazsa NOT_INSTALLED (VS Code'un Copilot kısayolu gibi), en düşük sürümün altındaysa UNSUPPORTED_VERSION.
- Kurulum: dosyayı oku → farkı göster → onay → yedekle → yaz → test et.
- Önizleme ile yazma arasında dosya değiştiyse yazılmaz (`CONFIG_CONFLICT`).
- Dosya geçerli JSON ya da TOML değilse dokunulmaz, hata gösterilir.
- Eklenen her anahtar `installed_keys` alanına yazılır; kaldırma yalnızca bunları geri alır. Değeri sonradan değişmiş anahtara dokunulmaz, kullanıcıya gösterilir.
- Codex'te kullanıcı hook'ları `/hooks` ekranında onaylayana kadar durum NEEDS_TRUST'tır.
- Kurulu ayar açılışta ve dosya değişince denetlenir; eksikse BROKEN ve bildirim.
- Claude Code'da hook kabuksuz çalıştırılır; `onFailure: "block"` yalnızca `PreToolUse`, `PermissionRequest` ve `PreSkillShellCommand` için yazılır. `AskUserQuestion` ve `ExitPlanMode` adıyla kaydedilir.
- Bilinen tüm projelerin ayarları hook olayından bağımsız izlenir. Hook'ları kapatan ayar bulunursa proje korumasız işaretlenir:
  - Claude Code: `.claude/settings.json` ve `.claude/settings.local.json` içinde `disableAllHooks`
  - Codex: `.codex/config.toml` içinde hook'ları kapatan özellik ayarı (etkisi S2'de denenecek)
  - Copilot CLI: deponun Copilot ayar dosyasında hook kapatma
- Uygulama kaldırılırken önce tüm bağlantılar sökülür. Sökülemeyen varsa kaldırma durur ve elle yapılacak adım gösterilir.
- Güncelleme öncesi bekleyen onaylar CANCELLED olur, `lonca-hook` süreçleri R26 yanıtını verip kapanır.
- Windows kurucusu güncellemede varsayılan olarak eski sürümü kaldırır, bu da bağlantıları söker. Lonca hangi agent'ların bağlı olduğunu veritabanından bilir; ilk açılışta "bağlantılar söküldü" uyarısı ve tek adımda yeniden bağlama gösterir.

## Arayüz
E7, E10

## Kabul ölçütleri
- [ ] Kur ve kaldır sonrası kullanıcının kayıtları ve dosya sırası aynıdır
- [ ] Bozuk ayar dosyasına yazılmaz
- [ ] Mevcut OpenTelemetry ayarı korunur ve neden yazılır
- [ ] Hook elle silinince durum BROKEN olur
- [ ] Program silinmişken Claude Code işlemi engeller
- [ ] Projede `disableAllHooks` varken oturum korumasız görünür
- [ ] Kaldırma sonrası agent normal çalışır
- [ ] Güncelleme sonrası sökülen bağlantı kullanıcıya bildirilir ve tek adımda geri gelir
- [ ] Bağlantı testi kopuk kanalı başarı saymaz
