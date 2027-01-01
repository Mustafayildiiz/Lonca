---
title: "Modül: Telefon"
tags:
  - proje/lonca
  - tur/modul
created: 2026-12-24
updated: 2026-12-31
---

⬆️ [[Lonca]]

# Modül: Telefon

## Amaç
Bilgisayar başında değilken agent'ları görmek, onaylamak ve durdurmak.

## Kurallar
R44, R45, R46, R47, R48, R49, R58, R61, R63, R65, R66, R67, R68, R69, R73, R74, R75, R76, R77, R78

## Davranış
- Hizmet kapalı gelir. Açma adımları: Tailscale'i denetle → makine adının herkese açık sertifika kaydına yazılacağını söyle → serve komutunu göster ve onay al → QR göster.
- Tailscale kurulu, oturum açık ya da HTTPS etkin değilse eksik adım tek tek yazılır.
- Kullanıcının var olan serve ayarıyla çakışma varsa üzerine yazılmaz.
- iPhone'da en düşük sürüm iOS 17.2'dir; önce eşleşme, sonra ana ekrana ekleme yapılır.
- Veritabanı yedekten geri yüklenirse tüm telefonlar yeniden eşleşir (R59).
- Canlı veri SSE ile gelir; kopunca yeniden bağlanır ve listeyi baştan okur.
- Bilgisayar uykudayken telefon "bilgisayara ulaşılamıyor" gösterir; eski onay kartında karar düğmesi bulunmaz.
- Bildirim isteğe bağlıdır; tıklanınca M1 açılır.
- M1'de de tek kart açıktır ve yanlış dokunma koruması masaüstündekiyle aynıdır (R61, R63). Bekleme, kart yerine oturduktan sonra 500 ms'dir. Bağlantı kopunca açık kart yerinde kalır; sonucu bağlantı gelince yazılır.
- Sorular telefondan cevaplanır. Oturuma mesaj yazmak ayardan açılır. Çalışma modu M2'de görünür; telefondan yalnızca kapatılır ve bu bütün oturumlarda geçerlidir.
- Telefonda harita yoktur; agent'lar girintili listede görünür. Işığı kıran cam yerine düz buzlu cam kullanılır (K25).

## Arayüz
E8, M1, M2, M3, M4

Güvenlik ayrıntısı: [[Lonca/docs/06-authentication-authorization|Kimlik Doğrulama ve Yetkilendirme]]

## Kabul ölçütleri
- [ ] Kod ikinci kez kullanılamaz ve 5 dakika sonra geçersizdir
- [ ] Çift dokunma sıradaki işlemi onaylamaz; masaüstünde karar verilen açık kart yerinde kalır
- [ ] Kaldırılan cihazın açık SSE bağlantısı da kapanır
- [ ] Karar iki yönde 2 saniyede görünür
- [ ] Bildirimde komut metni bulunmaz
- [ ] Hizmet kapatılınca Lonca'nın serve ayarı kalmaz
- [ ] 30 gün kullanılmayan eşleşme reddedilir
