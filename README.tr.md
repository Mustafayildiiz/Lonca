# Lonca

[English](README.md)

Lonca, aynı anda birkaç AI kodlama agent'ı çalıştıran geliştiriciler için açık kaynak bir Windows masaüstü uygulamasıdır. Bütün agent oturumlarını tek yerde gösterir, riskli işlemleri sen onaylayana kadar durdurur ve yapılanları kaydeder.

> **Durum: geliştirmenin başı.** Gereksinimler, mimari ve ekran tasarımları hazır. Kod, agent olaylarını gösteren bir iskelet; henüz kurulacak bir sürüm yok.

## Neler yapacak

| Sürüm | Kapsam |
|---|---|
| 0.1 | Claude Code: canlı oturumlar, risk kuralları, tek onay kuyruğu, otomatik mod, agent sorularına cevap, oturuma mesaj, işlem kaydı, agent haritası |
| 0.2 | Token kullanımı ve tahmini maliyet; Codex ve GitHub Copilot CLI |
| 0.3 | Tailscale üzerinden telefon; resmî CLI'yı gömülü terminalde başlatma |

- **Agent'ın yerine geçmez.** Lonca, değiştirilmemiş resmî CLI'lara hook ile bağlanır. Lonca, agent hesaplarının giriş bilgilerini okumaz.
- **Üç risk seviyesi.** Güvenli işlem geçer, riskli işlem seni bekler (otomatik modda yalnızca kritik olan), tehlikeli işlem Lonca kapalıyken de engellenir.
- **Karar senindir.** Lonca hiçbir işlemi kendiliğinden onaylamaz.
- **Veri bilgisayarında kalır.** Oturumlar, kararlar ve kayıt bilgisayarındaki bir SQLite veritabanında tutulur. Lonca kullanım verisi toplamaz.

## Bilinen sınırlar

- Lonca bir koruma katmanıdır, **yalıtım (sandbox) değildir**. Agent'lar senin Windows hesabınla çalışır; kötü niyetli bir program hook'u devre dışı bırakabilir. Hook'tan geçmeyen araçlar görülmez.
- Agent zararlı işi bir betiğe, teste ya da yapılandırma dosyasına koyup tanınan bir komutla çalıştırabilir. Lonca o programın ne yapacağını bilemez.
- Gizli bilgiler kaydedilmeden önce desenle maskelenir. Hepsinin yakalanacağı garanti edilmez.
- İlk sürümlerde kod imzası olmayacak. Windows SmartScreen uyarı verir; Smart App Control açık bilgisayarda uygulama engellenir.
- Otomatik güncelleme yoktur. Yeni sürüm ve güvenlik düzeltmelerinden haberdar olmak için bu depoyu izle.
- Telefon bağlantısı Tailscale ister. Tailscale'in kişisel planı ticari olmayan kullanım içindir.
- Yalnızca Windows'ta çalışır.

## Teknoloji

Tauri 2, Rust, React, TypeScript, Tailwind CSS ve SQLite. Agent'lar hook ile denetlenir, kullanım verisi OpenTelemetry ile alınır.

## Depo

| Yol | İçerik |
|---|---|
| [`docs/`](docs/) | Gereksinimler, mimari, veritabanı, arayüz kuralları, kararlar ve yol haritası. `scripts/sync-docs.ps1` üretir; elle düzenlenmez |
| [`prototip/`](prototip/) | Oturumlar ekranının HTML prototipi. `oturumlar.html` dosyasını Chrome ya da Edge ile aç |
| [`AGENTS.md`](AGENTS.md) | Kod yazan agent'ların çalışma kuralları (İngilizce) |

Geliştirme akışı: [`docs/11-development-workflow.md`](docs/11-development-workflow.md).

## Lisans

[Apache-2.0](LICENSE)
