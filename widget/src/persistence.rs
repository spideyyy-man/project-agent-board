use std::path::PathBuf;

fn config_dir() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("APPDATA"))
        .or_else(|| std::env::var_os("HOME"))?;
    Some(PathBuf::from(base).join("agent-board-widget"))
}

fn pos_file_path() -> Option<PathBuf> {
    Some(config_dir()?.join("pos.txt"))
}

pub fn load_saved_pos() -> Option<(i32, i32)> {
    let path = pos_file_path()?;
    let raw = std::fs::read_to_string(path).ok()?;
    parse_pos(&raw)
}

pub fn parse_pos(raw: &str) -> Option<(i32, i32)> {
    let mut parts = raw.trim().split(',');
    let x = parts.next()?.trim().parse::<i32>().ok()?;
    let y = parts.next()?.trim().parse::<i32>().ok()?;
    Some((x, y))
}

pub fn save_pos(pos: (i32, i32)) {
    let Some(path) = pos_file_path() else { return };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let tmp = path.with_extension("tmp");
    let content = format!("{},{}", pos.0, pos.1);
    if std::fs::write(&tmp, &content).is_ok() {
        if std::fs::rename(&tmp, &path).is_err() {
            let _ = std::fs::write(&path, &content);
            let _ = std::fs::remove_file(&tmp);
        }
    } else {
        let _ = std::fs::write(&path, &content);
    }
}

#[cfg(test)]
mod tests {
    use super::parse_pos;

    #[test]
    fn parses_positive_and_negative_multimonitor_coords() {
        assert_eq!(parse_pos("1820,42\n"), Some((1820, 42)));
        assert_eq!(parse_pos("-1200, 80"), Some((-1200, 80)));
        assert_eq!(parse_pos("bad"), None);
        assert_eq!(parse_pos("10,"), None);
    }
}
