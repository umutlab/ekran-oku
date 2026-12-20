use anyhow::{Context, Result, ensure};
use global_hotkey::{GlobalHotKeyManager, hotkey::HotKey};
use std::{fs, path::PathBuf};

pub fn directory() -> Result<PathBuf> {
    let p = PathBuf::from(std::env::var_os("LOCALAPPDATA").context("Yerel klasör bulunamadı.")?)
        .join("EkranOku");
    fs::create_dir_all(&p)?;
    Ok(p)
}

fn parse(s: &str) -> Result<HotKey> {
    let s = s.trim().to_ascii_lowercase();
    let (prefix, key) = s
        .rsplit_once('+')
        .context("Ctrl+Shift+E gibi bir kısayol girin.")?;
    ensure!(
        matches!(prefix, "ctrl+shift" | "ctrl+alt" | "alt+shift")
            && key.len() == 1
            && key.as_bytes()[0].is_ascii_alphabetic(),
        "Ctrl+Shift, Ctrl+Alt veya Alt+Shift ile bir harf seçin."
    );
    Ok(format!("{prefix}+Key{}", key.to_uppercase()).parse()?)
}

pub struct Keys {
    manager: GlobalHotKeyManager,
    active: [Option<HotKey>; 2],
    pub names: [String; 2],
}
impl Keys {
    pub fn new() -> Result<Self> {
        let mut names = ["Ctrl+Shift+E".to_owned(), "Ctrl+Shift+T".to_owned()];
        if let Ok(s) = fs::read_to_string(directory()?.join("keys.txt")) {
            for (slot, name) in names.iter_mut().zip(s.lines()) {
                if parse(name).is_ok() {
                    *slot = name.to_owned();
                }
            }
        }
        let mut keys = Self {
            manager: GlobalHotKeyManager::new()?,
            active: [None; 2],
            names,
        };
        for i in 0..2 {
            let key = parse(&keys.names[i])?;
            if keys.manager.register(key).is_ok() {
                keys.active[i] = Some(key);
            }
        }
        Ok(keys)
    }
    pub fn ready(&self) -> bool {
        self.active.iter().all(Option::is_some)
    }
    pub fn action(&self, id: u32) -> Option<usize> {
        self.active
            .iter()
            .position(|k| k.is_some_and(|v| v.id() == id))
    }
    pub fn apply(&mut self, names: [String; 2]) -> Result<()> {
        let next = [Some(parse(&names[0])?), Some(parse(&names[1])?)];
        ensure!(next[0] != next[1], "İki farklı kısayol seçin.");
        let mut added = vec![];
        let result = (|| -> Result<()> {
            for k in next
                .into_iter()
                .flatten()
                .filter(|k| !self.active.contains(&Some(*k)))
            {
                self.manager
                    .register(k)
                    .context("Kısayol başka bir uygulamada kullanılıyor.")?;
                added.push(k);
            }
            fs::write(directory()?.join("keys.txt"), names.join("\n"))?;
            Ok(())
        })();
        if result.is_err() {
            for k in added {
                let _ = self.manager.unregister(k);
            }
            return result;
        }
        for k in self
            .active
            .into_iter()
            .flatten()
            .filter(|k| !next.contains(&Some(*k)))
        {
            let _ = self.manager.unregister(k);
        }
        self.active = next;
        self.names = names;
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shortcuts() {
        assert_eq!(
            parse("Ctrl+Shift+E").unwrap(),
            parse("ctrl+shift+e").unwrap()
        );
        for k in ["Z", "Ctrl+Alt+", "Ctrl+Alt+é", "Ctrl+Shift+E\nQ"] {
            assert!(parse(k).is_err());
        }
    }
}
