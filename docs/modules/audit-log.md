---
title: "Modül: İşlem Kaydı"
tags:
  - proje/lonca
  - tur/modul
created: 2026-12-24
updated: 2026-12-31
---

⬆️ [[Lonca]]

# Modül: İşlem Kaydı

## Amaç
Agent'ların ne yaptığını sonradan bulunabilir biçimde saklamak.

## Kurallar
R30, R31, R32, R33, R34, R35, R53, R59

## Davranış
- Maskeleme bellekte, yazmadan önce yapılır. Ham olay hiçbir yere yazılmaz.
- Kayıtta girdi 16 KB'ta, çıktı 4 KB'ta kesilir ve kesildiği işaretlenir. Kural, kesilmemiş girdiye uygulanır. Bekleyen onayın tam metni karar verilene kadar ayrıca tutulur.
- Spool dosyaları açılışta oluşma zamanına göre alınır, `offline = 1` işaretlenir ve başarıyla yazılınca silinir. Okunamayan dosya `spool\bad\` altına taşınır; içerik temizlemede bu klasör de boşaltılır.
- Kullanıcının görev metni kayda yazılmaz; `turn.started` olayında yalnızca zaman bulunur (R30). Lonca'dan yazılan mesaj, form değerleri ve "Diğer" cevabı da yazılmaz (R78). Otomatik modda sorulmayan RISKY işlemler ayrıca süzülür (R73).
- Olay kimliği yinelenirse ikinci kayıt atılır.
- Dışa aktarma maskeli veriyi yazar.
- İçerik temizleme ve oturum silme [[Lonca/docs/04-database-design|Veritabanı Tasarımı]], "Saklama" bölümündeki sırayla yapılır. Oturum silme yalnızca ENDED oturumda vardır; oturum adı açık oturumda da temizlenebilir (R65). Hepsi `content.cleared` olayı yazar; oturum silmede olay oturumsuzdur.
- Temizleme onayı, eski yedeklerin de silineceğini yazar. Daha önce dışa aktarılan dosyalar etkilenmez; bu da yazılır.

## Arayüz
E4 ve E2'deki Akış

## Kabul ölçütleri
- [ ] Örnek gizli bilgi kümesi veritabanı dosyasında ham olarak bulunmaz
- [ ] Lonca kapalıyken oluşan olaylar açılışta sırayla görünür
- [ ] 100.000 olayda süzme sonucu 500 ms'den kısa sürede gelir
- [ ] Saklama süresi dolan kayıtlar silinir, kurallar kalır
- [ ] Temizlenen içerik veritabanı, arama ve yedek dosyalarında bulunmaz
- [ ] Bozuk veritabanında son yedek ve kurallar geri gelir
