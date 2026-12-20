use anyhow::{Context, Result, ensure};
use ct2rs::{Config, TranslationOptions, Translator, tokenizers::sentencepiece::Tokenizer};
use std::{env, path::PathBuf};
use std::{
    sync::mpsc::{self, Receiver, RecvTimeoutError},
    time::Duration,
};
use windows::{
    Globalization::Language,
    Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap},
    Media::{Ocr::OcrEngine, SpeechSynthesis::SpeechSynthesizer},
    Storage::Streams::DataWriter,
    Win32::{
        System::{Com::*, WinRT::*},
        UI::Accessibility::*,
    },
    core::HSTRING,
};

pub fn init() -> Result<()> {
    unsafe { RoInitialize(RO_INIT_MULTITHREADED)? };
    Ok(())
}

pub fn selected() -> Result<String> {
    unsafe {
        let automation: IUIAutomation =
            CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
        read_selection(&automation.GetFocusedElement()?)
    }
}

fn read_selection(el: &IUIAutomationElement) -> Result<String> {
    unsafe {
        ensure!(
            !el.CurrentIsPassword()?.as_bool(),
            "Parola alanları okunmaz."
        );
        let s = if let Ok(pattern) =
            el.GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId)
        {
            let ranges = pattern.GetSelection().context("Seçim alınamadı.")?;
            ensure!(ranges.Length()? == 1, "Tek bir metin seçin.");
            ranges.GetElement(0)?.GetText(8193)?.to_string()
        } else {
            // Legacy Edit controls expose ValuePattern and packed UTF-16 selection offsets.
            use windows_sys::Win32::UI::WindowsAndMessaging::*;
            ensure!(
                el.CurrentClassName()?
                    .to_string()
                    .eq_ignore_ascii_case("edit"),
                "Metin seçimi desteklenmiyor."
            );
            let hwnd = el.CurrentNativeWindowHandle()?.0;
            ensure!(
                !hwnd.is_null() && GetWindowLongW(hwnd, GWL_STYLE) & ES_PASSWORD == 0,
                "Parola alanları okunmaz."
            );
            let mut range = 0;
            ensure!(
                SendMessageTimeoutW(hwnd, 0xb0, 0, 0, SMTO_ABORTIFHUNG, 300, &mut range) != 0
                    && range as u32 != u32::MAX,
                "Seçim okunamadı."
            );
            let (a, b) = (range & 65535, (range >> 16) & 65535);
            ensure!(a < b && b - a <= 8192, "Kısa bir metin seçin.");
            let value = el
                .GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)?
                .CurrentValue()?;
            String::from_utf16(value.get(a..b).context("Seçim değişti.")?)?
        };
        ensure!(!s.trim().is_empty(), "Seçim bulunamadı.");
        ensure!(s.chars().count() <= 4096, "Seçim çok uzun.");
        Ok(s.trim().to_owned())
    }
}

pub fn recognize(pixels: &[u8], w: i32, h: i32) -> Result<String> {
    let max = OcrEngine::MaxImageDimension()? as i32;
    ensure!(
        w > 0 && h > 0 && w <= max && h <= max && pixels.len() == w as usize * h as usize * 4,
        "Daha küçük bir alan seçin."
    );
    let data = DataWriter::new()?;
    data.WriteBytes(pixels)?;
    let bmp = SoftwareBitmap::CreateCopyFromBuffer(
        &data.DetachBuffer()?,
        BitmapPixelFormat::Bgra8,
        w,
        h,
    )?;
    let en = Language::CreateLanguage(&HSTRING::from("en-US"))?;
    let engine = OcrEngine::TryCreateFromLanguage(&en)
        .or_else(|_| OcrEngine::TryCreateFromUserProfileLanguages())
        .context("Windows OCR dil paketi gerekli.")?;
    let lines = engine.RecognizeAsync(&bmp)?.join()?.Lines()?;
    let mut out = Vec::new();
    for i in 0..lines.Size()? {
        out.push(lines.GetAt(i)?.Text()?.to_string());
    }
    let text = out.join("\n");
    ensure!(
        !text.trim().is_empty(),
        "Metin bulunamadı. Daha net bir alan seçin."
    );
    Ok(text)
}

pub fn load() -> Result<Translator<Tokenizer>> {
    let dir = env::current_exe()?
        .parent()
        .context("Uygulama yolu")?
        .join("translate-en_tr-1_5");
    let dir = if !cfg!(test) || dir.exists() {
        dir
    } else {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("translate-en_tr-1_5")
    };
    let sp = dir.join("sentencepiece.model");
    let config = Config {
        num_threads_per_replica: 4,
        ..Default::default()
    };
    Translator::with_tokenizer(dir.join("model"), Tokenizer::from_file(&sp, &sp)?, &config)
}

