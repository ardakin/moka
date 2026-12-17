# Moka v0.1

Moka, GTA VI'ın Xbox Series sürümünü PC'de çalıştıran açık kaynak (GPL-3.0-or-later) bir uyumluluk katmanıdır.
Motoru larp-more-better (LMB) v0.6.3'tür; launcher'ı VODKA'nın launcher'ından uyarlanmıştır.
Oyun dosyaları pakete dahil değildir: kendi yasal kopyanız gerekir.

## Kurulum

1. Zip'i bir klasöre açın, örneğin `C:\Games\Moka-0.1`. `C:\Program Files` altına açmayın.
2. `moka-launcher.exe`'yi çalıştırın.
3. **Oyna** sayfasında Moka klasörünü, sonra oyun klasörünü seçin (`game_scarlett_master.exe` dosyasının olduğu klasör).
4. **Shader'ları hazırla** düğmesine basın. İlk seferde uzun sürer; sonra oyunun ilk dakikaları daha az takılır.
5. **Oyna**'ya basın.

LMB'den geliyorsanız kayıtlarınızı `data\7952987A\saves` klasörüne kopyalayın. **Kayıtlar** sayfası yedek alır ve geri yükler.

**Güncelleme:** yeni sürümü ayrı bir klasöre açın ve eski klasörden `moka-launcher.json`, `game-dir.txt` ile `data` klasörünü kopyalayın. Zip'i eski klasörün üstüne açarsanız `options.ini` varsayılanlara döner.

## Ayarlar

- Hazır profiller (Series S, Series X, ...) **Custom** ayarlarınızı silmez: bir hazır profili denersiniz, sonra Custom'a dönersiniz.
- Oyun içinde F10 ile değiştirdiğiniz ayarlar bir sonraki açılışta profilinize alınır.
- Moka varsayılanları: Reflex 2 frame warp `ngx`, MFG unlocker kapalı, hızlı pembe oyun içi menü.

---

# Moka v0.1 (English)

Moka is an open-source (GPL-3.0-or-later) compatibility layer that runs the Xbox Series version of GTA VI on PC.
Its engine is larp-more-better (LMB) v0.6.3; its launcher is adapted from VODKA's launcher.
No game files are included: you need your own legal copy.

## Install

1. Extract the zip to a folder, for example `C:\Games\Moka-0.1`. Do not use `C:\Program Files`.
2. Run `moka-launcher.exe`.
3. On the **Play** page, choose the Moka folder, then the game folder (the one with `game_scarlett_master.exe`).
4. Press **Prepare shaders**. The first run takes a while; afterwards the first minutes of play hitch less.
5. Press **Play**.

Coming from LMB? Copy your saves into `data\7952987A\saves`. The **Saves** page backs them up and restores them.

**Updating:** extract the new version to its own folder and copy `moka-launcher.json`, `game-dir.txt` and the `data` folder from the old one. Extracting over the old folder resets `options.ini` to the defaults.

## Settings

- Presets (Series S, Series X, ...) never erase your **Custom** settings: you try a preset, then go back to Custom.
- Settings you change in game with F10 are taken into your profile at the next start.
- Moka defaults: Reflex 2 frame warp `ngx`, MFG unlocker off, quick pink in-game menu.

## Credits

See `CREDITS-MOKA.md`. Moka builds on larp-more-better, larp-frontier, Larp and the VODKA launcher.
Third-party components and their licences are listed in `THIRD-PARTY.txt` and kept beside each DLL.
