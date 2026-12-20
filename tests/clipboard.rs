#[path = "../src/clipboard.rs"]
mod clipboard;

#[test]
fn invalid_text_is_rejected() {
    assert!(clipboard::copy_text("a\0b").is_err());
}

#[test]
fn busy_clipboard_reports_failure() -> anyhow::Result<()> {
    use windows_sys::Win32::System::DataExchange::{CloseClipboard, OpenClipboard};
    // Hold the clipboard open without reading or emptying it.
    anyhow::ensure!(
        unsafe { OpenClipboard(windows_sys::Win32::UI::WindowsAndMessaging::GetDesktopWindow()) }
            != 0,
        "Pano başka bir uygulamada açık."
    );
    let result = std::thread::spawn(|| clipboard::copy_text("Ekran Oku")).join();
    unsafe {
        CloseClipboard();
    }
    assert!(result.unwrap().is_err());
    Ok(())
}

#[test]
#[ignore = "Replaces the Windows clipboard with sample text"]
fn windows_clipboard_roundtrip() -> anyhow::Result<()> {
    let mut reader = arboard::Clipboard::new()?;
    for text in [
        "Hello, how are you?",
        "Türkçe İı Şş Ğğ Üü Öö Çç\nİkinci satır 🙂",
    ] {
        clipboard::copy_text(text)?;
        assert_eq!(reader.get_text()?.replace("\r\n", "\n"), text);
        assert!(clipboard::copy_text("a\0b").is_err());
        assert_eq!(reader.get_text()?.replace("\r\n", "\n"), text);
    }
    Ok(())
}
