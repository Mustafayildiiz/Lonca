---
title: "Modül: Risk Kuralları"
tags:
  - proje/lonca
  - tur/modul
created: 2026-12-24
updated: 2026-12-31
---

⬆️ [[Lonca]]

# Modül: Risk Kuralları

## Amaç
Her işlemi SAFE, RISKY ya da DANGEROUS olarak sınıflandırmak. Model kullanılmaz; sonuç aynı girdide hep aynıdır.

## Kurallar
R13, R14, R15, R16, R17, R18, R19, R70, R71, R72, R73, R79

## Davranış
1. Araç adı `tool_kind` değerine çevrilir.
2. SHELL komutu parçalara ayrılır; Bash ve PowerShell için ayrı ayrıştırıcı kullanılır, kabuk belirsizse ikisi de çalışır.
3. Her parçanın seviyesi R14 sırasıyla bulunur; işlemin seviyesi en yüksek olandır. Ayrıştırma belirsizse en az RISKY'dir.
4. Kapatılmış bir yerleşik DANGEROUS kuralı eşleşiyorsa seviye en az RISKY olur.
5. Sonuç RISKY ise işlemin tamamı EXACT izinlerle karşılaştırılır; eşleşirse SAFE olur. Sonuç DANGEROUS ise bu adım atlanır.
6. Sonuç RISKY ise kritik olup olmadığı bulunur: parçalardan biri R72 tablosuna uyuyorsa ya da gereken bağlam bilinmiyorsa kritiktir (bağlam: [[Lonca/docs/03-technical-architecture|Teknik Mimari]], "Kritik işlem için ek bilgi"). Otomatik modda yalnızca kritik olan sorulur, kalanında karar bildirilmez.

- Yol karşılaştırması gerçek yola çevrilerek yapılır; `..`, sembolik bağ ve büyük/küçük harf farkı kuralı atlatamaz.
- `python -c`, `node -e`, `powershell -EncodedCommand` gibi içinde kod taşıyan komutlar en az RISKY'dir.
- Kural ya da çalışma modu değişince `rules-snapshot.json` yeniden yazılır.
- Kilitli kural kapatılamaz.
- Desende maskelenen bilgi varsa kural kaydedilmez.
- Değişiklik yeni işlemlere uygulanır; bekleyen onayı etkilemez.

## Arayüz
E6

## Kabul ölçütleri
- [ ] `git status && rm -rf .` DANGEROUS çıkar
- [ ] Proje kuralı genel kuralı ezer; kilitli kuralı ve yerleşik DANGEROUS'u ezemez
- [ ] `git push` önek izni varken `git push origin main --force` DANGEROUS çıkar
- [ ] Kapatılan yerleşik DANGEROUS kuralı, SAFE önek kuralı olsa da RISKY verir
- [ ] Birebir izin kullanıcının RISKY kuralını geçer, DANGEROUS kuralını geçemez
- [ ] Tanınmayan komut RISKY çıkar; Otomatik modda sorulmaz
- [ ] `pnpm build && rm -r src` Otomatik modda sorulur; Git'in yok saydığı `dist` için `rm -rf dist` sorulmaz, izlenen `dist` için sorulur
- [ ] Aynı oturumda yazılan `temizle.js`, `node temizle.js` ile çalıştırılınca sorulur
- [ ] Skill içindeki `rm -rf ~` çalışmaz
- [ ] Hook ve çekirdek aynı girdiye aynı seviyeyi verir
- [ ] Komut deneme, eşleşen kuralı gösterir
