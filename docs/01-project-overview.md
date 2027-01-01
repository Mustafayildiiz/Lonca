---
title: "Proje Genel Bakış"
tags:
  - proje/lonca
  - tur/dokuman
created: 2026-12-24
updated: 2026-12-31
---

⬆️ [[Lonca]]

# Proje Genel Bakış

## Amaç
Lonca, bilgisayarda çalışan AI agent'larını tek yerden izleyen, riskli işlemlerini durdurup onaya sunan ve yaptıklarını kaydeden açık kaynak bir masaüstü uygulamasıdır.

## Sorun
Bir geliştirici aynı anda birkaç agent çalıştırdığında:
- hangi agent'ın ne yaptığı ayrı terminallere dağılır,
- her agent izni kendi yöntemiyle sorar; otomatik modda hiç sormayabilir,
- bir agent işi alt agent'lara dağıttığında riskli komutun kimden geldiği görünmez,
- token ve maliyet ayrı yerlerde kalır.

## Kullanıcı
Kendi Windows bilgisayarında birkaç agent çalıştıran tek geliştirici. Hesap, ekip ve rol yoktur.

## Fark
Tek başına hiçbir özellik yeni değildir; fark bunların birleşimidir:
1. Terminalde açılanlar dahil tüm oturumlar tek yerde.
2. Her agent için aynı risk kuralları ve tek onay kuyruğu.
3. Onay kartında işin hangi agent zincirinden geldiği.
4. Verinin bilgisayarda kalması ve özenli bir arayüz.

### Yakın projeler
| Proje | Güçlü yanı | Lonca'nın ayrıldığı yer |
|---|---|---|
| [DashClaw](https://github.com/ucsandman/DashClaw) | Onay kutusu, risk puanı, imzalı kayıt, telefon arayüzü | README'sinde alt agent haritasını öne çıkarmıyor; web uygulaması olarak kurulur |
| [Agent Teams AI](https://github.com/777genius/agent-teams-ai) | Masaüstü, ekip grafiği, işlem onayı, token takibi | Kendi kurduğu ekipleri yönetmeye odaklı; AGPL-3.0 |
| Claude Code'un [Remote Control](https://code.claude.com/docs/en/remote-control) ve [agent view](https://code.claude.com/docs/en/agent-view) özellikleri | Telefondan erişim ve çoklu oturum, ek kurulum olmadan | Yalnızca Claude Code içindir; farklı marka agent'lara ortak kural koymaz |

Bu karşılaştırma README'lere dayanır (2026-12-24). Uygulamalar denenmeden "yalnızca Lonca'da var" denmez.

## Yayın sırası
| Sürüm | İçerik |
|---|---|
| 0.1 | Claude Code: oturumları izleme, risk kuralları, onay kuyruğu, otomatik mod, agent sorularına cevap ve oturuma mesaj yazma, işlem kaydı, agent haritası ve alt agent ağacı |
| 0.2 | Token ve tahmini maliyet; Codex ve GitHub Copilot CLI |
| 0.3 | Tailscale üzerinden telefon; resmî CLI'yı Lonca içindeki terminalde başlatma |

Bu üç sürüm birlikte onaylanan ilk kapsamı oluşturur. Her sürüm tek başına kullanılabilir.

## Sonraki fazlar
- Antigravity CLI (Gemini CLI bireysel hesaplara kapandığı için onun yerine)
- Kullanıcının kendi yazdığı agent'lar için SDK
- Ollama ile yerel modeller
- Bilgisayar kullanan agent'lar
- ACP ile özel sohbet ekranı

"Her tür agent" hedefi bu fazlarla tamamlanır; 0.1–0.3 yalnızca kodlama agent'larını kapsar.

## Kapsam dışı
- Ekip kullanımı, hesap ve rol
- Lonca'ya ait bulut sunucusu
- Mağazada yayımlanan mobil uygulama
- macOS ve Linux paketi
- Farklı marka agent'ları birbiriyle konuşturmak
- Agent'ı işletim sistemi düzeyinde yalıtmak (sandbox)

## Başarı ölçütü
0.1 için:
- Bir hafta boyunca gerçek işlerde Lonca ile çalışılması
- Windows kurulum paketi
- README ve demo görüntüleri

0.2 ve 0.3 için yeni özelliğin aynı biçimde gerçek işte kullanılması ve README'nin güncellenmesi.

## Lisans
Apache-2.0
