use anyhow::{Context, Result};

pub fn copy_text(text: &str) -> Result<()> {
    anyhow::ensure!(!text.contains('\0'), "Metin geçersiz karakter içeriyor.");
    let mut clipboard = arboard::Clipboard::new().context("Windows panosu açılamadı.")?;
    clipboard
        .set_text(text)
        .context("Pano meşgul olabilir. Tekrar deneyin.")?;
    Ok(())
}
