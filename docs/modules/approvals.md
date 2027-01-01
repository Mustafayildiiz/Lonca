---
title: "Modül: Onaylar"
tags:
  - proje/lonca
  - tur/modul
created: 2026-12-24
updated: 2026-12-31
---

⬆️ [[Lonca]]

# Modül: Onaylar

## Amaç
Tüm agent'ların bekleyen işlemlerini tek kuyrukta toplamak ve kararı agent'a iletmek.

## Kurallar
R20, R21, R22, R23, R24, R25, R26, R27, R28, R29, R49, R57, R61, R63, R66, R67, R68, R70, R71, R73, R74, R75, R78

## Davranış
- Karar yalnızca Oturumlar ekranında ve telefonda verilir; ikisinde de tek kart açıktır (R61). Onaylar ekranı (E3) listeler, "İncele" kartı Oturumlar ekranında açar. Masaüstü bildirimine tıklamak da oraya götürür.
- Kart yerine oturduktan sonra en az 500 ms karar almaz; çift tıklamanın ikinci tıkı ve tuş yinelemesi sayılmaz (R63). Denetim arayüzdedir; çekirdek her kararı kartın kimliğiyle alır, bu yüzden karar başka işleme geçmez.
- Kuyrukta onay, soru, plan ve form birlikte durur; hepsi kalan süreye göre sıralanır.
- Kaynak RULE: Lonca'nın kuralı durdurdu. Kaynak AGENT: agent kendi izin sorusunu soracaktı.
- Aynı çağrı için iki kart açılmaz. Eşleme yöntemi: [[Lonca/docs/03-technical-architecture|Teknik Mimari]], "İzin sorusunu işlemle eşleme". Belirsizse yeni kart açılır.
- Aynı oturumda paralel çağrılar ayrı kartlardır ve ayrı kararlanır.
- Karar, hook'un açık bağlantısından döner. Bağlantı çekirdek yanıt vermeden koparsa kayıt CANCELLED olur; karar uygulanmış gibi gösterilmez.
- Terminale bırakılan ya da süresi dolan soru için ikinci kart açılmaz. Plan onaylanmadan önce içeriği kartta gösterilenle karşılaştırılır.
- Süre 540 saniyede çekirdekte dolar. Hook yalnızca çekirdek susarsa 560. saniyede kendi yanıtını verir.
- Lonca yeniden başlarsa PENDING kayıtlar CANCELLED olur; hook kendi yanıtını R26'ya göre verir.
- "Bu projede hep izin ver" PROJECT kapsamında, birebir aynı işlem için EXACT eşleşmeli SAFE kural oluşturur; hangi işlemlerde sunulmadığı R23'tedir. Kural ve onay tek veritabanı işlemidir; onay geç kaldıysa kural yazılmaz. Daha geniş kural yalnızca Kurallar ekranında yazılır.

## Arayüz
E1, E3, M1, masaüstü bildirimi

## Kabul ölçütleri
- [ ] Onaylanan işlemin izni agent'a iletilir; agent'ın kendi yasağı durdurursa kartta "Çalıştı" yazmaz
- [ ] Reddedilen işlem çalışmaz ve not agent'a ulaşır
- [ ] Masaüstü ve telefon aynı anda karar verince biri `ALREADY_DECIDED` alır
- [ ] Onay ile süre dolması aynı anda gelirse agent'a giden yanıt kayıtla aynıdır
- [ ] 540 saniye sonunda her agent R26'daki yanıtı alır
- [ ] `bypassPermissions` modunda karar yoksa işlem engellenir
- [ ] Agent kapanınca kart CANCELLED olur
- [ ] Kartta iş zinciri görünür
- [ ] Onayla'ya çift tıklamak sıradaki işlemi onaylamaz
- [ ] Yeni istek gelince açık kart değişmez ve düğmeleri oynamaz
- [ ] Süresi dolan açık kart yerinde kalır; aynı yere tıklamak hiçbir işlemi onaylamaz
- [ ] Uzun işlemde düğmeler görünür; sonu görülmeden onaylanamaz
- [ ] Terminalde sorulan işlem "Terminalde soruldu" görünür
- [ ] Geç kalan karar kartta gerçek sonucu gösterir ve sıradaki kartı açmaz
- [ ] Onay geç kalırsa "hep izin ver" kuralı eklenmez
- [ ] Her soru biçimi karttan cevaplanır ya da terminale bırakılır
- [ ] Otomatik modda yalnızca kritik işlem ve agent'ın kendi izin sorusu kart açar
- [ ] Değişen planın eski hâli onaylanamaz
- [ ] Süresi dolan işlem için ikinci kart açılmaz
- [ ] Uykudan dönen bilgisayarda süresi geçmiş kart onaylanamaz
