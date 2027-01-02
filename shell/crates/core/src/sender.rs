//! Who sends notifications, under a name that stays.

/// Some programs sign in with Windows under the path of their version, `...\app-2.1.4\Flow.Launcher.exe`: after every
/// update they would be somebody else. Without that folder it is the same one.
pub fn lasting(id: &str) -> String {
    let version = |s: &str| s.strip_prefix("app-").is_some_and(|v| v.starts_with(|c: char| c.is_ascii_digit()) && v.contains('.'));
    // The last part is the program itself and has nothing behind it.
    id.split_inclusive(['/', '\\']).filter(|part| !part.strip_suffix(['/', '\\']).is_some_and(version)).collect()
}
/// Each only once, as the first of them says it. The ids become lasting ones.
pub fn once(all: impl IntoIterator<Item = (String, String)>) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = vec![];
    for (id, name) in all {
        let id = lasting(&id);
        if !out.iter().any(|o| o.0 == id) {
            out.push((id, name));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_update_does_not_make_another_sender() {
        let flow = |v: &str| (format!("C:/Users/me/AppData/Local/FlowLauncher/{v}Flow.Launcher.exe"), "Flow Launcher".to_string());
        let mail = ("Mail_8wekyb3d8bbwe!App".to_string(), "Mail".to_string());
        let all = once([flow("app-2.1.4/"), mail.clone(), flow("app-2.1.3/"), flow("app-2.1.2/")]);
        assert_eq!(all, [flow(""), mail]);
        assert_eq!(lasting(r"C:\x\app-1.0.9\y.exe"), r"C:\x\y.exe");
        for id in ["com.squirrel.Discord.Discord", "Microsoft.ScreenSketch_8wekyb3d8bbwe!App", "C:/app-store/x.exe", "x/app-2.1", ""] {
            assert_eq!(lasting(id), id);
        }
    }
}
