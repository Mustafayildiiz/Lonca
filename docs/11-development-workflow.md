---
title: "Geliştirme Akışı"
tags:
  - proje/lonca
  - tur/dokuman
created: 2026-12-24
updated: 2026-12-24
---

⬆️ [[Lonca]]

# Geliştirme Akışı

## Akış
1. Her iş bir GitHub issue'sudur; kabul ölçütü ve ilgili R numaraları yazılıdır.
2. Her issue için ayrı dal: `feat/12-onay-kuyrugu`, `fix/…`, `docs/…`.
3. İş testleriyle birlikte tek PR olur.
4. CI yeşil olmadan ve inceleme yapılmadan birleştirilmez. Kodu yazan oturum kendi PR'ını onaylamaz.
5. Birleştirme squash ile, proje sahibinin onayıyla yapılır.

## Commit ve PR
- Conventional Commits; başlık İngilizce: `feat: add approval queue (#12)`.
- Commit, PR ve dosyalarda yapay zekâ aracı yazar ya da ortak yazar olarak geçmez.
- Arayüz PR'ında açık ve koyu tema ekran görüntüsü bulunur.

## Dil
- Kod, tanımlayıcı ve commit İngilizce; `docs/` Türkçe.
- README İngilizce, yanında `README.tr.md`.
- Arayüz metni koda yazılmaz; `tr.json` ve `en.json` birlikte güncellenir.

## Belgeler
Kaynak Obsidian kasasıdır; repodaki `docs/` kopyadır ve elle düzenlenmez. Belge yanlışsa önce kasada düzeltilir, eşitleme betiği çalıştırılır ve ayrı `docs:` PR'ı açılır.

## CI
| İş | İçerik |
|---|---|
| Rust | `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` (Windows) |
| Arayüz | `pnpm biome ci`, `pnpm tsc --noEmit`, `pnpm test`, Playwright |
| Tipler | ts-rs çıktısı ile repodaki tipler aynı mı |
| Güvenlik | Bağımlılık açığı, lisans uyumu ve gizli anahtar taraması |
| Paket | Windows kurulum paketi; yalnızca ana dalda ve etikette |

## Geliştirme güvenliği
- Geliştirme sürümü ayrı veri klasörü (`%LOCALAPPDATA%\app.lonca.desktop.dev`), ayrı kanal adı ve ayrı portlar kullanır; günlük kullanılan Lonca'yı bozmaz.
- Testler gerçek `%USERPROFILE%` altındaki agent ayarlarına yazmaz; geçici klasör kullanır.
- Fixture eklenmeden önce kullanıcı adı, yol, anahtar ve konuşma metni temizlenir.

## Yayın
- Sürümler GitHub Releases'ta yayımlanır; her sürümde değişiklik listesi ve dosya özeti (SHA-256) bulunur.
- Güvenlik düzeltmesi GitHub Security Advisories ile duyurulur. Otomatik güncelleme olmadığı için README, depoyu izlemeyi önerir.
- Sürüm öncesi kontrol: temiz kurulum, kurucunun varsayılan seçeneğiyle güncelleme (bekleyen onay varken), kaldırma ve sonrasında agent'ın çalışması.

## Bitti tanımı
- Kabul ölçütleri ve ilgili R testleri geçer.
- Boş, yükleniyor ve hata durumları vardır.
- İki dil ve iki tema denenmiştir.
- Belgeyle çelişki yoktur.
