# Ekran Oku

Bir oyun menüsünde, video karesinde veya belgede alan seçin. Ekran Oku İngilizce metni tanır, Türkçeye çevirir ve imlecin yanında gösterir. İki dili de dinleyebilir, kopyalayabilir ve tek dosyaya kaydedebilirsiniz.

**Windows 10 / 11 · x64 · Rust · Çevrimdışı**

[Kurulum dosyası (.exe)](https://github.com/umutlab/ekran-oku/releases/latest/download/Ekran-Oku-Setup-x64.exe) · [Portable (.zip)](https://github.com/umutlab/ekran-oku/releases/latest/download/Ekran-Oku-Portable-x64.zip) · [SHA-256](https://github.com/umutlab/ekran-oku/releases/latest/download/SHA256SUMS.txt)

![Ekran Oku penceresinde İngilizce metin, Türkçe çeviri, sesli okuma ve kopyalama düğmeleri](assets/ekran-oku.png)

## Kurulum

- **Setup** sürümünü çalıştırın. Kurulum yalnızca mevcut Windows hesabına yapılır. Başlat menüsünden Ekran Oku'yu açın.
- **Portable** sürümünde ZIP dosyasının tamamını bir klasöre çıkarın ve `Ekran Oku.exe` dosyasını açın. Ayarlar ve kaydedilen metinler kullanıcı profilinde tutulur.

İki paket de çeviri modelini içerir. GitHub'ın otomatik oluşturduğu kaynak kod arşivinde model bulunmaz. Dağıtımlar dijital imza taşımaz.

## Kullanım

1. Uygulamayı açın. `translate-en_tr-1_5` klasörü EXE'nin yanında kalmalıdır.
2. Uygulamayı küçültün. Kapatırsanız kısayollar devreden çıkar.
3. **Ctrl+Shift+E** ile imlecin bulunduğu ekranı dondurun. Okunacak alanı sürükleyin. Esc veya sağ tık ile iptal edin.
4. Bir uygulamada seçtiğiniz metni doğrudan almak için **Ctrl+Shift+T** kullanın. Uygulama seçimi paylaşmıyorsa alan seçin. Bu kısayol bazı tarayıcılarda kapatılan sekmeyi açar. Ekran Oku çalışırken tarayıcıda bu işlevi kullanmak için Ayarlar'dan kısayolu değiştirin.
5. İngilizce metni düzenleyebilir veya yapıştırabilir, ardından **Türkçeye çevir** düğmesine basabilirsiniz.
6. **Kopyala** metni Windows panosuna yazar. Başka bir uygulamada Ctrl+V ile yapıştırın. **Sesli oku** her dil için ayrıdır. Okuma sırasında aynı düğme **Durdur** olur. Esc de okumayı keser. Yeni seçim başlatmak, metni değiştirmek veya ayarlara geçmek okumayı durdurur. **Kaydet** iki metni birlikte UTF-8 biçiminde yazar. Kayıt klasörünü açmak için Win+R tuşlarına basıp `%LOCALAPPDATA%\EkranOku\Kayitlar` yazın.

Ayarlar'da Ctrl+Shift, Ctrl+Alt veya Alt+Shift ile A–Z arasında bir harf kullanılabilir. İki ayrı kombinasyon belirleyin. Aynı anda tek örnek çalıştırın.

## Gizlilik ve sınırlar

- Uygulama ekranı yalnızca alan seçimi başlatıldığında yakalar. Görüntüyü dosyaya yazmaz. Kopyalanan metin Windows panosuna gider. Windows pano geçmişi veya bulut eşitleme açıksa bu ayarlar geçerlidir.
- Yerel çeviri modeli Argos Translate en → tr 1.5, çalışma motoru CTranslate2 ve sözcük ayrıştırıcı SentencePiece'tir. Uygulama çalışırken internet bağlantısı gerekmez. Çevirileri özellikle kısa menülerde kontrol edin.
- Windows OCR varsa İngilizceyi, yoksa yüklü kullanıcı dilini kullanır. Sesli okuma Windows'taki yerel Türkçe ve İngilizce seslere bağlıdır.
- Seçim bir monitörle sınırlıdır. Korumalı video veya özel tam ekran oyun görüntüleri siyah çıkabilir. Oyunlarda kenarlıksız pencere modunu deneyin.
- Tek işlemde en çok 4096 karakter ve 128 metin parçası çevrilir. Çok uzun satırlar bölünür.

## Geliştirme

Rust MSVC x64, Visual Studio 2022 C++ Build Tools, Windows SDK, CMake ve Ninja gerekir. PowerShell 7 ile proje kökünde `./derle.ps1` çalıştırın. Betik derlenmiş programı model klasörünün yanına kopyalar. Testler için `$env:CARGO_TARGET_DIR='dist-build'` ve ardından `cargo test --release --locked` çalıştırın. Ses ve OCR testleri Windows dil bileşenlerini kullanır. Pano içeriğini değiştiren test varsayılan olarak atlanır. Bu testi çalıştırmak için panodaki içeriği sakladıktan sonra `cargo test --release --test clipboard windows_clipboard_roundtrip -- --ignored` komutunu kullanın.

Modeli yeniden kurmak için [Argos paketini](https://argos-net.com/v1/translate-en_tr-1_5.argosmodel) ZIP olarak açın. İçindeki `translate-en_tr-1_5` klasöründen `model`, `sentencepiece.model`, `metadata.json` ve `README.md` öğelerini aynı yapıda tutun. Bu kurulumda indirilen arşivin SHA-256 özeti `2D553A00880A0C21DEA5B1C375535659E6BF18C9BF2CE9847C2A2FD2FF50316A` idi.



Örnek çeviriyi görmek için uygulamayı `--demo` ile başlatın. Windows paketleri için Inno Setup 6 (Türkçe dil dosyasıyla) kurulu olmalıdır. Derlemeden sonra `./paketle.ps1` komutu ZIP, kurulum dosyası ve SHA-256 listesini `release` klasörüne yazar.

## Lisans ve katkılar

Uygulama kodu ve simgesi [MIT](LICENSE) lisanslıdır. [Argos Open Tech model açıklaması](https://community.libretranslate.com/t/model-licenses-for-argos-translate/2442) İngilizce → Türkçe 1.5 modelinin eğitim çalışmasını CC0 kapsamında listeler. Model dosyalarına ilişkin kaynak bilgileri paketteki `translate-en_tr-1_5/README.md` dosyasındadır. Diğer bileşenlerin bildirimleri [THIRD-PARTY.txt](THIRD-PARTY.txt) içindedir.
