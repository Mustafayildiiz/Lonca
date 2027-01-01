---
title: "Yol Haritası"
tags:
  - proje/lonca
  - tur/dokuman
created: 2026-12-24
updated: 2026-12-31
---

⬆️ [[Lonca]]

# Yol Haritası

Tarih yoktur; faz, bitiş ölçütü sağlanınca kapanır.

| Faz | Sürüm | İçerik | Kurallar | Bitiş ölçütü |
|---|---|---|---|---|
| 1. İskelet ve denemeler | | Çalışan en küçük uygulama, CI, S1, S5, S8–S12, hook gecikmesi ölçümü | R52 | Claude Code'dan gelen bir olay ekranda görünür; deneme sonuçları kararlara yazılır |
| 2. Bağlantı ve kurallar | | Claude Code bağlantısı, Oturumlar ekranının Liste görünümü, OTLP alıcısı, risk kuralları, maskeleme ve kayıt | R1–R6, R8, R9, R13–R19, R27, R30, R31, R35, R54, R55, R65, R69, R79 | DANGEROUS işlem, skill içindeki de, Lonca açıkken de kapalıyken de engellenir |
| 3a. Onay ve çalışma modu | | Onay kuyruğu, kritik listesi, Otomatik mod, durdurma, tepsi, masaüstü bildirimi, S13 | R10, R12, R20–R26, R28, R29, R57, R61, R63, R66–R68, R70–R73 | Onay, ret ve süre dolması Claude Code'un her izin modunda beklenen sonucu verir; S13 ölçütü sağlanır |
| 3b. Sorular | | Seçmeli soru, plan ve MCP formu | R74, R75, R78 | S12'de çalışan her biçim karttan cevaplanır ve terminale bırakılabilir |
| 3c. Mesaj | | Oturuma mesaj yazma | R76, R77 | Terminalde boşta duran gerçek oturum mesajla devam eder; Durdur sıradaki mesajı bekletir |
| 4. Kayıt ekranı ve harita | 0.1 | Sırasıyla: arama, dışa aktarma, temizleme, yedek, alt agent ağacı, kurulum paketi; **kontrol noktası**; agent haritası | R32–R34, R36–R39, R53, R56, R59, R60, R62, R64 | 0.1 başarı ölçütü sağlanır |
| 5. Kullanım ve yeni agent'lar | 0.2 | Token ve maliyet; S2 ve S3; Codex, ardından Copilot CLI | R40–R43 | Her agent gerçek agent kontrol listesini geçer; sınırlar ekranda yazar |
| 6. Telefon | | S6; Tailscale, eşleşme, telefon ekranları, bildirim | R44–R49, R58 | Kurallar ve R46, R61, R63, R65–R69, R73–R78 gerçek iPhone ya da Android telefonda karşılanır |
| 7. Terminal | 0.3 | S7; gömülü terminal | R7, R11 | 0.3 yayımlanır |

R50–R52 her fazda geçerlidir.

## Parça parça gelen kurallar
- Faz 2'de henüz kuyruk yoktur: RISKY işlemde Lonca karar bildirmez, yalnızca kaydeder. R27'nin RISKY bölümü Faz 3'te tamamlanır. Bu ara durum yayımlanmaz.
- Agent'a göre değişen R1–R5, R10, R18, R26, R36–R38 ve R54–R56, Codex ile Copilot için Faz 5'te tamamlanır; R28 yalnızca Codex için.
- R55 Faz 2'de yalnızca ekranda işaret gösterir; bildirim Faz 3'te gelir.
- Alt agent'ların başlama, bitiş ve durum kaydı Faz 2'de tutulur; R10 buna dayanır. Ağaç ve satır görünümü Faz 4'te gelir.
- R21'deki iş zinciri Faz 4'te eklenir; öncesinde kart yalnızca agent adını gösterir.
- R61, R63 ve R66–R68 Faz 3'te Liste görünümünde, Faz 4'te haritada, Faz 6'da telefonda karşılanır.
- R65'teki adı temizleme, R53 ile birlikte Faz 4'te gelir. R69'daki alt agent satırları da Faz 4'te eklenir.
- Faz 4 kontrol noktası: harita dışındaki işler bitince kurulum paketi gerçek işte denenir. Harita işine o zaman başlanır. S9 (a) olumsuzsa ya da kullanıcı isterse 0.1 yalnızca Liste ile yayımlanır; R60'ın harita bölümü ve R64 sonraki sürüme kalır, diğer kurallar değişmez.
- Faz 3'ün parçaları sırayla yapılır; üçü de 0.1'e girer. "Faz 3" denince üçü birden anlaşılır.
- S11'de hiçbir yol çalışmazsa 3c Faz 7'ye kalır; 3a ve 3b etkilenmez.
- R79'un kritik bölümü 3a'da, DANGEROUS bölümü Faz 2'de gelir. S12'de cevaplanamayan biçim terminale bırakılır.
- R70–R79, Codex ve Copilot için Faz 5'te S2 ve S3 sonucuna göre tamamlanır.
- R12'deki gömülü oturum uyarısı Faz 7'de gelir.
- R46'daki yumuşak durdurma, Faz 3'te masaüstü için yazılan R10'u kullanır.

## Bağımlılıklar
- S1 olumsuz çıkarsa Faz 2 başlamaz; plan yeniden değerlendirilir.
- Faz 5, 6 ve 7, Faz 4'e bağlıdır; birbirlerine teknik olarak bağlı değildir.
- Faz 5 için Codex CLI ve gerçek Copilot CLI kurulumu ile hesapları gerekir.
- Faz 6 için Tailscale hesabı ve bir telefon gerekir.

## 0.3'ten sonra
1. Antigravity CLI
2. Kendi agent'ları için SDK
3. Ollama
4. Bilgisayar kullanan agent'lar
5. ACP ile sohbet ekranı

## Riskler
| Risk | Etki | Önlem |
|---|---|---|
| Hook uzun beklemede ya da bazı modlarda kararı uygulatamaz | Ürünün temeli çalışmaz | S1 her şeyden önce denenir |
| Agent hook biçimi sürümle değişir | Bağlantı bozulur | Sürüm başına fixture, bağlantı testi, BROKEN durumu |
| Çok sık onay sorulur | Kullanıcı Lonca'yı kapatır | Otomatik mod, tanınan komut listesi, "hep izin ver", bir haftalık kullanımda soru sayısını ölçme |
| Hook gecikmesi agent'ı yavaşlatır | Kullanım bırakılır | R52, Faz 1'de ölçüm |
| Agent üreticisi ürünü kapatır ya da değiştirir | Bağdaştırıcı boşa gider | Önce tek agent, sonra diğerleri; her bağdaştırıcı ayrı |
| Harita ilk sürümü büyütür | 0.1 gecikir | Liste Faz 2'de çalışır; harita Faz 4'ün son işidir ve kontrol noktasında ertelenebilir |
| Otomatik modda zararlı ama kritik sayılmayan işlem geçer | Dosya kaybı | Kritik listesi, S13, agent'ın kendi izni, kayıtta işaret, mod penceresinde bilinen sınır |
| Terminaldeki oturuma mesaj gönderilemez | Mesaj yazma gecikir | S11 Faz 1'de; olmazsa gömülü terminal |
| Yakın rakipler hızlı ilerler | Fark azalır | 0.1'i erken yayımlama, birleşim ve arayüz kalitesi |
