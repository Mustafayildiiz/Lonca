---
title: "Modül: Oturumlar"
tags:
  - proje/lonca
  - tur/modul
created: 2026-12-24
updated: 2026-12-31
---

⬆️ [[Lonca]]

# Modül: Oturumlar

## Amaç
Çalışan tüm agent oturumlarını canlı göstermek, Lonca'dan başlatmak ve durdurmak.

## Kurallar
R6, R7, R8, R9, R10, R11, R12, R55, R60, R64, R65, R66, R69, R76, R77

## Davranış
- Oturum `(agent_kind, external_id)` ile tekildir.
- Oturumun adı `sessions.title_masked` alanındadır; kaynağı ve sırası R65'tedir. Kullanıcı agent'ta adı değiştirirse sonraki görevde güncellenir; temizlenmiş ad güncellenmez.
- Lonca oturumu ortasında gördüyse yalnızca kullanıcının yazdığı kesin olan görev ad olur; o gelene kadar proje adı ve başlama saati yazar.
- Lonca'dan başlatmada sürece `LONCA_LAUNCH_ID` ortam değişkeni verilir; hook bunu geri gönderir ve terminal oturumla eşleşir.
- Gömülü terminal (0.3) ConPTY kullanır. Terminal çıktısı kayda yazılmaz.
- Yumuşak durdurma, sıradaki hook olayında agent'a göre uygulanır ([[Lonca/docs/03-technical-architecture|Teknik Mimari]], "Agent yetenekleri").
- Durdurma isteğinin ne zaman silineceği R10'dadır. İstek açıkken hook'a dönen her yanıtta `stop` doğrudur; yeni görevden sonra yalnızca `agents.stop_requested_at` dolu olan alt agent'lar için doğrudur.
- Mesaj yolu ve bekleyen süreç: [[Lonca/docs/03-technical-architecture|Teknik Mimari]], "Soruya cevap ve mesaj".
- Durdurma, oturumun bekleyen onaylarını DENIED yapar.
- Telemetrisi gelip hook olayı gelmeyen oturum, projesi boş ve korumasız olarak açılır.
- Zorla kapatma, Windows Job Object ile süreç ağacını kapatır.

## Arayüz
E1, E2, M2, M3

## Kabul ölçütleri
- [ ] Terminalde açılan oturum 1 saniyede görünür
- [ ] Harita ve Liste aynı oturumları gösterir
- [ ] Gömülü oturum listede iki kez çıkmaz
- [ ] 30 dakika sessiz kalan RUNNING ve 24 saat sessiz kalan IDLE oturum LOST olur, yeni olayda geri döner
- [ ] Durdurma isteği sonraki göreve taşınmaz
- [ ] Durdurulan alt agent bittikten sonra raporu gelince ana agent işe devam etmez
- [ ] Durdurduktan sonra yazılan yeni görev çalışır, eski alt agent'lar sürmez
- [ ] Açık oturumun adı temizlenebilir ve yeniden dolmaz
- [ ] Terminalde boşta duran oturum Lonca'dan yazılan mesajla devam eder (S11)
- [ ] Durdur, sıradaki mesajı bekletir; mesaj kendiliğinden gitmez
- [ ] Zorla kapatma dışarıda açılan oturumda bulunmaz
- [ ] Çıkışta açık gömülü oturum için uyarı verilir