fn segments(text: &str) -> Vec<&str> {
    let mut parts = vec![];
    for line in text.lines() {
        let mut rest = line.trim();
        while rest.len() > 240 {
            let prefix = &rest[..rest.floor_char_boundary(240)];
            let n = prefix
                .rfind(['.', '!', '?'])
                .map(|i| i + 1)
                .or_else(|| prefix.rfind(char::is_whitespace))
                .unwrap_or(prefix.len());
            parts.push(&rest[..n]);
            rest = rest[n..].trim_start();
        }
        if !rest.is_empty() {
            parts.push(rest);
        }
    }
    parts
}

pub fn translate(model: &Translator<Tokenizer>, text: &str) -> Result<String> {
    ensure!(
        text.chars().count() <= 4096,
        "En fazla 4096 karakter çevrilebilir."
    );
    let parts = segments(text);
    ensure!(
        !parts.is_empty() && parts.len() <= 128,
        "1–128 metin parçası seçin."
    );
    let options = TranslationOptions {
        beam_size: 2,
        max_batch_size: 8,
        ..Default::default()
    };
    let result = model.translate_batch(&parts, &options, None)?;
    Ok(result
        .into_iter()
        .map(|(s, _)| s)
        .collect::<Vec<_>>()
        .join("\n"))
}

fn english_voice() -> Result<windows::Win32::Media::Speech::ISpVoice> {
    use windows::{
        Win32::Media::Speech::*,
        core::{PCWSTR, w},
    };
    unsafe {
        let category: ISpObjectTokenCategory =
            CoCreateInstance(&SpObjectTokenCategory, None, CLSCTX_INPROC_SERVER)?;
        category.SetId(SPCAT_VOICES, false)?;
        let tokens = category.EnumTokens(w!("Language=409"), PCWSTR::null())?;
        let voice: ISpVoice = CoCreateInstance(&SpVoice, None, CLSCTX_INPROC_SERVER)?;
        voice.SetVoice(&tokens.Item(0)?)?;
        Ok(voice)
    }
}

const TICK: Duration = Duration::from_millis(20);

