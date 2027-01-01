---
title: "Kimlik Doğrulama ve Yetkilendirme"
tags:
  - proje/lonca
  - tur/dokuman
created: 2026-12-24
updated: 2026-12-31
---

⬆️ [[Lonca]]

# Kimlik Doğrulama ve Yetkilendirme

Lonca'da kullanıcı hesabı yoktur. Masaüstü, Windows oturumunu açan kişiye aittir. Kimlik doğrulama yalnızca telefon ve yerel kanallar için vardır.

## Güvenlik sınırı
Lonca bir **koruma katmanıdır, yalıtım değildir**. Agent, kullanıcıyla aynı Windows hesabında çalışır. Kötü niyetli bir program hook'u devre dışı bırakabilir ya da Lonca'nın dosyalarına erişebilir. Hook'tan geçmeyen araçlar görülmez.

Lonca'nın koruduğu: agent'ın yanlışlıkla ya da yönlendirilerek yaptığı riskli işlem. README'de ve Bağlantılar ekranında bu sınır açıkça yazılır.

## Tehditler ve önlemler
| Tehdit | Önlem |
|---|---|
| Agent kuralları, hook programını ya da ayarını değiştirir | Kilitli DANGEROUS kural (R18); bağlantı bozulursa BROKEN durumu ve bildirim |
| Klonlanan proje hook'ları kapatır | Proje ve yerel ayar dosyaları denetlenir; oturum "korumasız" işaretlenir (R55) |
| Hook programı silinir ya da çöker | Claude Code'da `onFailure: "block"`; Copilot kendiliğinden engeller (R54) |
| Lonca kapalıyken işlem denetimsiz geçer | Yerel kural kopyası ve R26 |
| Ağdaki biri telefon hizmetine ulaşır | Yalnızca `127.0.0.1`; dışarıya yalnızca Tailscale Serve, Funnel kullanılmaz |
| Kötü bir web sitesi yerel hizmete istek atar | `Host` ve `Origin` denetimi, `SameSite=Strict` çerez, değiştiren isteklerde özel başlık |
| QR kodunu başkası okur | Tek kullanım, 5 dakika, masaüstünde ayrı onay |
| Telefon kaybolur | Masaüstünden anında kaldırma (R47); 30 gün kullanılmayan eşleşme düşer (R58); yedekten dönüşte tüm eşleşmeler geçersiz olur (R59) |
| Gizli bilgi kayda ya da telefona sızar | Yazmadan önce maskeleme (R31); kaçan bilgi için içerik temizleme (R53) |
| Başka bir yerel program sahte olay gönderir | Adlandırılmış kanal yalnızca aynı Windows kullanıcısına açık; OTLP isteğinde gizli başlık |
| Onaylanan komut sonradan değişir | Onay, bekleyen tek çağrıya bağlıdır (R23) |
| Geniş bir izin tehlikeli komutu da geçirir | "Hep izin ver" birebir eşleşir; SAFE kuralı yerleşik DANGEROUS'u ezemez (R14, R23) |

## Yerel kanallar
| Kanal | Koruma |
|---|---|
| Adlandırılmış kanal | Erişim listesi yalnızca geçerli kullanıcı |
| OTLP `127.0.0.1:47601` | Kurulumda üretilen rastgele değer, `x-lonca-token` başlığında |
| Telefon `127.0.0.1:47600` | Cihaz çerezi |

Telefon ve OTLP ayrı dinleyicilerdir; Tailscale yalnızca telefon hizmetini açar. Port doluysa Lonca başka porta geçmez, hatayı gösterir.

## Telefon eşleşmesi
```mermaid
sequenceDiagram
    participant M as Masaüstü
    participant T as Telefon
    M->>M: 128 bit tek kullanımlık kod, 5 dakika
    M->>T: QR: https://<makine>.<tailnet>.ts.net/pair#kod
    T->>M: kod ve cihaz adı
    M->>M: "Bu telefon eşleşsin mi?"
    M->>T: Cihaz çerezi (HttpOnly, Secure, SameSite=Strict)
```

- Kod adresin `#` bölümündedir; sunucu günlüklerine düşmez.
- Beş hatalı denemede kod geçersiz olur.
- Sunucuda çerezin yalnızca SHA-256 özeti saklanır.
- Claude Code'un oturum mesaj belirteci yalnızca çekirdeğin belleğinde durur; telefona, günlüğe ve veritabanına gitmez.

## Yetkiler
| İşlem | Masaüstü | Telefon |
|---|---|---|
| Oturum, akış, iş dağılımı görme | evet | evet |
| Onaylama ve reddetme | evet | evet |
| Agent'ın sorusunu cevaplama, terminale bırakma | evet | evet |
| Oturuma mesaj yazma, sıradaki mesajı düzeltme ve silme | evet | yalnızca ayardan açılırsa; varsayılan kapalı |
| Otomatik modu açma | evet | hayır |
| Otomatik modu kapatma | evet | evet |
| Yumuşak durdurma | evet | evet |
| Durdurmayı kaldırma | evet | hayır; mesaj izni açıksa yeni mesaj durdurmayı kaldırır |
| Kayıt arama, kullanım ekranı, dışa aktarma | evet | hayır |
| Oturum başlatma, zorla kapatma, terminal | evet | hayır |
| Kural ekleme, "hep izin ver", yerleşik kuralı kapatma | evet | hayır |
| Kayıt içeriğini ve oturum adını temizleme, oturum silme | evet | hayır |
| Agent bağlama, cihaz yönetimi, ayarlar | evet | hayır |

Denetim sunucuda yapılır; telefon hizmetinde yasak işlemin adresi hiç bulunmaz.

## Maskeleme
Maskelenenler: bilinen anahtar önekleri, JWT, özel anahtar blokları, `Authorization` başlığı, adında `password`, `secret`, `token`, `api_key`, `şifre`, `sifre`, `parola` geçen değerler, bağlantı adresindeki parola ve `.env` dosyalarının değerleri. Ad karşılaştırması büyük/küçük harfe bakmaz ve Türkçe `İ`, `ı`, `Ş` harflerini de eşler. Maskeleme desen tabanlıdır; her gizli bilgiyi yakalayacağı garanti edilmez ve bu README'de yazılır.

## Tailscale
- Kullanıcı Tailscale'i kendi kurar ve oturum açar. Lonca durumu okur ve çalıştırılacak `tailscale serve` komutunu gösterir; kullanıcı onaylayınca çalıştırır.
- HTTPS sertifikası için makine ve tailnet adı [herkese açık sertifika kaydına](https://tailscale.com/kb/1153/enabling-https) yazılır. Lonca bunu kurulumdan önce söyler.
- Telefon hizmeti kapatılınca Lonca'nın eklediği serve ayarı kaldırılır.
- Kullanıcının var olan serve ayarı aynı adresi kullanıyorsa Lonca üzerine yazmaz; çakışmayı gösterir.
- [Kişisel plan](https://tailscale.com/pricing) ticari olmayan kullanım içindir; README'de yazılır.

## Telefon bildirimi
Bildirim, tarayıcı üreticisinin (Apple, Google, Mozilla) bildirim sunucusundan geçer. İçerik şifrelidir ve komut içermez (R48). iPhone'da en düşük sürüm iOS 17.2'dir; önce Safari'de eşleşme yapılır, sonra sayfa ana ekrana eklenir.
