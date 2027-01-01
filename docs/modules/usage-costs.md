---
title: "Modül: Kullanım ve Maliyet"
tags:
  - proje/lonca
  - tur/modul
created: 2026-12-24
updated: 2026-12-24
---

⬆️ [[Lonca]]

# Modül: Kullanım ve Maliyet

## Amaç
Token ve tahmini maliyeti oturum, agent, model, proje ve güne göre göstermek.

## Kurallar
R4, R40, R41, R42, R43

## Davranış
- Claude Code ve Codex verisi OTLP alıcısından, Copilot CLI verisi telemetri dosyasından gelir. Claude Code istek başına token ve `cost_usd` bildirir; diğerlerinin alanları S2 ve S3 denemelerinde kesinleşir.
- Copilot'un bildirdiği maliyet alanı para değeri olarak kullanılmaz.
- Agent maliyet bildirirse o kullanılır (REPORTED). Bildirmezse fiyat tablosundan hesaplanır (ESTIMATED).
- Fiyat tablosu uygulamayla gelir, tarihini taşır ve ekranda "fiyatlar: <tarih>" diye yazar. İnternetten güncellenmez.
- Para birimi USD'dir; kur çevrimi yapılmaz.
- Aynı istek iki kez gelirse bir kez sayılır.
- Oturumu henüz görülmemiş kullanım kaydı 60 saniye bekletilir. Hook olayı gelmezse korumasız oturum açılır ve kayıt ona yazılır (R55). Oturum kimliği hiç yoksa kayıt atılır, `app_runs.dropped_usage` artar ve toplamın yanında "eksik" yazar.
- Oturum sürerken Lonca'nın kapalı kaldığı aralık `app_runs` tablosundan bulunur ve aynı işaret gösterilir.

## Arayüz
E5 ve E2'deki Kullanım

## Kabul ölçütleri
- [ ] Oturum toplamı, ana agent ile alt agent'ların toplamına eşittir
- [ ] Lonca oturum sırasında kapalı kaldıysa "eksik" yazar
- [ ] Fiyatı bilinmeyen modelde tutar yerine yalnızca token görünür
- [ ] Takip kapalı ya da veri yoksa sıfır değil "veri yok" yazar
- [ ] Ekranda tutarın abonelik faturası olmadığı belirtilir
