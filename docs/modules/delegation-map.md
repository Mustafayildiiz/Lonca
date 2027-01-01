---
title: "Modül: İş Dağılımı"
tags:
  - proje/lonca
  - tur/modul
created: 2026-12-24
updated: 2026-12-31
---

⬆️ [[Lonca]]

# Modül: İş Dağılımı

## Amaç
Bir agent işi kime verdi, kim ne sonuç döndürdü, kim kiminle konuştu: tek bakışta göstermek.

## Kurallar
R36, R37, R38, R39, R60, R62, R64, R69

## Kaynaklar
| Bilgi | Kaynak |
|---|---|
| Alt agent başladı, bitti | Hook olayları |
| Verilen iş (DELEGATION) | Alt agent başlatan aracın girdisi |
| Sonuç (RESULT) | Alt agent bitiş olayı ya da sonucu ileten araç |
| Mesaj (MESSAGE) | Claude Code'da agent'lar arası mesaj aracı |
| Üst agent | Claude Code'da telemetri; diğerlerinde S2 ve S3 sonucuna göre |

Alt agent'ın iç konuşması gösterilmez; yalnızca iş, sonuç ve mesajların maskeli özeti görünür. Özet, metnin ilk 300 karakteridir; model kullanılmaz.

## Davranış
- Agent bir bilgiyi bildirmiyorsa bağ çizilmez; eksik olduğu yazılır.
- Üst bilgi gelene kadar düğüm "belirleniyor" yazar; gelince yerine taşınır (açık kart yerinde kalır, R63) ve ilk bildirilen üst agent sabit kalır. Üç durum: [[Lonca/docs/03-technical-architecture|Teknik Mimari]], "Alt agent bağları".
- 0.1'de Oturumlar ekranında harita, oturum ayrıntısında ağaç listesi kullanılır. Telefonda (0.3) girintili liste vardır.
- Haritada zaman soldan sağa akar. Alt agent üstünün kolundan ayrılır, işi bitince geri katılır.
- Alt agent'ın durum geçişleri: [[Lonca/docs/04-database-design|Veritabanı Tasarımı]], "Alt agent durumu".
- Haritada düğüm seçilince oturum ayrıntısı o agent'a süzülmüş açılır (R39).
- Harita klavyeyle gezilebilir; aynı bilgi Liste görünümünde de vardır.
- Kolların görünümü ve hareketi: [[Lonca/docs/05-ui-ux-guidelines|UI/UX Kuralları]], "Tema: Kol".

## Arayüz
E1, E2, M3, onay kartındaki iş zinciri

## Kabul ölçütleri
- [ ] İki düzeyli alt agent doğru ağaçta görünür
- [ ] Doğrudan alt agent ana agent'a işaretsiz bağlanır
- [ ] Telemetri yoksa 30 saniye sonra "üst agent bildirilmedi" yazar
- [ ] Düğüm seçilince akış ve onaylar süzülür
- [ ] 50 alt agent'lı oturumda hepsi açıkken harita S9'daki ölçütü sağlar
- [ ] Onay bekleyen alt agent ve üstleri katlıyken de görünür
- [ ] Saatler önce başlayan kolun adı ve düğümü ekranda kalır
