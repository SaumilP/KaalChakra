//! Linux start-up profile for the WebKitGTK web view. Pure: the shell passes in what it can see (CPU flags, whether it is an
//! AppImage, the user's optional override file, the real environment) and gets back the environment variables to set before
//! the web view is created. Nothing here touches the process, so every rule is unit-tested on any machine.
//!
//! Order, later wins: built-in defaults, rules from the CPU, the user's `render.env`, then variables already set in the
//! real environment (those are never overwritten).

/// Variables a `render.env` file may set. Anything else is ignored, so the file can never inject `LD_PRELOAD` and the like.
pub const ALLOWED_PREFIXES: [&str; 4] = ["WEBKIT_", "JSC_", "KAALCHAKRA_", "GSK_"];
/// Exact names allowed besides the prefixes.
pub const ALLOWED_NAMES: [&str; 3] = ["GDK_BACKEND", "LIBGL_ALWAYS_SOFTWARE", "GALLIUM_DRIVER"];

/// The `x86-64-v2` instruction set (2009 and later CPUs). Some distro WebKit builds (seen with Ubuntu 26.04's WebKitGTK
/// 2.52.6) execute instructions from it unconditionally, and the page process dies with "invalid opcode" on older CPUs.
const X86_V2: [&str; 5] = ["ssse3", "sse4_1", "sse4_2", "popcnt", "cx16"];

/// What the shell can see about this machine.
#[derive(Debug, Clone, Default)]
pub struct Machine<'a> {
    /// The `flags` line of `/proc/cpuinfo` (x86), or `None` when unreadable or not x86.
    pub cpu_flags: Option<&'a str>,
    /// Running from an AppImage, which bundles its own WebKit.
    pub appimage: bool,
}

/// True when the CPU is x86 and lacks part of `x86-64-v2`. Unknown CPUs return false.
pub fn lacks_x86_v2(flags: Option<&str>) -> bool {
    let Some(flags) = flags else { return false };
    let have: Vec<&str> = flags.split_whitespace().collect();
    X86_V2.iter().any(|f| !have.contains(f))
}

/// Parse `KEY=VALUE` lines (`#` comments, blank lines, optional quotes) and keep only allowed keys.
pub fn parse_env_file(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let (k, v) = (k.trim(), v.trim().trim_matches(|c| c == '"' || c == '\''));
        let allowed =
            ALLOWED_NAMES.contains(&k) || ALLOWED_PREFIXES.iter().any(|p| k.starts_with(p));
        let clean = k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        if allowed && clean && !k.is_empty() && !v.contains('\0') {
            out.push((k.to_string(), v.to_string()));
        }
    }
    out
}

/// Variables to set, in order, given the machine, the user's override file and a test for "already set in the environment".
/// Names already set are skipped.
pub fn plan(m: &Machine, user_file: &str, is_set: impl Fn(&str) -> bool) -> Vec<(String, String)> {
    let mut vars: Vec<(String, String)> = Vec::new();
    let mut put = |k: &str, v: &str| {
        vars.retain(|(x, _)| x != k);
        vars.push((k.to_string(), v.to_string()));
    };
    // Defaults: the DMA-BUF renderer paints a blank window on many GPU and driver setups.
    put("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    // Old x86 CPUs: the system WebKit may crash in JavaScriptCore. The JIT-free interpreter avoids it. An AppImage ships its
    // own WebKit built for the baseline, so it keeps the JIT.
    if !m.appimage && lacks_x86_v2(m.cpu_flags) {
        put("JSC_useJIT", "0");
    }
    // `KAALCHAKRA_SAFE_RENDER=1` forces software compositing too.
    if is_set("KAALCHAKRA_SAFE_RENDER") {
        put("WEBKIT_DISABLE_COMPOSITING_MODE", "1");
    }
    for (k, v) in parse_env_file(user_file) {
        put(&k, &v);
    }
    vars.retain(|(k, _)| !is_set(k));
    vars
}

#[cfg(test)]
mod tests {
    use super::*;

    const PHENOM: &str = "fpu vme de pse tsc msr pae mce cx8 apic sep mtrr pge mca cmov pat pse36 clflush mmx fxsr sse sse2 ht syscall nx mmxext fxsr_opt lm 3dnowext 3dnow pni monitor cx16 popcnt lahf_lm abm sse4a misalignsse";
    const MODERN: &str = "fpu sse sse2 pni ssse3 cx16 sse4_1 sse4_2 popcnt avx avx2";

    fn get<'a>(v: &'a [(String, String)], k: &str) -> Option<&'a str> {
        v.iter().find(|(x, _)| x == k).map(|(_, v)| v.as_str())
    }

    #[test]
    fn old_cpu_gets_jit_off() {
        let m = Machine {
            cpu_flags: Some(PHENOM),
            appimage: false,
        };
        let v = plan(&m, "", |_| false);
        assert_eq!(get(&v, "JSC_useJIT"), Some("0"));
        assert_eq!(get(&v, "WEBKIT_DISABLE_DMABUF_RENDERER"), Some("1"));
    }

    #[test]
    fn modern_cpu_keeps_jit() {
        let m = Machine {
            cpu_flags: Some(MODERN),
            appimage: false,
        };
        assert_eq!(get(&plan(&m, "", |_| false), "JSC_useJIT"), None);
    }

    #[test]
    fn unknown_cpu_and_appimage_keep_jit() {
        let none = Machine {
            cpu_flags: None,
            appimage: false,
        };
        assert_eq!(get(&plan(&none, "", |_| false), "JSC_useJIT"), None);
        let app = Machine {
            cpu_flags: Some(PHENOM),
            appimage: true,
        };
        assert_eq!(get(&plan(&app, "", |_| false), "JSC_useJIT"), None);
    }

    #[test]
    fn user_file_overrides_rules_and_env_overrides_file() {
        let m = Machine {
            cpu_flags: Some(PHENOM),
            appimage: false,
        };
        let v = plan(
            &m,
            "JSC_useJIT=1\nWEBKIT_DISABLE_DMABUF_RENDERER=0\n",
            |k| k == "WEBKIT_DISABLE_DMABUF_RENDERER",
        );
        assert_eq!(get(&v, "JSC_useJIT"), Some("1"));
        assert_eq!(get(&v, "WEBKIT_DISABLE_DMABUF_RENDERER"), None);
    }

    #[test]
    fn safe_render_adds_software_compositing() {
        let m = Machine::default();
        let v = plan(&m, "", |k| k == "KAALCHAKRA_SAFE_RENDER");
        assert_eq!(get(&v, "WEBKIT_DISABLE_COMPOSITING_MODE"), Some("1"));
    }

    #[test]
    fn env_file_is_allow_listed() {
        let t = "# comment\n\nJSC_useDFGJIT = \"false\"\nLD_PRELOAD=/evil.so\nGDK_BACKEND=x11\nbad line\nwebkit_x=1\nPATH=/x\n";
        let v = parse_env_file(t);
        assert_eq!(
            v,
            vec![
                ("JSC_useDFGJIT".into(), "false".into()),
                ("GDK_BACKEND".into(), "x11".into())
            ]
        );
    }
}