pub fn speak(text: &str, lang: &str, stop: Receiver<()>) -> Result<()> {
    use windows::{
        Foundation::TypedEventHandler,
        Media::{Core::MediaSource, Playback::MediaPlayer},
        Win32::Media::Speech::*,
        core::PCWSTR,
    };
    init()?;
    ensure!(
        !text.trim().is_empty() && text.chars().count() <= 4096,
        "Ses için 1–4096 karakter seçin."
    );
    let cancelled = |delay| !matches!(stop.recv_timeout(delay), Err(RecvTimeoutError::Timeout));
    if cancelled(Duration::ZERO) {
        return Ok(());
    }
    if lang == "en"
        && let Ok(voice) = english_voice()
    {
        // Never interpret captured text as speech markup.
        unsafe {
            #[cfg(test)]
            voice.SetVolume(0)?;
            voice.Speak(
                &HSTRING::from(text),
                (SPF_ASYNC.0 | SPF_IS_NOT_XML.0) as u32,
                None,
            )?;
            let mut state = SPVOICESTATUS::default();
            loop {
                if cancelled(TICK) {
                    voice.Speak(PCWSTR::null(), SPF_PURGEBEFORESPEAK.0 as u32, None)?;
                    break;
                }
                voice.GetStatus(&mut state, std::ptr::null_mut())?;
                if state.dwRunningState == SPRS_DONE.0 as u32 {
                    break;
                }
            }
        }
        return Ok(());
    }

    let synth = SpeechSynthesizer::new()?;
    let voices = SpeechSynthesizer::AllVoices()?;
    let voice = (0..voices.Size()?)
        .filter_map(|i| voices.GetAt(i).ok())
        .find(|v| v.Language().is_ok_and(|s| s.to_string().starts_with(lang)))
        .context("Windows ayarlarından bu dilin konuşma sesini yükleyin.")?;
    synth.SetVoice(&voice)?;
    let operation = synth.SynthesizeTextToStreamAsync(&HSTRING::from(text))?;
    while operation.Status()? == windows_future::AsyncStatus::Started {
        if cancelled(TICK) {
            operation.Cancel()?;
            return Ok(());
        }
    }
    let stream = operation.join()?;
    let source = MediaSource::CreateFromStream(&stream, &stream.ContentType()?)?;
    let player = MediaPlayer::new()?;
    let result = (|| -> Result<()> {
        #[cfg(test)]
        player.SetIsMuted(true)?;
        player.CommandManager()?.SetIsEnabled(false)?;
        let (tx, rx) = mpsc::channel();
        let end = tx.clone();
        player.MediaEnded(&TypedEventHandler::new(move |_, _| {
            let _ = end.send(true);
            Ok(())
        }))?;
        player.MediaFailed(&TypedEventHandler::new(move |_, _| {
            let _ = tx.send(false);
            Ok(())
        }))?;
        player.SetSource(&source)?;
        if cancelled(Duration::ZERO) {
            return Ok(());
        }
        player.Play()?;
        while !cancelled(TICK) {
            if let Ok(done) = rx.try_recv() {
                ensure!(done, "Ses çalınamadı.");
                break;
            }
        }
        Ok(())
    })();
    let closed = player.Close();
    result?;
    closed?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_selection() -> Result<()> {
        use std::ptr::null_mut;
        use windows_sys::Win32::UI::WindowsAndMessaging::*;
        init()?;
        let (tx, rx) = std::sync::mpsc::channel();
        let thread = std::thread::spawn(move || unsafe {
            let parent = CreateWindowExW(
                0,
                windows_sys::w!("STATIC"),
                std::ptr::null(),
                WS_POPUP,
                0,
                0,
                320,
                90,
                null_mut(),
                null_mut(),
                null_mut(),
                std::ptr::null(),
            );
            let h = CreateWindowExW(
                0,
                windows_sys::w!("EDIT"),
                windows_sys::w!("Hello World"),
                WS_CHILD | WS_VISIBLE | ES_MULTILINE as u32,
                0,
                0,
                300,
                80,
                parent,
                null_mut(),
                null_mut(),
                std::ptr::null(),
            );
            if h.is_null() {
                return;
            }
            SendMessageW(h, 0x00b1, 6, 11); // EM_SETSEL
            tx.send(h as isize).unwrap();
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                if msg.message == WM_CLOSE {
                    break;
                }
                DispatchMessageW(&msg);
            }
            DestroyWindow(parent);
        });
        let handle = rx.recv()?;
        let result = (|| unsafe {
            let automation: IUIAutomation =
                CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
            let el = automation.ElementFromHandle(windows::Win32::Foundation::HWND(handle as _))?;
            read_selection(&el)
        })();
        unsafe {
            PostMessageW(handle as _, WM_CLOSE, 0, 0);
        }
        thread.join().unwrap();
        assert_eq!(result?, "World");
        Ok(())
    }
    #[test]
    fn split_unicode() {
        let s = "İngilizce🙂".repeat(100);
        let parts = segments(&s);
        assert!(parts.iter().all(|p| p.len() <= 240));
        assert_eq!(parts.concat(), s);
        assert_eq!(segments("\n Settings \n \n Play"), ["Settings", "Play"]);
    }
    #[test]
    fn offline_translation() -> Result<()> {
        let m = load()?;
        let start = std::time::Instant::now();
        let tr = translate(&m, "Hello, how are you?\nSettings")?;
        println!("{tr} {:?}", start.elapsed());
        assert!(tr.to_lowercase().contains("merhaba") || tr.contains("nasıl"));
        assert!(translate(&m, &"a".repeat(4097)).is_err());
        Ok(())
    }
    #[test]
    fn speech_stop_and_restart() -> Result<()> {
        for (lang, text) in [("en", "Hello world. "), ("tr", "Merhaba dünya. ")] {
            let (tx, rx) = mpsc::channel();
            let worker = std::thread::spawn(move || speak(&text.repeat(20), lang, rx));
            std::thread::sleep(Duration::from_millis(800));
            assert!(!worker.is_finished(), "Ses erken bitti: {lang}");
            let start = std::time::Instant::now();
            tx.send(())?;
            worker.join().unwrap()?;
            assert!(start.elapsed() < Duration::from_secs(2));
            let (_tx, rx) = mpsc::channel();
            speak(text, lang, rx)?;
        }
        Ok(())
    }
}
#[test]
fn ocr_sample() -> Result<()> {
    init()?;
    let pixels: Vec<_> = include_bytes!("../tests/hello.gray")
        .iter()
        .flat_map(|&p| [p, p, p, 255])
        .collect();
    let text = recognize(&pixels, 320, 72)?;
    println!("OCR {text}");
    assert_eq!(text.to_ascii_lowercase(), "hello world");
    Ok(())
}
